//! `racine` : liste la racine du volume ext4 du disque et l'écrit au
//! journal du noyau, puis finit.
//!
//! Le manifeste ne lui donne que le droit d'appeler `ext4d`
//! (`endpoint:ext4`) et son journal (`log`), chaque poignée lue par sa
//! capacité. `ext4d` sert le volume en
//! lecture seule ; il ne tient lui-même que le point d'appel du relais de
//! lecture seule de Quartz, jamais celui du pilote : rien sur ce chemin ne
//! sait écrire le disque.
//!
//! Sans disque, ou sans volume ext4 servi, `racine` le dit et finit :
//! le bureau n'en dépend pas.
#![no_std]
#![no_main]

use core::sync::atomic::{AtomicU64, Ordering};

use ardoise_proto::{Client, Error as FsError, Words};
use basalte_abi::BUFFER_DATA;
use basalte_manifest::start::{START_BYTES, StartBlock, start_block_address};
use basalte_manifest::{Cap, StartWord};
use basalte_sys::heap::{ProcessHeap, heap_words};
use basalte_sys::{Error, call, debug_write, log_write, message_info, process_exit};
use silex_pilotes::disk::list_root;
use silex_pilotes::manifeste::service;

/// Borne du tas (un morceau de 2 Mio, l'unité de Basalte) : il ne grandit
/// qu'à la demande et rien n'est alloué ici, mais une bibliothèque liée
/// en demande un.
const HEAP_BYTES: usize = 2 << 20;

#[global_allocator]
static HEAP: ProcessHeap<{ heap_words(HEAP_BYTES) }> = ProcessHeap::new();

/// Noms de la racine écrits au journal, au plus.
const SHOWN: u64 = 12;

/// Codes de sortie.
const FAILED_BLOCK: u64 = 0xA0_0001;
const NOT_LISTED: u64 = 0xA0_0002;

/// Poignée du journal de service (capacité `log`) ; 0 sans elle.
static LOG: AtomicU64 = AtomicU64::new(0);

/// Écrit la ligne `racine: <text>` au journal du noyau.
fn say(text: &[u8]) {
    match LOG.load(Ordering::Relaxed) {
        0 => {
            let _ = debug_write(b"racine: ");
            let _ = debug_write(text);
            let _ = debug_write(b"\n");
        }
        log => {
            let _ = log_write(log, text);
        }
    }
}

/// Le point d'appel vers `ext4d` (modèle : `FsLink` d'`ardoise-rt`) : les
/// données d'une demande, 256 octets au plus, passent par le tampon de
/// messages du fil.
struct Ext4Wire {
    /// Page du tampon de messages du fil.
    messages: u64,
    /// Point d'appel d'`ext4d`.
    endpoint: u64,
}

impl ardoise_proto::Link for Ext4Wire {
    type Error = Error;

    fn call(
        &mut self,
        words: Words,
        data: &[u8],
        reply: &mut [u8; ardoise_proto::DATA_MAX],
    ) -> Result<(Words, usize), Error> {
        let data = data.get(..ardoise_proto::DATA_MAX).unwrap_or(data);
        for (offset, byte) in (BUFFER_DATA..).zip(data) {
            // SAFETY: au plus 256 octets à partir de `BUFFER_DATA`, dans la
            // page du tampon de messages qu'`init` a projetée en lecture
            // et écriture pour la vie du processus ; ce seul fil y écrit,
            // hors de tout appel.
            unsafe { ((self.messages + offset) as *mut u8).write_volatile(*byte) };
        }
        let info = message_info(data.len() as u64, 0, ardoise_proto::LABEL, false);
        let answer = call(self.endpoint, info, words)?;
        // Longueur des données de la réponse : bits 0 à 8 du mot `info`.
        let len = ((answer.info & 0x1FF) as usize).min(ardoise_proto::DATA_MAX);
        for (offset, byte) in (BUFFER_DATA..).zip(reply.iter_mut().take(len)) {
            // SAFETY: même page, lue hors de tout appel.
            *byte = unsafe { ((self.messages + offset) as *const u8).read_volatile() };
        }
        Ok((answer.words, len))
    }
}

#[unsafe(no_mangle)]
extern "C" fn basalte_main(word: u64) -> ! {
    let messages = StartWord::decode(word).messages;
    if messages == 0 {
        say(b"no message buffer");
        process_exit(FAILED_BLOCK);
    }
    let address = start_block_address(messages);
    // SAFETY: `init` a projeté la page en lecture seule à l'adresse
    // convenue, avant de démarrer ce seul fil. On en lit l'en-tête.
    let bytes = unsafe { core::slice::from_raw_parts(address as *const u8, START_BYTES) };
    let Ok(block) = StartBlock::read(bytes) else {
        say(b"no start block");
        process_exit(FAILED_BLOCK);
    };
    LOG.store(
        block.handle(Cap::Log).map_or(0, u64::from),
        Ordering::Relaxed,
    );
    let endpoint = block
        .handle(Cap::Endpoint(service("ext4")))
        .map_or(0, u64::from);
    let mut client = Client::new(Ext4Wire { messages, endpoint });
    match list_root(&mut client, SHOWN, &mut say) {
        Ok(_) => process_exit(0),
        Err(FsError::Refused(_)) => say(b"no root listed: refused by the ext4 service"),
        Err(FsError::Link(_)) => say(b"no root listed: ext4 service not reachable"),
        Err(_) => say(b"no root listed: answer outside the protocol"),
    }
    process_exit(NOT_LISTED)
}
