//! `reglagesd` : le magasin des réglages de Silex, service de Basalte.
//!
//! ```text
//! caps = [receive, endpoint:fs, log]
//! ```
//!
//! Le manifeste ne lui donne que son point de réception, le droit
//! d'appeler le service de fichiers de la partition d'essai (`ardoised`)
//! et son journal, chaque poignée lue par sa capacité. Il sert le protocole
//! de `jaspe_reglages::wire` (étiquette [`REGLAGES_LABEL`]) : son seul
//! appelant est le bureau, où vivent le bureau, qui suit les réglages, et
//! Réglages, qui les écrit. Il ne tient aucun droit sur le disque, aucun
//! périphérique, aucun autre service.
//!
//! Les réglages sont gardés dans le fichier `.reglages` de son dossier
//! privé (`prive/reglages/`, sa seule racine chez Ardoise 0.17.0) quand le
//! volume de la partition d'essai répond ; sinon (pas
//! de partition, partition refusée), en mémoire seulement. Il le dit au
//! journal au démarrage, et Réglages le dit à l'écran.
#![no_std]
#![no_main]

extern crate alloc;

use alloc::boxed::Box;
use alloc::rc::Rc;
use alloc::vec::Vec;
use core::cell::RefCell;

use basalte_manifest::start::{START_BYTES, StartBlock, start_block_address};
use basalte_manifest::{Cap, StartWord};
use basalte_sys::heap::{ProcessHeap, heap_words};
use basalte_sys::{debug_write, log_write, process_exit};
use jaspe_bureau::Files;
use jaspe_reglages::Backend;
use jaspe_reglages::wire::Request;
use silex_messages::{Buffer, FilesWire, receive_bytes, reply_bytes};
use silex_pilotes::files::ArdoiseFiles;
use silex_pilotes::manifeste::service;
use silex_pilotes::octets::REGLAGES_LABEL;
use silex_pilotes::settings::{
    FORGOTTEN_LINE, FileBackend, SETTINGS_FILE, forget_when_closed, keeping_change, keeping_line,
    keeps_file, settings_service,
};

/// Borne du tas (un morceau de 2 Mio, l'unité de Basalte) : le magasin,
/// son fichier (8 Kio au plus) et les tampons d'un message.
const HEAP_BYTES: usize = 2 << 20;

#[global_allocator]
static HEAP: ProcessHeap<{ heap_words(HEAP_BYTES) }> = ProcessHeap::new();

/// Identité sous laquelle le magasin sert son appelant : le bureau, où
/// Réglages s'exécute aussi.
const CALLER: &str = jaspe_reglages::silex::DESKTOP;
/// Code de sortie : bloc de départ illisible ou capacité absente.
const FAILED_BLOCK: u64 = 0xC1_0001;

/// Écrit une ligne au journal (`log`), préfixée par le noyau du nom du
/// service.
fn say(log: u64, text: &[u8]) {
    if log == 0 || log_write(log, text).is_err() {
        let _ = debug_write(b"reglages: ");
        let _ = debug_write(text);
        let _ = debug_write(b"\n");
    }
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
    // Le volume de la partition d'essai : il répond une fois monté ou
    // formaté ; s'il a refusé la partition, il s'est arrêté. Fermé, il
    // garde le fichier des réglages pour la relecture qui suit le
    // déverrouillage.
    let files_service = block
        .handle(Cap::Endpoint(service("fs")))
        .map_or(0, u64::from);
    let mut files = ArdoiseFiles::new(FilesWire {
        buffer,
        endpoint: files_service,
    });
    let files: Option<Rc<RefCell<dyn Files>>> =
        keeps_file(files.probe()).then(|| Rc::new(RefCell::new(files)) as _);
    let file = |files: &Rc<RefCell<dyn Files>>| {
        Box::new(FileBackend::new(Rc::clone(files), SETTINGS_FILE)) as Box<dyn Backend>
    };
    let backend = files.as_ref().map(file);
    let Some(mut service) = settings_service(backend) else {
        say(log, b"FAILED: settings schemas refused");
        process_exit(FAILED_BLOCK);
    };
    say(log, keeping_line(service.keeping()));
    let mut answer = Vec::new();
    loop {
        let Some(asked) = receive_bytes(buffer, endpoint, u64::MAX) else {
            continue;
        };
        answer.clear();
        if asked.label == REGLAGES_LABEL {
            // Le bureau demande la relecture du fichier quand le volume
            // s'ouvre (Jaspe 0.72.0), et aussi quand il vient de le
            // verrouiller (Silex 0.46.0) : fermé, ce qui en a été lu est
            // oublié jusqu'à la relecture suivante. Le journal dit le
            // nouvel endroit.
            if matches!(Request::decode(&asked.bytes), Some(Request::Reload))
                && let Some(files) = files.as_ref()
                && forget_when_closed(&mut service, file(files))
            {
                say(log, FORGOTTEN_LINE);
            }
            let before = service.keeping();
            service.handle(CALLER, &asked.bytes, &mut answer);
            if let Some(line) = keeping_change(before, service.keeping()) {
                say(log, line);
            }
        }
        // Un autre protocole : réponse vide, que le client refuse.
        let _ = reply_bytes(buffer, REGLAGES_LABEL, &answer);
    }
}
