//! `aiguillage` : le point d'appel du bureau vers l'inventaire de Quartz,
//! `reglagesd` et `reseau`, service de Basalte.
//!
//! ```text
//! caps = [receive, endpoint:inventory, endpoint:reglages, endpoint:reseau, log]
//! ```
//!
//! Un service de Basalte a huit capacités au plus, et le bureau les a
//! toutes : il tient le point d'appel de l'aiguillage à la place de celui
//! de l'inventaire. Chaque appel reçu est suivi tel quel — mot `info`,
//! quatre mots, octets du tampon de messages — au service de son protocole
//! (`silex_pilotes::aiguillage::route`), et la réponse revient telle quelle.
//! L'aiguillage ne lit ni n'écrit le contenu : la phrase secrète d'un
//! réseau Wi-Fi le traverse sans être regardée ni écrite au journal. Aucune
//! poignée ne passe (le tampon n'en accepte aucune). Un protocole inconnu,
//! ou un service qui ne répond pas (`reseau` sans carte a fini), reçoit une
//! réponse vide sous l'étiquette `UNREACHABLE`.
#![no_std]
#![no_main]

use basalte_manifest::start::{START_BYTES, StartBlock, start_block_address};
use basalte_manifest::{Cap, StartWord};
use basalte_sys::heap::{ProcessHeap, heap_words};
use basalte_sys::{
    INFO_NOTIFICATION, call, debug_write, log_write, message_info, process_exit, receive, reply,
};
use silex_messages::{Buffer, label_of};
use silex_pilotes::aiguillage::{Route, UNREACHABLE, route};

/// Borne du tas (un morceau de 2 Mio, l'unité de Basalte) : rien n'est
/// alloué ici, mais une bibliothèque liée en demande un.
const HEAP_BYTES: usize = 2 << 20;

#[global_allocator]
static HEAP: ProcessHeap<{ heap_words(HEAP_BYTES) }> = ProcessHeap::new();

/// Points d'appel des services, dans l'ordre de `caps`.
const INVENTORY_SERVICE: u64 = 3;
const REGLAGES_SERVICE: u64 = 4;
const RESEAU_SERVICE: u64 = 5;
/// Après `log` (poignée 6) : le service d'arrêt.
const ARRET_SERVICE: u64 = 7;
/// Code de sortie : bloc de départ illisible ou capacité absente.
const FAILED_BLOCK: u64 = 0xA2_0001;
/// Ce qui suit d'un mot `info` : la longueur des octets (bits 0 à 8) et
/// l'étiquette du protocole (16 à 47) ; jamais de poignée, d'échéance ni
/// de marque de notification.
const PASSED: u64 = 0x1FF | (0xFFFF_FFFF << 16);

/// Écrit une ligne au journal (`log`), préfixée par le noyau du nom du
/// service.
fn say(log: u64, text: &[u8]) {
    if log == 0 || log_write(log, text).is_err() {
        let _ = debug_write(b"aiguillage: ");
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
    say(log, b"ready");
    loop {
        let asked = match receive(endpoint, u64::MAX) {
            Ok(message) if message.info & INFO_NOTIFICATION == 0 => message,
            _ => continue,
        };
        let target = match route(label_of(asked.info)) {
            Some(Route::Inventory) => Some(INVENTORY_SERVICE),
            Some(Route::Reglages) => Some(REGLAGES_SERVICE),
            Some(Route::Reseau) => Some(RESEAU_SERVICE),
            Some(Route::Arret) => Some(ARRET_SERVICE),
            None => None,
        };
        // Les octets de la demande sont déjà dans le tampon : ils repartent
        // tels quels, sans poignée, et la réponse y arrive à leur place.
        let info = asked.info & PASSED;
        let answer = target.and_then(|service| call(service, info, asked.words).ok());
        // Un appelant mort entre-temps n'attend plus de réponse.
        let _ = match answer {
            Some(answer) => reply(answer.info & PASSED, answer.words),
            None => reply(message_info(0, 0, UNREACHABLE, false), [0; 4]),
        };
        // Rien d'un message (une phrase secrète) ne reste dans le tampon.
        buffer.wipe();
    }
}
