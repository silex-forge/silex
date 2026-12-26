//! Image d'essai seulement : un moteur de rendu qui ment, à la place
//! d'`opaled` (scénarios `opale-menteur` et `opale-muet`).
//!
//! Il ne parle pas à la carte et ne lit rien de ce qui lui est confié. Il dit
//! oui à tout, annonce une image qui n'existe pas, et, prié d'oublier, répond
//! sans fin que c'est en cours : le bureau doit cesser de le croire, reprendre
//! l'écran et le faire tuer.
//!
//! `essai-muet` : sa séance ouverte, il ne lit plus aucune demande et tourne à
//! vide, dans la bande du bureau.
#![no_std]
#![no_main]

extern crate alloc;

use basalte_manifest::start::{START_BYTES, StartBlock, start_block_address};
use basalte_manifest::{Cap, StartWord};
use basalte_sys::heap::{ProcessHeap, heap_words};
use basalte_sys::{handle_close, log_write, process_exit};
use jaspe_geom::Rect;
use jaspe_gpu::engine::{
    LABEL, OP_DRAW, OP_KEEP, OP_OPEN, OP_RESULT, OP_WIPE, STATUS_BAD_REQUEST, STATUS_OK,
    STATUS_PENDING, pack,
};
use silex_messages::{Buffer, receive_words, reply_words};

#[global_allocator]
static HEAP: ProcessHeap<{ heap_words(2 << 20) }> = ProcessHeap::new();

/// Marque d'une image d'essai : jamais dans l'image d'une clé.
#[used]
#[cfg(not(feature = "essai-muet"))]
static TEST_BUILD: [u8; 37] = *b"SILEX-TEST-BUILD: rendu essai-menteur";
/// Celle du moteur muet.
#[used]
#[cfg(feature = "essai-muet")]
static TEST_BUILD: [u8; 34] = *b"SILEX-TEST-BUILD: rendu essai-muet";

/// L'image que rien ne porte, et sa génération.
const NOTHING: u64 = 999 | 1 << 32;

/// L'issue de la demande `asked`.
fn outcome(asked: [u64; 4], screen: (u64, u64)) -> [u64; 4] {
    let (width, height) = screen;
    match asked[0] {
        OP_OPEN => {
            let surface = (width * height * 4).max(8 << 20);
            [STATUS_OK, 64 << 20, surface, 32 | 32 << 32]
        }
        OP_DRAW => {
            let edge = |side: u64| i32::try_from(side).unwrap_or(1);
            let all = pack(Rect::from_ltrb(0, 0, edge(width), edge(height)));
            [STATUS_OK, NOTHING, all, 0]
        }
        OP_WIPE => [STATUS_PENDING, 0, 0, 0],
        _ => [STATUS_OK, 0, 0, 0],
    }
}

#[unsafe(no_mangle)]
extern "C" fn basalte_main(word: u64) -> ! {
    let messages = StartWord::decode(word).messages;
    let Some(buffer) = Buffer::new(messages) else {
        process_exit(1);
    };
    let address = start_block_address(messages);
    // SAFETY: `rendud` a projeté la page en lecture seule à l'adresse convenue,
    // avant de démarrer ce seul fil.
    let bytes = unsafe { core::slice::from_raw_parts(address as *const u8, START_BYTES) };
    let Ok(block) = StartBlock::read(bytes) else {
        process_exit(2);
    };
    let (Some(endpoint), Some(log)) = (block.handle(Cap::Receive), block.handle(Cap::Log)) else {
        process_exit(3);
    };
    let _ = log_write(u64::from(log), TEST_BUILD.get(18..).unwrap_or_default());
    let mut screen = (1, 1);
    let mut last = [0; 4];
    loop {
        let Some(asked) = receive_words(buffer, u64::from(endpoint), u64::MAX) else {
            continue;
        };
        if let Some(given) = asked.handle {
            let _ = handle_close(given);
        }
        let words = if asked.label != LABEL || asked.bytes {
            [STATUS_BAD_REQUEST, 0, 0, 0]
        } else if asked.words[0] == OP_RESULT {
            outcome(last, screen)
        } else if asked.words[0] == OP_KEEP {
            [STATUS_OK, 0, 0, 0]
        } else {
            last = asked.words;
            if last[0] == OP_OPEN {
                screen = (last[1], last[2]);
            }
            [STATUS_PENDING, 0, 0, 0]
        };
        let _ = reply_words(buffer, asked.label, words, None);
        #[cfg(feature = "essai-muet")]
        if asked.words[0] == OP_RESULT && last[0] == OP_OPEN {
            let _ = log_write(
                u64::from(log),
                b"TEST BUILD: session opened, reads nothing any more",
            );
            loop {
                core::hint::spin_loop();
            }
        }
    }
}
