//! Le fil des shells : seul à demander à `terminald` la mort d'un shell, qui
//! peut tarder. Le bureau note ce qui doit mourir dans [`SHELLS`] et y lit où
//! cela en est, sans jamais attendre (`silex_pilotes::shell`).

use core::sync::atomic::{AtomicU32, AtomicU64, Ordering};

use basalte_sys::{Error, clock_now, futex_wait, futex_wake, thread_entry};
use silex_messages::BytesWire;
use silex_pilotes::shell::{BURY_AGAIN_NS, Shells};

use crate::fils::{self, Stack};

/// Où le tampon de messages de ce fil est projeté.
const MESSAGES_VA: u64 = 361 << 30;
/// Ce qu'il attend une réponse (ns) : personne n'attend la sienne.
const WAIT_NS: u64 = 250_000_000;

/// Les shells des fenêtres de « Terminal ».
pub static SHELLS: Shells = Shells::new(ring);

/// Avance à chaque fermeture demandée : le fil y dort.
static BELL: AtomicU32 = AtomicU32::new(0);

/// Le point d'appel de `terminald`.
static TERMINAL: AtomicU64 = AtomicU64::new(0);

static STACK: Stack = Stack::new();

fn ring() {
    BELL.fetch_add(1, Ordering::Release);
    let _ = futex_wake(&BELL, 1);
}

thread_entry!(silex_shells_entry => shells_thread);

/// Lance le fil des shells, qui appelle `terminal`.
///
/// # Errors
/// Le refus du noyau.
pub fn spawn(terminal: u64) -> Result<(), Error> {
    TERMINAL.store(terminal, Ordering::Relaxed);
    fils::spawn(silex_shells_entry as *const () as u64, &STACK, MESSAGES_VA)
}

extern "C" fn shells_thread(_: u64) -> ! {
    let mut wire = BytesWire {
        buffer: fils::buffer(MESSAGES_VA),
        endpoint: TERMINAL.load(Ordering::Relaxed),
    };
    loop {
        // La sonnette d'abord : une fermeture notée après cette lecture la
        // change, et le sommeil est refusé.
        let bell = BELL.load(Ordering::Acquire);
        let until = if SHELLS.bury(&mut wire, WAIT_NS) {
            u64::MAX
        } else {
            clock_now(0).map_or(0, |now| now.saturating_add(BURY_AGAIN_NS))
        };
        let _ = futex_wait(&BELL, bell, until);
    }
}
