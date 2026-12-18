//! `reseau` : le gestionnaire de réseau de Silex, service de Basalte.
//!
//! ```text
//! caps = [endpoint:net, log]
//! ```
//!
//! Le manifeste ne lui donne que le point d'appel du pilote de la carte
//! (`quartz-netd`, protocole des trames) et son journal. Il confie au
//! pilote une fenêtre d'une page, puis mène le gestionnaire de Tourmaline :
//! lien Ethernet, adresse par DHCP, résolveur DNS, TCP. Il écrit au
//! journal chaque changement : adresse obtenue ou perdue, abandon.
//!
//! Sans carte (le pilote répond « carte en panne »), il le dit et finit
//! proprement, sans relance : le bureau n'en dépend pas.
//!
//! Construit avec `essai-sonde` (image d'essai seulement), il résout
//! `localhost` une fois connecté et fait passer un écho TCP de 4 096
//! octets par le serveur d'essai que l'émulateur fait suivre de
//! 10.0.2.100:7 vers l'hôte.
#![no_std]
#![no_main]

extern crate alloc;

use alloc::format;
use alloc::string::String;
use core::sync::atomic::{AtomicU64, Ordering};

use basalte_abi::{BUFFER_HANDLES, BUFFER_RIGHTS};
use basalte_manifest::start::{START_BYTES, StartBlock, start_block_address};
use basalte_manifest::{Cap, StartWord};
use basalte_sys::heap::{ProcessHeap, heap_words};
use basalte_sys::{
    ACCESS_READ, ACCESS_WRITE, Error, INIT_SELF, LOG_LINE_MAX, Rights, call, clock_now,
    debug_write, handle_close, handle_duplicate, hardware_random, log_write, memory_create,
    memory_map, message_info, notification_create, process_exit, wait,
};
use quartz_wire::Words;
use quartz_wire::frames::{self, WINDOW_BYTES};
use silex_reseau::{OpenError, Port, Window};
use tourmaline_link::Instant;
use tourmaline_manager::machine::Timeouts;
use tourmaline_manager::{Event, Ipv4Config, Manager, OpenOnly, VolatileSecrets};
use tourmaline_stack::Stack;

/// Borne du tas : la pile TCP/IP, ses files et deux tampons de 16 Kio par
/// connexion.
const HEAP_BYTES: usize = 4 << 20;

#[global_allocator]
static HEAP: ProcessHeap<{ heap_words(HEAP_BYTES) }> = ProcessHeap::new();

/// Point d'appel du pilote de la carte (première de `caps`).
const NET_SERVICE: u64 = 2;
/// Où la fenêtre est projetée.
const WINDOW_VA: u64 = 380 << 30;
/// Un tour du gestionnaire toutes les 5 ms.
const TICK_NS: u64 = 5_000_000;
/// Code de sortie : ce qu'il faut au service manque (relancé par `init`).
const NO_CARD: u64 = 0xB0_0001;

/// Poignée du journal de service (capacité `log`) ; 0 sans elle.
static LOG: AtomicU64 = AtomicU64::new(0);

/// Écrit la ligne `reseau: <text>` au journal du noyau.
fn say(text: &str) {
    let text = text.as_bytes();
    let text = text.get(..LOG_LINE_MAX as usize).unwrap_or(text);
    match LOG.load(Ordering::Relaxed) {
        0 => {
            let _ = debug_write(b"reseau: ");
            let _ = debug_write(text);
            let _ = debug_write(b"\n");
        }
        log => {
            let _ = log_write(log, text);
        }
    }
}

/// Le point d'appel du pilote : les mots, et le double de la fenêtre joint
/// à la demande qui la confie (modèle : `quartz_rt::block::BlockLink`).
struct NetWire {
    /// Page du tampon de messages du fil.
    messages: u64,
}

impl NetWire {
    /// Écrit `bytes` à l'octet `at` du tampon de messages.
    fn write(&mut self, at: u64, bytes: &[u8]) {
        for (offset, byte) in (at..).zip(bytes) {
            // SAFETY: `at` et la longueur sont des constantes de l'ABI,
            // dans la page du tampon de messages qu'`init` a projetée en
            // lecture et écriture pour la vie du processus à l'adresse du
            // mot de départ ; ce seul fil y écrit, hors de tout appel.
            unsafe { ((self.messages + offset) as *mut u8).write_volatile(*byte) };
        }
    }
}

impl frames::Link for NetWire {
    type Error = Error;

    fn call(&mut self, label: u32, words: Words, window: Option<u64>) -> Result<Words, Error> {
        let Some(window) = window else {
            return call(NET_SERVICE, message_info(0, 0, label, false), words)
                .map(|reply| reply.words);
        };
        // Un double part avec le message ; le service garde sa fenêtre.
        let granted = Rights::READ
            .union(Rights::WRITE)
            .union(Rights::MAP)
            .union(Rights::TRANSFER);
        let double = handle_duplicate(window, u64::from(granted.bits()), 0, 0)?;
        // Une poignée qui ne tient pas dans 32 bits n'existe pas : 0 est
        // refusé par le noyau.
        let handle = u32::try_from(double).unwrap_or(0);
        self.write(BUFFER_HANDLES, &handle.to_le_bytes());
        self.write(BUFFER_RIGHTS, &granted.bits().to_le_bytes());
        let reply = call(NET_SERVICE, message_info(0, 1, label, false), words);
        if reply.is_err() {
            // Tout ou rien : le double n'est pas parti.
            let _ = handle_close(double);
        }
        reply.map(|reply| reply.words)
    }
}

/// La fenêtre, une page projetée à [`WINDOW_VA`].
struct Page;

impl Page {
    fn holds(offset: u64, len: usize) -> bool {
        offset
            .checked_add(len as u64)
            .is_some_and(|end| end <= WINDOW_BYTES)
    }
}

impl Window for Page {
    fn load(&self, offset: u64, bytes: &mut [u8]) -> bool {
        if !Self::holds(offset, bytes.len()) {
            return false;
        }
        for (at, byte) in (WINDOW_VA + offset..).zip(bytes.iter_mut()) {
            // SAFETY: la page est projetée en lecture et écriture à
            // `WINDOW_VA` pour la vie du processus (`main`), et `holds` a
            // borné la plage ; le pilote peut y écrire en même temps : une
            // lecture volatile d'octets rend des octets quelconques, jamais
            // un état invalide.
            *byte = unsafe { (at as *const u8).read_volatile() };
        }
        true
    }

    fn store(&mut self, offset: u64, bytes: &[u8]) -> bool {
        if !Self::holds(offset, bytes.len()) {
            return false;
        }
        for (at, byte) in (WINDOW_VA + offset..).zip(bytes) {
            // SAFETY: comme `load`, en écriture ; aucune référence Rust ne
            // vise cette page.
            unsafe { (at as *mut u8).write_volatile(*byte) };
        }
        true
    }
}

/// Millisecondes de l'horloge monotone.
fn now_ms() -> u64 {
    clock_now(0).map_or(0, |ns| ns / 1_000_000)
}

fn describe(config: &Ipv4Config) -> String {
    let mut line = format!("address {}/{}", config.address, config.prefix_len);
    if let Some(gateway) = config.gateway {
        line.push_str(&format!(", gateway {gateway}"));
    }
    for server in &config.dns_servers {
        line.push_str(&format!(", dns {server}"));
    }
    line
}

#[cfg(feature = "essai-sonde")]
mod sonde {
    //! La sonde de l'image d'essai.

    use alloc::format;
    use core::net::Ipv4Addr;

    use silex_reseau::{Probe, Report, Target};
    use tourmaline_stack::Stack;

    use super::say;

    /// Marque lue dans l'image : cette construction n'est pas livrable.
    #[used]
    static TEST_BUILD: [u8; 32] = *b"SILEX-TEST-BUILD: reseau sonde\n\0";

    pub const TARGET: Target = Target {
        name: "localhost",
        address: Ipv4Addr::new(10, 0, 2, 100),
        port: 7,
    };

    /// Un pas de la sonde ; vrai une fois finie.
    pub fn step(probe: &mut Probe, stack: &mut Stack, now: u64) -> bool {
        let Some(report) = probe.poll(stack, now) else {
            return false;
        };
        match report {
            Report::Resolved(addresses) => {
                let list: alloc::vec::Vec<_> = addresses.iter().map(|a| format!("{a}")).collect();
                say(&format!("{} is {}", TARGET.name, list.join(" ")));
                false
            }
            Report::NotResolved => {
                say(&format!("{} not resolved", TARGET.name));
                false
            }
            Report::Connected => {
                say(&format!(
                    "tcp connected to {}:{}",
                    TARGET.address, TARGET.port
                ));
                false
            }
            Report::Echoed(bytes) => {
                say(&format!(
                    "tcp echo of {bytes} bytes from {}:{} checked",
                    TARGET.address, TARGET.port
                ));
                true
            }
            Report::Failed(why) => {
                say(&format!("probe FAILED: {why}"));
                true
            }
        }
    }
}

#[unsafe(no_mangle)]
extern "C" fn basalte_main(word: u64) -> ! {
    let messages = StartWord::decode(word).messages;
    if messages == 0 {
        say("no message buffer");
        process_exit(NO_CARD);
    }
    let address = start_block_address(messages);
    // SAFETY: `init` a projeté la page en lecture seule à l'adresse
    // convenue, avant de démarrer ce seul fil. On en lit l'en-tête.
    let bytes = unsafe { core::slice::from_raw_parts(address as *const u8, START_BYTES) };
    let Ok(block) = StartBlock::read(bytes) else {
        say("no start block");
        process_exit(NO_CARD);
    };
    LOG.store(
        block.handle(Cap::Log).map_or(0, u64::from),
        Ordering::Relaxed,
    );
    let window = memory_create(WINDOW_BYTES / 4096).and_then(|memory| {
        memory_map(
            u64::from(INIT_SELF),
            memory,
            WINDOW_VA,
            0,
            1,
            ACCESS_READ | ACCESS_WRITE,
        )
        .map(|()| memory)
    });
    let Ok(memory) = window else {
        say("no window for the card");
        process_exit(NO_CARD);
    };
    let port = match Port::open(NetWire { messages }, Page, memory) {
        Ok(port) => port,
        Err(OpenError::Describe) => {
            // Pas de carte : rien à servir, fin propre, sans relance.
            say("no network card");
            process_exit(0);
        }
        Err(OpenError::Attach) => {
            say("network card held by another client");
            process_exit(NO_CARD);
        }
    };
    let mac = tourmaline_link::Link::mac(&port);
    say(&format!("network card {mac}"));
    // Graine des numéros de transaction et de séquence : le processeur, à
    // défaut l'horloge (dit au journal).
    let seed = hardware_random().unwrap_or_else(|| {
        say("no hardware random numbers, clock used as seed");
        clock_now(0).unwrap_or(0) ^ 0x9E37_79B9_7F4A_7C15
    });
    let mut manager = Manager::new(
        port,
        OpenOnly,
        Stack::new(mac, seed),
        VolatileSecrets::default(),
        Timeouts::default(),
    );
    let Ok(tick) = notification_create() else {
        say("no notification");
        process_exit(NO_CARD);
    };
    #[cfg(feature = "essai-sonde")]
    let mut probe = Some(silex_reseau::Probe::new(sonde::TARGET));
    loop {
        let now = now_ms();
        manager.poll(Instant::from_millis(now));
        while let Some(event) = manager.next_event() {
            match event {
                Event::Connected(config) => say(&describe(&config)),
                Event::GaveUp { failure, .. } => say(&format!("gave up ({failure:?})")),
                Event::PhaseChanged(tourmaline_manager::machine::Phase::Disconnected) => {
                    say("disconnected");
                }
                _ => {}
            }
        }
        #[cfg(feature = "essai-sonde")]
        if manager.status().address.is_some()
            && let Some(running) = probe.as_mut()
            && sonde::step(running, manager.ip_mut(), now)
        {
            probe = None;
        }
        let _ = wait(tick, clock_now(0).unwrap_or(0).saturating_add(TICK_NS));
    }
}
