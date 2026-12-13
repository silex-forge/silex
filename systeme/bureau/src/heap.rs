//! Tas du processus : deux tas de `basalte-heap` (16 Mio chacun, la borne
//! de cette crate) sur une région projetée une fois pour toutes au
//! démarrage. Le processus n'a qu'un fil.

use core::alloc::{GlobalAlloc, Layout};
use core::cell::UnsafeCell;
use core::sync::atomic::{AtomicBool, Ordering};

use basalte_heap::{Heap, HeapMemory, MAX_PAGES};
use basalte_sys::{ACCESS_READ, ACCESS_WRITE, INIT_SELF, MAX_MAP_PAGES, memory_create, memory_map};

/// Début de la région du tas.
const BASE: u64 = 352 << 30;
/// Pages d'un tas.
const PAGES: u64 = MAX_PAGES as u64;
/// Nombre de tas : 32 Mio en tout, ce que demande le bureau de Jaspe.
const HEAPS: usize = 2;
/// Octets d'un tas.
const BYTES: u64 = PAGES * 4096;

/// Mémoire déjà projetée : rien à projeter ni à rendre page par page.
struct Mapped;

impl HeapMemory for Mapped {
    fn map_page(&mut self, _addr: u64) -> bool {
        true
    }

    fn unmap_page(&mut self, _addr: u64) {}

    fn read_link(&mut self, addr: u64) -> u64 {
        // SAFETY: `basalte-heap` ne lit un lien que dans un bloc libre
        // d'une page de sa région, aligné sur 16 octets ; toute la région
        // est projetée en lecture et écriture par `init` avant la première
        // allocation.
        unsafe { (addr as *const u64).read() }
    }

    fn write_link(&mut self, addr: u64, value: u64) {
        // SAFETY: comme `read_link` ; le bloc est libre, personne d'autre
        // ne le lit.
        unsafe { (addr as *mut u64).write(value) }
    }
}

/// Allocateur global du processus.
pub struct Allocator {
    /// Vrai une fois la région projetée ([`init`]).
    ready: AtomicBool,
    heaps: UnsafeCell<[Heap; HEAPS]>,
}

// SAFETY: le processus n'a qu'un fil et aucun gestionnaire d'interruption
// ne s'exécute dans son espace : `heaps` n'est jamais emprunté deux fois.
unsafe impl Sync for Allocator {}

impl Allocator {
    /// Tas vides, région pas encore projetée : toute allocation échoue.
    pub const fn new() -> Self {
        Self {
            ready: AtomicBool::new(false),
            heaps: UnsafeCell::new([
                Heap::new(BASE, MAX_PAGES),
                Heap::new(BASE + BYTES, MAX_PAGES),
            ]),
        }
    }

    /// Crée et projette la région. Faux si le noyau refuse (quota).
    pub fn init(&self) -> bool {
        let total = PAGES * HEAPS as u64;
        let Ok(memory) = memory_create(total) else {
            return false;
        };
        let mut done = 0;
        while done < total {
            let n = (total - done).min(MAX_MAP_PAGES);
            if memory_map(
                u64::from(INIT_SELF),
                memory,
                BASE + done * 4096,
                done,
                n,
                ACCESS_READ | ACCESS_WRITE,
            )
            .is_err()
            {
                return false;
            }
            done += n;
        }
        self.ready.store(true, Ordering::Relaxed);
        true
    }
}

// SAFETY: `basalte-heap` rend des blocs disjoints, de la taille et de
// l'alignement demandés (ou refuse), dans la région projetée ; `dealloc`
// rend le bloc au tas dont il vient.
unsafe impl GlobalAlloc for Allocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        if !self.ready.load(Ordering::Relaxed) {
            return core::ptr::null_mut();
        }
        // SAFETY: un seul fil, pas de réentrance (voir `Sync`).
        let heaps = unsafe { &mut *self.heaps.get() };
        heaps
            .iter_mut()
            .find_map(|heap| heap.allocate(&mut Mapped, layout.size(), layout.align()))
            .map_or(core::ptr::null_mut(), |addr| addr as *mut u8)
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        let addr = ptr as u64;
        let index = usize::from(addr >= BASE + BYTES);
        // SAFETY: un seul fil, pas de réentrance (voir `Sync`).
        let heaps = unsafe { &mut *self.heaps.get() };
        heaps[index].deallocate(&mut Mapped, addr, layout.size(), layout.align());
    }
}
