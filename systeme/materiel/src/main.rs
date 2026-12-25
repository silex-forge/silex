//! `materiel` : décrit au bureau les disques et le micrologiciel, pour
//! l'application « Matériel ».
//!
//! ```text
//! caps = [receive, endpoint:disk, smbios, log]
//! ```
//!
//! Le bureau ne doit tenir ni le point d'appel du relais du disque, qui
//! laisse lire tout le disque, ni la copie des tables SMBIOS, qui porte
//! les numéros de série de la machine. Ce service les tient à sa place et
//! ne fait que deux choses : demander au relais (lecture seule) les lignes
//! d'inventaire du disque, jamais un bloc, et lire une fois au démarrage
//! le fabricant et la version du micrologiciel, rien d'autre des tables.
//! L'analyse et le protocole sont dans `silex_pilotes::materiel`, essayés
//! sur l'hôte. Le journal dit ce qui a été lu, jamais les valeurs.
#![no_std]
#![no_main]

extern crate alloc;

use alloc::vec::Vec;

use basalte_manifest::start::{START_BYTES, StartBlock, start_block_address};
use basalte_manifest::{Cap, StartWord};
use basalte_sys::heap::{ProcessHeap, heap_words};
use basalte_sys::{
    ACCESS_READ, Error, INIT_SELF, call_until, clock_now, debug_write, handle_info, log_write,
    memory_map, message_info, process_exit,
};
use quartz_wire::Words;
use quartz_wire::inventory::Link;
use silex_messages::{Buffer, receive_bytes, reply_bytes};
use silex_pilotes::manifeste::service;
use silex_pilotes::materiel::{DISK_DEADLINE_NS, Firmware, LABEL, firmware, lines, serve};

/// Borne du tas (un morceau de 2 Mio, l'unité de Basalte) : quelques lignes.
const HEAP_BYTES: usize = 2 << 20;

#[global_allocator]
static HEAP: ProcessHeap<{ heap_words(HEAP_BYTES) }> = ProcessHeap::new();

/// Code de sortie : bloc de départ illisible ou capacité absente.
const FAILED_BLOCK: u64 = 0xD1_0001;
/// Où la copie SMBIOS est projetée : loin du binaire et du tas.
const TABLES_VA: u64 = 64 << 30;
const PAGE: u64 = 4096;
/// Pages de la copie, au plus (Basalte n'en remet pas plus de 64 Kio).
const TABLES_PAGES: u64 = 16;

/// Écrit une ligne au journal (`log`), préfixée par le noyau du nom du
/// service.
fn say(log: u64, text: &[u8]) {
    if log == 0 || log_write(log, text).is_err() {
        let _ = debug_write(b"materiel: ");
        let _ = debug_write(text);
        let _ = debug_write(b"\n");
    }
}

/// Le relais de lecture seule du disque, appelé avec une échéance commune
/// à tous les appels d'une lecture.
struct Disk {
    endpoint: u64,
    /// Fin de la lecture en cours (ns, horloge monotone).
    deadline: u64,
    /// Page du tampon de messages du fil (échéance de `call_until`).
    messages: u64,
}

impl Link for Disk {
    type Error = Error;

    fn call(&mut self, label: u32, words: Words) -> Result<Words, Error> {
        let info = message_info(0, 0, label, false);
        // SAFETY: page du tampon de messages de ce seul fil, projetée en
        // lecture et écriture par `init` pour la vie du processus.
        unsafe { call_until(self.messages, self.endpoint, info, words, self.deadline) }
            .map(|answer| answer.words)
    }
}

/// Le fabricant et la version du micrologiciel, lus dans la copie `tables`.
fn read_firmware(tables: u64) -> Option<Firmware> {
    let bytes = handle_info(tables, 0).ok()?.bytes;
    let pages = (bytes / PAGE).min(TABLES_PAGES);
    if pages == 0 {
        return None;
    }
    memory_map(
        u64::from(INIT_SELF),
        tables,
        TABLES_VA,
        0,
        pages,
        ACCESS_READ,
    )
    .ok()?;
    let len = usize::try_from(pages * PAGE).ok()?;
    // SAFETY: `pages` pages entières viennent d'être projetées en lecture à
    // `TABLES_VA`, où rien d'autre n'est projeté, et le restent pour la vie
    // du processus ; la mémoire est scellée par le noyau, personne ne
    // l'écrit.
    firmware(unsafe { core::slice::from_raw_parts(TABLES_VA as *const u8, len) })
}

#[unsafe(no_mangle)]
extern "C" fn basalte_main(word: u64) -> ! {
    let messages = StartWord::decode(word).messages;
    let Some(buffer) = Buffer::new(messages) else {
        say(0, b"no message buffer");
        process_exit(FAILED_BLOCK);
    };
    let address = start_block_address(messages);
    // SAFETY: `init` a projeté la page en lecture seule à l'adresse
    // convenue, avant de démarrer ce seul fil. On en lit l'en-tête.
    let bytes = unsafe { core::slice::from_raw_parts(address as *const u8, START_BYTES) };
    let Ok(block) = StartBlock::read(bytes) else {
        say(0, b"no start block");
        process_exit(FAILED_BLOCK);
    };
    let log = block.handle(Cap::Log).map_or(0, u64::from);
    let Some(endpoint) = block.handle(Cap::Receive).map(u64::from) else {
        say(log, b"no endpoint");
        process_exit(FAILED_BLOCK);
    };
    let mut disk = Disk {
        endpoint: block
            .handle(Cap::Endpoint(service("disk")))
            .map_or(0, u64::from),
        deadline: 0,
        messages,
    };
    // Pas de copie : le chargeur n'a rien transmis, ou le noyau a refusé.
    let found = block
        .handle(Cap::Smbios)
        .and_then(|tables| read_firmware(u64::from(tables)));
    say(
        log,
        if found.is_some() {
            b"firmware vendor and version read, nothing else kept"
        } else {
            b"no firmware vendor or version"
        },
    );
    let mut held = Vec::new();
    loop {
        let Some(asked) = receive_bytes(buffer, endpoint, u64::MAX) else {
            continue;
        };
        // Un autre protocole : réponse vide.
        let answer = if asked.label == LABEL {
            serve(&asked.bytes, &mut held, || {
                // Sans horloge, échéance passée : pas de disque, pas de gel.
                disk.deadline = clock_now(0).map_or(0, |now| now.saturating_add(DISK_DEADLINE_NS));
                lines(&mut disk, found.as_ref())
            })
        } else {
            Vec::new()
        };
        let _ = reply_bytes(buffer, LABEL, &answer);
    }
}
