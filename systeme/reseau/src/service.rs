//! `reseau` : le gestionnaire de réseau de Silex, service de Basalte.
//!
//! ```text
//! caps = [endpoint:net, endpoint:wifi, log, boot-entry:reseau-wifi, receive, endpoint:fs]
//! ```
//!
//! Le manifeste ne lui donne que les points d'appel des pilotes des cartes
//! (`quartz-netd`, virtio-net, puis `quartz-wifid`, Wi-Fi ; protocole des
//! trames), son journal et la seule entrée `reseau-wifi` de l'image de
//! démarrage, le réseau Wi-Fi enregistré (Basalte 0.29.0 : ni la table de
//! l'image ni ses autres entrées). Il prend la
//! première carte décrite, lui confie une fenêtre d'une page, puis mène le
//! gestionnaire de Tourmaline : balayage, association et WPA2-Personnel
//! (supplicant de Tourmaline, clés posées dans la carte) pour le Wi-Fi,
//! adresse par DHCP, résolveur DNS, TCP. Il écrit au journal chaque
//! changement : réseaux vus, association, adresse obtenue ou perdue,
//! abandon. Ni la phrase secrète, ni le nom d'un réseau, ni une adresse
//! matérielle entière n'y sont écrits (`silex_reseau::journal`).
//!
//! Il sert le panneau Réseau de Réglages par le protocole de
//! `jaspe_reseau::wire` (étiquette `RESEAU_LABEL`), à son point de
//! réception, que seul le bureau appelle : état, réseaux vus,
//! balayage, connexion, phrase secrète, déconnexion, oubli. La phrase
//! passe du message au gestionnaire sans être copiée ailleurs ni écrite.
//! Les réseaux enregistrés sont gardés dans le fichier `.reseau` de son
//! dossier privé (`prive/reseau/`, que seul `reseau` atteint) sur le volume
//! d'Ardoise de la partition d'essai (`endpoint:fs`) quand il répond, en
//! mémoire sinon : le journal dit lequel au démarrage, et chaque écriture
//! (jamais son contenu).
//!
//! Sans carte (les deux pilotes répondent « carte en panne »), il le dit et
//! finit proprement, sans relance : le bureau n'en dépend pas.
//!
//! Chaque poignée est lue dans le bloc de départ par sa capacité, jamais
//! par son rang.
//!
//! Construit avec `essai-sonde` (image d'essai seulement), il résout
//! `localhost` une fois connecté et fait passer un écho TCP de 4 096
//! octets par le serveur d'essai que l'émulateur fait suivre de
//! 10.0.2.100:7 vers l'hôte, puis mène quatre sondes HTTPS (TLS 1.3 de
//! Tourmaline, hasard du processeur, heure murale de Basalte) vers les
//! ports 443, 444, 445 et 446 de 10.0.2.100, en ne croyant que la racine
//! d'essai de l'image (entrée `reseau-racine-essai`) et en jugeant la
//! révocation par la liste de l'autorité d'essai (entrée
//! `reseau-revocation-essai`, Tourmaline 0.8.0) : la page lue, un
//! certificat expiré, celui d'une autre autorité et celui que la liste
//! révoque refusés ; sur une
//! carte Wi-Fi, il résout
//! `example.com` et lui demande `HEAD /` au port 80, à travers Internet.
#![no_std]
#![no_main]

extern crate alloc;

use alloc::boxed::Box;
use alloc::rc::Rc;
use alloc::vec::Vec;
use core::cell::RefCell;
use core::sync::atomic::{AtomicU64, Ordering};

use basalte_abi::{BUFFER_HANDLES, BUFFER_RIGHTS};
use basalte_manifest::start::{START_BYTES, StartBlock, start_block_address};
use basalte_manifest::{Cap, StartWord};
use basalte_sys::heap::{ProcessHeap, heap_words};
use basalte_sys::{
    ACCESS_READ, ACCESS_WRITE, Error, INIT_SELF, LOG_LINE_MAX, MAX_MAP_PAGES, Rights, call,
    clock_now, debug_write, handle_close, handle_duplicate, hardware_random, log_write,
    memory_create, memory_map, message_info, process_exit,
};
use jaspe_bureau::{Files, FilesError};
use jaspe_reglages::Backend;
use jaspe_reseau::Network;
use quartz_wire::Words;
use quartz_wire::frames::{self, WINDOW_BYTES};
use silex_messages::{Buffer, FilesWire, receive_bytes, reply_bytes};
use silex_pilotes::files::ArdoiseFiles;
use silex_pilotes::manifeste::service;
use silex_pilotes::octets::RESEAU_LABEL;
use silex_pilotes::reseau::{STATE_LABEL, State};
use silex_pilotes::settings::{FileBackend, keeps_file};
use silex_reseau::journal::Line;
use silex_reseau::kept::{
    Cut, Cuts, Keeper, SAVED_FILE, Saved, Turn, Volume, adopt, forget_secrets, take_back, wipe,
};
use silex_reseau::{
    HEAP_BYTES, OpenError, Panel, Port, Recovery, SAVED_ENTRY, Tracker, Window, journal,
    saved_entry,
};
use tourmaline_link::{Instant, Link, LinkKind};
use tourmaline_manager::machine::Timeouts;
use tourmaline_manager::{Event, Manager, VolatileSecrets};
use tourmaline_stack::Stack;
use tourmaline_wpa::{NonceSource, Wpa2Supplicant};

/// Le tas ([`HEAP_BYTES`]) : la pile TCP/IP, ses files et deux tampons de
/// 16 Kio par connexion.
#[global_allocator]
static HEAP: ProcessHeap<{ heap_words(HEAP_BYTES) }> = ProcessHeap::new();

/// Où la fenêtre est projetée.
const WINDOW_VA: u64 = 380 << 30;
/// Où l'entrée du réseau enregistré est projetée, en lecture.
const SAVED_VA: u64 = 381 << 30;
/// Octets d'une page.
const PAGE: u64 = 4096;
/// Un tour du gestionnaire toutes les 10 ms : ce que durait en fait l'attente
/// de 5 ms demandée quand le noyau ne servait les échéances qu'à son
/// battement. Un cœur resté au battement peut en prendre près de 20 : l'attente
/// y finit au battement qui suit l'échéance. Plus court, le service réveillerait un cœur plus souvent, au
/// repos aussi.
const TICK_NS: u64 = 10_000_000;
/// Tous les combien le volume lu au démarrage est relu pour savoir s'il
/// s'est fermé (« Verrouiller maintenant », Silex 0.46.0), en
/// millisecondes.
const LOCK_CHECK_MS: u64 = 2_000;
/// Code de sortie : ce qu'il faut au service manque (relancé par `init`).
const NO_CARD: u64 = 0xB0_0001;

/// Poignée du journal de service (capacité `log`) ; 0 sans elle.
static LOG: AtomicU64 = AtomicU64::new(0);

/// Écrit `reseau: <line>` au journal du noyau : une [`Line`] seulement,
/// jamais un texte composé ici.
fn say(line: &Line) {
    let text = line.as_bytes();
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
    /// Le point d'appel du pilote.
    service: u64,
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
            return call(self.service, message_info(0, 0, label, false), words)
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
        let reply = call(self.service, message_info(0, 1, label, false), words);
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

/// Les nonces de la poignée de main WPA2 : le générateur du processeur,
/// à défaut l'horloge mêlée (dit au journal au démarrage).
struct Nonces;

impl NonceSource for Nonces {
    fn fill(&mut self, out: &mut [u8; 32]) {
        random_bytes(out);
    }
}

/// Octets imprévisibles : le générateur du processeur, à défaut l'horloge
/// mêlée (dit au journal au démarrage). Ne bloque jamais.
fn random_bytes(out: &mut [u8]) {
    let mut mix = clock_now(0).unwrap_or(0) ^ 0xA076_1D64_78BD_642F;
    for chunk in out.chunks_mut(8) {
        let word = hardware_random().unwrap_or_else(|| {
            mix =
                mix.wrapping_mul(0x9E37_79B9_7F4A_7C15).rotate_left(29) ^ clock_now(0).unwrap_or(0);
            mix
        });
        for (byte, value) in chunk.iter_mut().zip(word.to_le_bytes()) {
            *byte = value;
        }
    }
}

/// L'entrée de l'image de démarrage que le manifeste donne
/// (`boot-entry:<name>`, Basalte 0.29.0), projetée en lecture à `va` une
/// fois pour toutes, sur sa longueur exacte ; `None` si elle ne l'est pas.
fn boot_entry(block: &StartBlock, name: &str, va: u64) -> Option<&'static [u8]> {
    let grant = block.entry(name)?;
    let handle = u64::from(grant.handle?);
    let bytes = u64::from(grant.bytes);
    let pages = bytes.div_ceil(PAGE);
    // Le noyau projette au plus `MAX_MAP_PAGES` pages par appel.
    let mut done = 0;
    while done < pages {
        let count = pages.saturating_sub(done).min(MAX_MAP_PAGES);
        let at = va.saturating_add(done.saturating_mul(PAGE));
        if memory_map(u64::from(INIT_SELF), handle, at, done, count, ACCESS_READ).is_err() {
            say(&Line::fixed("boot entry not mapped"));
            return None;
        }
        done = done.saturating_add(count);
    }
    let bytes = usize::try_from(bytes).ok()?;
    // SAFETY: l'entrée vient d'être projetée en lecture à `va`, sur ses
    // pages entières, dont `bytes` octets sont les siens, pour la vie du
    // processus ; le noyau a scellé l'image, personne n'y écrit.
    Some(unsafe { core::slice::from_raw_parts(va as *const u8, bytes) })
}

/// Millisecondes de l'horloge monotone.
fn now_ms() -> u64 {
    clock_now(0).map_or(0, |ns| ns / 1_000_000)
}

#[cfg(feature = "essai-sonde")]
mod sonde {
    //! La sonde de l'image d'essai.

    use alloc::format;
    use alloc::string::String;
    use alloc::sync::Arc;
    use core::net::Ipv4Addr;

    use basalte_sys::{clock_utc, hardware_random};
    use onyx_rustls::SharedEntropy;
    use rustls::ClientConfig;
    use silex_reseau::{
        Https, HttpsReport, HttpsTarget, Probe, Report, TEST_CRL_ENTRY, TEST_ROOT_ENTRY, Target,
        Web, WebReport, distrust_lines, trusting,
    };
    use tourmaline_stack::Stack;
    use tourmaline_tls::Crypto;

    use basalte_manifest::start::StartBlock;

    use super::{Line, boot_entry, say};

    /// Où l'entrée de la racine d'essai est projetée, en lecture.
    const ROOT_VA: u64 = 382 << 30;
    /// Où l'entrée de la liste de révocation d'essai est projetée.
    const CRL_VA: u64 = 383 << 30;

    /// Marque lue dans l'image : cette construction n'est pas livrable.
    #[used]
    static TEST_BUILD: [u8; 32] = *b"SILEX-TEST-BUILD: reseau sonde\n\0";

    pub const TARGET: Target = Target {
        name: "localhost",
        address: Ipv4Addr::new(10, 0, 2, 100),
        port: 7,
    };

    /// Le hasard de TLS : le générateur du processeur (`rdrand`), sans
    /// repli. Sans lui, la sonde HTTPS ne se fait pas : l'horloge n'est
    /// pas un hasard.
    #[derive(Debug)]
    struct Rdrand;

    impl SharedEntropy for Rdrand {
        fn fill(&self, out: &mut [u8]) -> Result<(), onyx_crypto::RandomError> {
            for chunk in out.chunks_mut(8) {
                let word = hardware_random().ok_or(onyx_crypto::RandomError)?;
                for (byte, value) in chunk.iter_mut().zip(word.to_le_bytes()) {
                    *byte = value;
                }
            }
            Ok(())
        }
    }

    static RDRAND: Rdrand = Rdrand;

    /// L'heure murale, en secondes depuis 1970 : celle que le chargeur a
    /// lue (horloge de la machine), publiée par Basalte.
    fn utc_seconds() -> Option<u64> {
        clock_utc().ok().map(|ns| ns / 1_000_000_000)
    }

    /// Le nom que portent les certificats du serveur HTTPS d'essai.
    const HTTPS_NAME: &str = "essai.silex";
    /// Les quatre serveurs HTTPS de l'hôte que l'émulateur fait suivre de
    /// 10.0.2.100 : la page (certificat valable de l'autorité d'essai), un
    /// certificat expiré de la même autorité, un certificat valable d'une
    /// autre autorité, un certificat valable que la liste de l'autorité
    /// d'essai révoque.
    const HTTPS_PORTS: [u16; 4] = [443, 444, 445, 446];

    /// Les quatre sondes HTTPS, l'une après l'autre.
    pub struct Sequence {
        config: Arc<ClientConfig>,
        next: usize,
        running: Option<Https>,
        /// Les sondes finies, menées jusqu'à la fermeture de leur
        /// connexion : la pile n'en tient que `MAX_TCP`, et une connexion
        /// ne rend sa place qu'une fois fermée des deux côtés.
        closing: alloc::vec::Vec<Https>,
    }

    impl Sequence {
        /// Les sondes HTTPS, qui ne croient que la racine d'essai de
        /// l'image ; `None` (dit au journal) sans elle, sans hasard ou
        /// sans heure.
        pub fn new(block: &StartBlock) -> Option<Self> {
            let Some(root) = boot_entry(block, TEST_ROOT_ENTRY, ROOT_VA) else {
                say(&Line::fixed(
                    "https probe FAILED: no test root in the boot image",
                ));
                return None;
            };
            if hardware_random().is_none() {
                say(&Line::fixed(
                    "https probe FAILED: no hardware random numbers",
                ));
                return None;
            }
            match utc_seconds() {
                Some(seconds) => say(&Line::probe(format!("clock utc {seconds}"))),
                None => say(&Line::fixed(
                    "clock utc unknown, every certificate will be refused",
                )),
            }
            // La liste de révocation de l'autorité d'essai, jugée sous la
            // politique stricte : sans elle, refusée ou trop grosse, rien
            // n'est cru et la sonde HTTPS ne se fait pas (dit au journal).
            let crl = boot_entry(block, TEST_CRL_ENTRY, CRL_VA);
            let crls: &[&[u8]] = match &crl {
                Some(list) => core::slice::from_ref(list),
                None => &[],
            };
            match trusting(&Crypto::new(&RDRAND), utc_seconds, root, crls) {
                Ok(trusted) => {
                    say(&Line::probe(format!(
                        "https trusts the test root only ({} bytes)",
                        root.len()
                    )));
                    say(&Line::probe(format!(
                        "https: {} revocation list kept, strict policy",
                        trusted.kept
                    )));
                    Some(Self {
                        config: trusted.config,
                        next: 0,
                        running: None,
                        closing: alloc::vec::Vec::new(),
                    })
                }
                Err(why) => {
                    for line in distrust_lines(&why) {
                        say(&Line::probe(line));
                    }
                    None
                }
            }
        }

        /// Un pas ; vrai une fois les quatre finies.
        pub fn step(&mut self, stack: &mut Stack, now: u64) -> bool {
            for done in &mut self.closing {
                done.poll(stack, now);
            }
            // Sa place rendue, une sonde rend aussi sa session.
            self.closing.retain(|done| !done.is_released());
            let Some(&port) = HTTPS_PORTS.get(self.next) else {
                return true;
            };
            let target = HttpsTarget {
                address: Ipv4Addr::new(10, 0, 2, 100),
                port,
                name: HTTPS_NAME,
            };
            let running = self
                .running
                .get_or_insert_with(|| Https::new(target, Arc::clone(&self.config)));
            let Some(report) = running.poll(stack, now) else {
                return false;
            };
            let at = format!("https {}:{port} ({HTTPS_NAME})", target.address);
            let finished = match report {
                HttpsReport::Open => {
                    say(&Line::probe(format!(
                        "{at}: handshake done, TLS 1.3, certificate accepted"
                    )));
                    false
                }
                HttpsReport::Answered { status, body } => {
                    say(&Line::probe(format!(
                        "{at}: answer {status}, {} bytes: {}",
                        body.len(),
                        printable(&body)
                    )));
                    true
                }
                HttpsReport::Refused(why) => {
                    say(&Line::probe(format!("{at}: refused ({why:?})")));
                    true
                }
                HttpsReport::Failed(why) => {
                    say(&Line::probe(format!("{at}: probe FAILED: {why}")));
                    true
                }
            };
            if finished {
                // La sonde finie ferme sa session (`close_notify`, puis FIN)
                // aux pas suivants ; la suivante part aussitôt.
                running.poll(stack, now);
                if let Some(done) = self.running.take() {
                    self.closing.push(done);
                }
                self.next = self.next.saturating_add(1);
                if self.next == HTTPS_PORTS.len() {
                    say(&Line::fixed("https probe done"));
                    return true;
                }
            }
            false
        }
    }

    /// La première ligne d'un corps, en ASCII imprimable, 80 caractères au
    /// plus.
    fn printable(body: &[u8]) -> String {
        body.iter()
            .take_while(|&&b| b != b'\n')
            .take(80)
            .map(|&b| {
                if b.is_ascii_graphic() || b == b' ' {
                    char::from(b)
                } else {
                    '.'
                }
            })
            .collect()
    }

    /// Le serveur que la sonde d'Internet interroge.
    pub const WEB: &str = "example.com";

    /// Un pas de la sonde d'Internet ; vrai une fois finie.
    pub fn web_step(web: &mut Web, stack: &mut Stack, now: u64) -> bool {
        let Some(report) = web.poll(stack, now) else {
            return false;
        };
        match report {
            WebReport::Resolved(address) => {
                say(&Line::probe(format!("{WEB} is {address}")));
                false
            }
            WebReport::Connected => {
                say(&Line::probe(format!("tcp connected to {WEB}:80")));
                false
            }
            WebReport::Answered(code) => {
                say(&Line::probe(format!("http answer {code} from {WEB}")));
                true
            }
            WebReport::Failed(why) => {
                say(&Line::probe(format!("web probe FAILED: {why}")));
                true
            }
        }
    }

    /// Un pas de la sonde ; vrai une fois finie.
    pub fn step(probe: &mut Probe, stack: &mut Stack, now: u64) -> bool {
        let Some(report) = probe.poll(stack, now) else {
            return false;
        };
        match report {
            Report::Resolved(addresses) => {
                let list: alloc::vec::Vec<_> = addresses.iter().map(|a| format!("{a}")).collect();
                say(&Line::probe(format!(
                    "{} is {}",
                    TARGET.name,
                    list.join(" ")
                )));
                false
            }
            Report::NotResolved => {
                say(&Line::probe(format!("{} not resolved", TARGET.name)));
                false
            }
            Report::Connected => {
                say(&Line::probe(format!(
                    "tcp connected to {}:{}",
                    TARGET.address, TARGET.port
                )));
                false
            }
            Report::Echoed(bytes) => {
                say(&Line::probe(format!(
                    "tcp echo of {bytes} bytes from {}:{} checked",
                    TARGET.address, TARGET.port
                )));
                true
            }
            Report::Failed(why) => {
                say(&Line::probe(format!("probe FAILED: {why}")));
                true
            }
        }
    }
}

#[unsafe(no_mangle)]
extern "C" fn basalte_main(word: u64) -> ! {
    let messages = StartWord::decode(word).messages;
    let Some(buffer) = Buffer::new(messages) else {
        say(&Line::fixed("no message buffer"));
        process_exit(NO_CARD);
    };
    let address = start_block_address(messages);
    // SAFETY: `init` a projeté la page en lecture seule à l'adresse
    // convenue, avant de démarrer ce seul fil. On en lit l'en-tête.
    let bytes = unsafe { core::slice::from_raw_parts(address as *const u8, START_BYTES) };
    let Ok(block) = StartBlock::read(bytes) else {
        say(&Line::fixed("no start block"));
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
        say(&Line::fixed("no window for the card"));
        process_exit(NO_CARD);
    };
    // La carte virtio d'abord, puis la carte Wi-Fi.
    let endpoint = |index: u8| block.handle(Cap::Endpoint(index)).map_or(0, u64::from);
    let wire = |driver| NetWire {
        messages,
        service: driver,
    };
    let port = match Port::open(wire(endpoint(service("net"))), Page, memory) {
        Err(OpenError::Describe) => Port::open(wire(endpoint(service("wifi"))), Page, memory),
        other => other,
    };
    let port = match port {
        Ok(port) => port,
        Err(OpenError::Describe) => {
            // Pas de carte : rien à servir, fin propre, sans relance.
            say(&Line::fixed("no network card"));
            process_exit(0);
        }
        Err(OpenError::Attach) => {
            say(&Line::fixed("network card held by another client"));
            process_exit(NO_CARD);
        }
    };
    let mac = port.mac();
    let wifi = port.kind() == LinkKind::Wifi;
    say(&journal::card(wifi, mac));
    // Ports, identifiants DNS et numéros de séquence sont tirés à chaque
    // connexion et à chaque question : du processeur, à défaut de l'horloge.
    if hardware_random().is_none() {
        say(&Line::fixed(
            "no hardware random numbers, clock used as seed",
        ));
    }
    let mut manager = Manager::new(
        port,
        Wpa2Supplicant::new(Nonces),
        Stack::new(mac, Box::new(random_bytes)),
        VolatileSecrets::default(),
        Timeouts::default(),
    );
    // Le réseau de l'image (clé d'essai), puis ceux gardés sur le volume.
    // L'entrée n'est projetée que pour le Wi-Fi.
    if wifi {
        let saved = boot_entry(&block, SAVED_ENTRY, SAVED_VA).and_then(saved_entry);
        match saved {
            None => say(&Line::fixed("no saved wifi network in the boot image")),
            Some(Err(why)) => say(&journal::refused(why)),
            Some(Ok((ssid, passphrase))) => {
                if !adopt(&mut manager, ssid, passphrase) {
                    say(&Line::fixed("passphrase not stored"));
                }
                say(&journal::saved(&ssid, true));
            }
        }
    }
    let files = Rc::new(RefCell::new(ArdoiseFiles::new(FilesWire {
        buffer,
        endpoint: endpoint(service("fs")),
    })));
    // Fermé (volume chiffré avant la phrase), le fichier est gardé pour
    // être relu dès que le volume s'ouvre, jamais écrit avant.
    let keeps = keeps_file(files.borrow_mut().probe());
    let backend = keeps.then(|| {
        let shared: Rc<RefCell<dyn Files>> = files.clone();
        Box::new(FileBackend::new(shared, SAVED_FILE)) as Box<dyn Backend>
    });
    let (mut keeper, (found, refused)) = Keeper::open(backend);
    say(&Line::fixed(keeper.keeping().line()));
    for why in refused {
        say(&journal::refused(why));
    }
    for (ssid, passphrase) in found {
        if !adopt(&mut manager, ssid, passphrase) {
            say(&Line::fixed("passphrase not stored"));
        }
        say(&journal::saved(&ssid, false));
    }
    let Some(endpoint) = block.handle(Cap::Receive).map(u64::from) else {
        say(&Line::fixed("no endpoint"));
        process_exit(NO_CARD);
    };
    #[cfg(feature = "essai-sonde")]
    let mut probe = (!wifi).then(|| silex_reseau::Probe::new(sonde::TARGET));
    #[cfg(feature = "essai-sonde")]
    let mut web = wifi.then(|| silex_reseau::Web::new(sonde::WEB, 80));
    #[cfg(feature = "essai-sonde")]
    let mut https = if wifi {
        None
    } else {
        sonde::Sequence::new(&block)
    };
    let mut tracker = Tracker::default();
    let mut answer = Vec::new();
    let mut shown = None;
    let mut recovery = Recovery::Alive;
    let mut lock_check = 0;
    // Jumeaux oubliés, dits coupés au bureau une fois la carte d'accord.
    let mut cuts = Cuts::default();
    loop {
        let now = now_ms();
        // Le volume fermé à la demande : les phrases Wi-Fi que `reseau`
        // tient en mémoire sont oubliées et le fichier n'est plus écrit
        // (il garde les siennes pour le démarrage suivant). Une connexion
        // en cours garde ses clés de session et peut rester. Rouvert, le
        // fichier est relu avant toute écriture et ce qui manque à la
        // mémoire repris. Seule la réponse « verrouillé » du service de
        // fichiers compte : une panne passagère ne change rien.
        if keeps && now >= lock_check {
            lock_check = now.saturating_add(LOCK_CHECK_MS);
            // L'emprunt est rendu avant que le fichier soit relu.
            let probed = volume(files.borrow_mut().stat(SAVED_FILE).map(|_| ()));
            match keeper.follow(probed) {
                Turn::Same => {}
                Turn::Closed => {
                    let profiles = manager.profiles().clone();
                    let forgotten = forget_secrets(&profiles, manager.secrets_mut());
                    // Court : le journal coupe une ligne à 128 octets.
                    say(&journal::locked(forgotten));
                }
                Turn::Opened((found, refused)) => {
                    for why in refused {
                        say(&journal::refused(why));
                    }
                    let read = found.len();
                    let taken =
                        take_back(&mut manager, &mut keeper, found, Instant::from_millis(now));
                    say(&journal::opened(read, taken.adopted, keeper.keeping()));
                    cuts.dropped(taken.twins);
                }
            }
        }
        match cuts.observe(manager.link().uncut()) {
            None => {}
            Some(Cut::Confirmed(twins)) => say(&journal::twins(twins)),
            Some(Cut::Unconfirmed) => say(&journal::uncut()),
        }
        // Un pilote mort est relancé par `init` sur le même point d'appel :
        // le port est rouvert, à des délais bornés, sans relancer `reseau`.
        let found = manager.link_mut().recover(now);
        if found != recovery {
            match found {
                Recovery::Waiting if recovery == Recovery::Alive => {
                    say(&Line::fixed("card driver lost, reopening the port"));
                }
                Recovery::Reopened => say(&journal::reopened(manager.link().tries())),
                Recovery::NoCard => say(&Line::fixed(
                    "card driver has no card any more, retries stopped",
                )),
                Recovery::Alive | Recovery::Waiting => {}
            }
        }
        recovery = if found == Recovery::Reopened {
            Recovery::Alive
        } else {
            found
        };
        manager.link_mut().refresh();
        manager.poll(Instant::from_millis(now));
        let mut changed = false;
        while let Some(event) = manager.next_event() {
            tracker.observe(&event);
            changed = true;
            match journal::event(&event) {
                Some(line) => {
                    say(&line);
                    if matches!(event, Event::Connected(_))
                        && let Some(line) = journal::announcement(manager.status().announcement)
                    {
                        say(&line);
                    }
                }
                // Un balayage fini : une ligne par point d'accès.
                None => {
                    for (rank, bss) in (1..).zip(manager.networks()) {
                        say(&journal::network(rank, bss));
                    }
                }
            }
        }
        #[cfg(feature = "essai-sonde")]
        if manager.status().address.is_some()
            && let Some(running) = probe.as_mut()
            && sonde::step(running, manager.ip_mut(), now)
        {
            probe = None;
        }
        // L'écho vérifié, les sondes HTTPS.
        #[cfg(feature = "essai-sonde")]
        if manager.status().address.is_some()
            && probe.is_none()
            && let Some(running) = https.as_mut()
            && running.step(manager.ip_mut(), now)
        {
            https = None;
        }
        #[cfg(feature = "essai-sonde")]
        if manager.status().address.is_some()
            && let Some(running) = web.as_mut()
            && sonde::web_step(running, manager.ip_mut(), now)
        {
            web = None;
        }
        // Une demande du panneau Réseau, ou la prochaine étape du
        // gestionnaire, un [`TICK_NS`] plus loin.
        let deadline = clock_now(0).unwrap_or(0).saturating_add(TICK_NS);
        if let Some(mut asked) = receive_bytes(buffer, endpoint, deadline) {
            answer.clear();
            if asked.label == STATE_LABEL {
                let state = State {
                    unknown_yet: wifi && keeper.unknown_yet(),
                    downgrade: tracker.downgrade(),
                    uncut: cuts.unconfirmed(),
                    twins: cuts.confirmed(),
                };
                answer.extend_from_slice(&state.encode());
            } else if asked.label == RESEAU_LABEL {
                let mut panel = Panel {
                    manager: &mut manager,
                    tracker: &mut tracker,
                    now: Instant::from_millis(now_ms()),
                };
                jaspe_reseau::serve(&mut panel, &asked.bytes, &mut answer);
                // Ce que le panneau montre, dit au journal quand il change
                // (état et adresse ; jamais la phrase).
                let seen = panel.status().ok().map(|s| journal::panel(&s));
                if seen != shown {
                    if let Some(line) = &seen {
                        say(line);
                    }
                    shown = seen;
                }
            }
            // La demande a pu porter une phrase secrète.
            wipe(&mut asked.bytes);
            let _ = reply_bytes(buffer, asked.label, &answer);
            changed |= asked.label == RESEAU_LABEL;
        }
        if changed {
            let profiles = manager.profiles().clone();
            match keeper.update(&profiles, manager.secrets_mut()) {
                Saved::Unchanged => {}
                Saved::Written => say(&Line::fixed("saved networks written")),
                Saved::Refused => say(&Line::fixed(
                    "FAILED: saved networks not written, the volume refused them",
                )),
                Saved::TooLarge => say(&Line::fixed(
                    "FAILED: saved networks not written, beyond the file bound",
                )),
            }
        }
    }
}

/// Ce que le service de fichiers dit du volume quand on lui demande le
/// fichier des réseaux (son nom ne se cherche pas sans la clé) : seul
/// « verrouillé » ferme, ce qui ne répond pas reste inconnu. L'ouverture
/// de la racine ne suffit pas : Ardoise la sert aussi volume fermé.
fn volume(stat: Result<(), FilesError>) -> Volume {
    match stat {
        Ok(()) | Err(FilesError::NotFound) => Volume::Open,
        Err(FilesError::Locked) => Volume::Locked,
        Err(_) => Volume::Unknown,
    }
}
