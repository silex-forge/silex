//! Ce que coûte au tas une configuration HTTPS selon la taille de ses
//! listes de révocation : le pic d'allocation de `trusting`, mesuré par un
//! allocateur qui compte, à confronter au tas de `reseau` (4 Mio).
#![allow(clippy::unwrap_used, clippy::print_stdout)]

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};

use silex_pki_essai::{Authority, REVOKED_SERIAL, URANDOM};
use silex_reseau::{MAX_LISTS_BYTES, trusting};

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
    let trusted = trusting(&URANDOM, now, authority.root().as_ref(), &[&crl]).unwrap();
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
    // La règle de Tourmaline 0.9.1 : 6 fois le total plus 7 fois la plus
    // grande liste ; une seule liste ici, 13 fois sa taille.
    assert!(
        peak <= 13 * len,
        "pic de {peak} octets, au-delà de la règle"
    );
}

/// Ceci fixe l'arithmétique, rien de plus : les facteurs (6 et 7) et la
/// pointe de session (21 Kio) sont recopiés de Tourmaline 0.9.1, qui ne les
/// expose pas en constantes (demande écrite au journal), et le tas (4 Mio)
/// de `service.rs`. La preuve est l'assertion mesurée `peak <= 13 * len`
/// de l'essai précédent.
///
/// La borne de `reseau` tenue par la règle de Tourmaline 0.9.1, au pire
/// (13 fois 128 Kio en une liste), plus la pointe d'une session TLS
/// (21 Kio, mesurée par Tourmaline) : dans la moitié du tas de `reseau`
/// (4 Mio), l'autre moitié pour la pile réseau et le reste du service. Avec
/// 256 Kio, la règle donne 3,3 Mio : `reseau` est mort sous QEMU.
#[test]
fn the_bound_keeps_the_rule_of_tourmaline_within_half_the_heap() {
    const SESSION_PEAK: usize = 21 * 1024;
    const HEAP: usize = 4 << 20;
    let worst = 6 * MAX_LISTS_BYTES + 7 * MAX_LISTS_BYTES + SESSION_PEAK;
    assert!(worst <= HEAP / 2, "{worst}");
}
