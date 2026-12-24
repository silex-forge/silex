//! Ce que coûte au tas une configuration HTTPS selon la taille de ses
//! listes de révocation : le pic d'allocation de `trusting`, mesuré par un
//! allocateur qui compte, à confronter au tas de `reseau` (4 Mio).
#![allow(clippy::unwrap_used, clippy::print_stdout)]

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};

use silex_pki_essai::{Authority, REVOKED_SERIAL, URANDOM};
use silex_reseau::{LISTS_HEAP_PEAK, MAX_LISTS_BYTES, trusting};
use tourmaline_tls::{Crypto, revocation_heap_peak};

struct Counting;

static NOW: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);

// SAFETY: délègue à l'allocateur du système, en comptant les octets.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let now = NOW.fetch_add(layout.size(), Ordering::SeqCst) + layout.size();
        PEAK.fetch_max(now, Ordering::SeqCst);
        // SAFETY: même contrat que l'appelant.
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        NOW.fetch_sub(layout.size(), Ordering::SeqCst);
        // SAFETY: même contrat que l'appelant.
        unsafe { System.dealloc(ptr, layout) }
    }
}

#[global_allocator]
static GLOBAL: Counting = Counting;

fn now() -> Option<u64> {
    Some(1_797_638_400)
}

/// Le pic de tas de `trusting` avec une liste d'environ `size` octets, et
/// ce qu'il garde une fois la configuration faite.
fn cost(authority: &Authority, size: usize) -> (usize, usize, usize) {
    let crl = authority.revocation_list_of(&REVOKED_SERIAL, size);
    let before = NOW.load(Ordering::SeqCst);
    PEAK.store(before, Ordering::SeqCst);
    let trusted = trusting(
        &Crypto::new(&URANDOM),
        now,
        authority.root().as_ref(),
        &[&crl],
    )
    .unwrap();
    let peak = PEAK.load(Ordering::SeqCst) - before;
    let kept = NOW.load(Ordering::SeqCst) - before;
    drop(trusted);
    (crl.len(), peak, kept)
}

/// Mesure, pour la revue de sécurité et le choix de `MAX_LISTS_BYTES` ;
/// échoue si la borne coûte plus de la moitié du tas de `reseau`.
#[test]
fn the_list_bound_fits_in_half_the_heap_of_reseau() {
    let authority = Authority::new();
    for size in [16 << 10, 64 << 10, MAX_LISTS_BYTES] {
        let (len, peak, kept) = cost(&authority, size);
        println!("liste de {len} octets : pic {peak}, gardé {kept}");
    }
    let (len, peak, _) = cost(&authority, MAX_LISTS_BYTES);
    assert!(peak <= 2 << 20, "pic de {peak} octets pour la borne");
    // La règle de Tourmaline, une seule liste, et le pire cas que `reseau`
    // compare à son tas à la construction.
    assert!(
        peak <= revocation_heap_peak(1, len, len),
        "pic de {peak} octets, au-delà de la règle"
    );
    assert!(peak <= LISTS_HEAP_PEAK);
}
