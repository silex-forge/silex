//! Le fil des clés : un second fil du bureau, seul à appeler le service des
//! clés d'Ardoise, qui peut y passer de longues secondes. Le bureau lui parle
//! par la boîte [`BOARD`] (`silex_pilotes::relay`), sans jamais l'attendre.
//!
//! Tout ce que les deux fils partagent est ici : la boîte, sous son verrou,
//! et la sonnette [`BELL`]. Le tas du processus est fait pour plusieurs fils ;
//! le journal prend une ligne par appel au noyau.

use alloc::rc::Rc;
use core::cell::{Cell, UnsafeCell};
use core::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};

use basalte_sys::{Error, clock_now, futex_wait, futex_wake, thread_entry, thread_yield};
use silex_messages::{FilesWire, FilesWireWithin};
use silex_pilotes::keys::{ArdoiseKeys, Told};
use silex_pilotes::relay::{self, Board, Guarded, Remote, turn};

use crate::fils::{self, Stack};
use crate::{NS_PER_MS, say};

/// Où le tampon de messages du fil des clés est projeté.
const MESSAGES_VA: u64 = 360 << 30;
/// Tous les combien il relit l'état des clés sans qu'on le lui demande.
const READ_NS: u64 = 250 * NS_PER_MS;

/// La boîte et son verrou.
pub struct Shared {
    taken: AtomicBool,
    board: UnsafeCell<Board>,
}

// SAFETY: la boîte n'est empruntée que sous `taken` (`Guarded::with`), par un
// fil à la fois ; tout ce qu'elle contient (`Vec`, nombres) passe d'un fil à
// l'autre.
unsafe impl Sync for Shared {}

impl Guarded for &'static Shared {
    /// Tenue le temps de déplacer quelques mots, jamais pendant un appel au
    /// noyau ; trouvée prise, le fil cède son cœur à l'autre.
    fn with<R>(&self, f: impl FnOnce(&mut Board) -> R) -> R {
        while self
            .taken
            .compare_exchange(false, true, Ordering::Acquire, Ordering::Relaxed)
            .is_err()
        {
            thread_yield();
        }
        // SAFETY: `taken` est à ce fil et à lui seul jusqu'à son rendu
        // ci-dessous ; aucun `f` de l'assemblage ne rappelle `with`.
        let result = f(unsafe { &mut *self.board.get() });
        self.taken.store(false, Ordering::Release);
        result
    }
}

/// La boîte des deux fils.
pub static BOARD: Shared = Shared {
    taken: AtomicBool::new(false),
    board: UnsafeCell::new(Board::new()),
};

/// Avance à chaque demande : le fil des clés y dort.
static BELL: AtomicU32 = AtomicU32::new(0);

/// Le point d'appel du service de fichiers de la partition.
static FILES: AtomicU64 = AtomicU64::new(0);

/// Image d'essai : combien de lectures de l'état échouent d'abord.
static FAILING: AtomicU32 = AtomicU32::new(0);

static STACK: Stack = Stack::new();

/// Réveille le fil des clés.
fn ring() {
    BELL.fetch_add(1, Ordering::Release);
    let _ = futex_wake(&BELL, 1);
}

/// Le service des clés vu du bureau.
pub fn remote() -> Remote<&'static Shared, fn()> {
    Remote::new(&BOARD, ring)
}

/// Le service est-il pris par une opération de clés ?
pub fn working() -> bool {
    relay::working(&&BOARD)
}

/// Attend une lecture neuve de l'état, `wait` nanosecondes au plus : au
/// démarrage seulement, avant que le bureau soit servi.
pub fn fresh(wait: u64, mut pause: impl FnMut()) {
    let seen = relay::reads(&&BOARD);
    let until = clock_now(0).map_or(0, |now| now.saturating_add(wait));
    ring();
    while relay::reads(&&BOARD) == seen && clock_now(0).is_ok_and(|now| now < until) {
        pause();
    }
}

thread_entry!(silex_keys_entry => keys_thread);

/// Lance le fil des clés, qui appelle `files` ; ses `failing` premières
/// lectures de l'état échouent (image d'essai).
///
/// # Errors
/// Le refus du noyau.
pub fn spawn(files: u64, failing: u32) -> Result<(), Error> {
    FILES.store(files, Ordering::Relaxed);
    FAILING.store(failing, Ordering::Relaxed);
    fils::spawn(silex_keys_entry as *const () as u64, &STACK, MESSAGES_VA)
}

extern "C" fn keys_thread(_: u64) -> ! {
    let buffer = fils::buffer(MESSAGES_VA);
    let wait = Rc::new(Cell::new(0));
    let ardoise = ArdoiseKeys::waiting(
        FilesWireWithin {
            wire: FilesWire {
                buffer,
                endpoint: FILES.load(Ordering::Relaxed),
            },
            wait: {
                let wait = Rc::clone(&wait);
                move |_: [u64; 4], _: &[u8]| wait.get()
            },
        },
        wait,
    );
    let aftermath = ardoise.aftermath();
    #[cfg(feature = "essai-plein")]
    let ardoise = silex_pilotes::keys::FailingReads::new(ardoise, FAILING.load(Ordering::Relaxed));
    let mut keys = Told::after(ardoise, say, Rc::clone(&aftermath));
    loop {
        turn(&&BOARD, &mut keys, || aftermath.band());
        // La sonnette d'abord : une demande posée après cette lecture la
        // change, et le sommeil est refusé.
        let bell = BELL.load(Ordering::Acquire);
        if !(&BOARD).with(|b| b.waiting()) {
            let until = clock_now(0).map_or(0, |now| now.saturating_add(READ_NS));
            let _ = futex_wait(&BELL, bell, until);
        }
    }
}
