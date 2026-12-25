//! Les fils du bureau autres que celui de l'écran : chacun appelle les
//! services lents à sa place, avec son tampon de messages et sa pile.

use core::cell::UnsafeCell;

use basalte_abi::{THREAD_SPEC_VERSION, ThreadSpec};
use basalte_sys::{
    ACCESS_READ, ACCESS_WRITE, Error, INIT_SELF, handle_close, memory_create, memory_map,
    process_exit, thread_create,
};
use silex_messages::Buffer;

/// Leur pile : leurs appels n'ont que quelques niveaux.
const STACK_BYTES: usize = 128 << 10;
/// Code de sortie : le tampon de messages d'un fil manque.
const FAILED_BUFFER: u64 = 0xB0_0009;

/// La pile d'un fil.
#[repr(C, align(16))]
pub struct Stack(UnsafeCell<[u8; STACK_BYTES]>);

// SAFETY: seul le noyau en lit l'adresse, pour le fil à qui elle est donnée,
// qui est seul à s'en servir ([`spawn`] : une pile par fil).
unsafe impl Sync for Stack {}

impl Stack {
    /// Pile neuve.
    pub const fn new() -> Self {
        Self(UnsafeCell::new([0; STACK_BYTES]))
    }
}

/// Lance le fil d'entrée `entry` sur `stack`, une page pour ses messages
/// projetée en `messages`. Il vit autant que le bureau. Chaque fil a sa pile
/// et son adresse, qui ne servent qu'à lui.
///
/// # Errors
/// Le refus du noyau.
pub fn spawn(entry: u64, stack: &'static Stack, messages: u64) -> Result<(), Error> {
    let page = memory_create(1)?;
    memory_map(
        u64::from(INIT_SELF),
        page,
        messages,
        0,
        1,
        ACCESS_READ | ACCESS_WRITE,
    )?;
    let spec = ThreadSpec {
        version: THREAD_SPEC_VERSION,
        entry,
        stack: stack.0.get() as u64 + STACK_BYTES as u64,
        handles: page,
        ..ThreadSpec::default()
    };
    let thread = thread_create(u64::from(INIT_SELF), &spec)?;
    // Personne ne l'attend.
    let _ = handle_close(thread);
    Ok(())
}

/// Le tampon de messages du fil appelant, projeté en `messages` ; le
/// processus s'arrête s'il manque.
pub fn buffer(messages: u64) -> Buffer {
    Buffer::new(messages).unwrap_or_else(|| process_exit(FAILED_BUFFER))
}
