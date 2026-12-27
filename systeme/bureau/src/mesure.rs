//! Image d'essai : l'instant de chaque entrée reçue et de chaque image
//! présentée, relevé par le banc d'essai avec la touche F9 (scénarios
//! `fluidite*`).

use core::cell::RefCell;

use basalte_sys::clock_now;
use jaspe_bureau::Files;
use jaspe_desktop::DeviceEvent;
use silex_pilotes::fluidite::{Ended, Input, Round};

use crate::{say, say_parts};

/// Marque d'une image d'essai : jamais dans l'image d'une clé.
#[used]
static TEST_BUILD: [u8; 39] = *b"SILEX-TEST-BUILD: bureau essai-fluidite";

/// Usage HID de F9.
const REPORT: u8 = 0x42;
/// Usages HID des modificateurs.
const MODIFIERS: core::ops::RangeInclusive<u8> = 0xE0..=0xE7;
/// Une présentation qui dure plus est dite aussitôt, avec sa durée.
const SLOW_NS: u64 = 100_000_000;
/// De même pour un appel au moteur ou à son gardien.
const SLOW_CALL_NS: u64 = 20_000_000;
/// Fichiers posés à la racine, de quoi faire défiler l'explorateur.
const FILES: u32 = 300;

struct State {
    round: Round,
    rank: u32,
}

struct Single(RefCell<Option<State>>);

// SAFETY: seul le fil de la boucle du bureau appelle ce module (entrées,
// présentations, appels au moteur) ; celui des clés n'en touche rien.
unsafe impl Sync for Single {}

static STATE: Single = Single(RefCell::new(None));

fn with(act: impl FnOnce(&mut State)) {
    if let Ok(mut state) = STATE.0.try_borrow_mut() {
        act(state.get_or_insert_with(|| State {
            round: Round::new(),
            rank: 0,
        }));
    }
}

/// L'heure (ns).
pub fn now() -> u64 {
    clock_now(0).unwrap_or(0)
}

/// Note l'entrée `event` ; `false` : F9, que le bureau ne doit pas voir.
pub fn seen(event: &DeviceEvent) -> bool {
    let input = match *event {
        DeviceEvent::Key {
            usage: REPORT,
            pressed,
        } => {
            if pressed {
                report();
            }
            return false;
        }
        DeviceEvent::Key { usage, pressed } if pressed || MODIFIERS.contains(&usage) => Input::Act,
        DeviceEvent::Button { .. } => Input::Act,
        DeviceEvent::Motion { .. } | DeviceEvent::Position { .. } => Input::Move,
        DeviceEvent::Wheel { .. } => Input::Notch,
        _ => return true,
    };
    let at = now();
    with(|state| state.round.received(input, at));
    true
}

/// Une présentation commencée à `start` vient de finir ; `card` : la carte a
/// dessiné l'image.
pub fn presented(start: u64, card: bool) {
    let end = now();
    with(|state| state.round.presented(start, end, card));
    let spent = end.saturating_sub(start);
    if spent >= SLOW_NS {
        let by = if card { "card" } else { "processor" };
        say(alloc::format!(
            "TEST BUILD slow present: {by} image, {} ms",
            spent / 1_000_000
        )
        .as_bytes());
    }
}

/// Un appel à `whom` (« engine », « keeper ») parti à `start`, de premier mot
/// `word`, vient de rendre la main.
pub fn called(start: u64, whom: &str, word: u64, ended: Ended) {
    let spent = now().saturating_sub(start);
    with(|state| state.round.called(spent, ended));
    if spent >= SLOW_CALL_NS {
        say(alloc::format!(
            "TEST BUILD slow call: {whom} {word}, {ended:?} after {} ms, from {} ms",
            spent / 1_000_000,
            start / 1_000_000
        )
        .as_bytes());
    }
}

/// Le tour du bureau est fini.
pub fn turned() {
    with(|state| state.round.turned());
}

fn report() {
    with(|state| {
        for line in state.round.report(state.rank) {
            say_parts(&[b"TEST BUILD ", line.as_bytes()]);
        }
        state.rank = state.rank.saturating_add(1);
    });
}

/// Pose les fichiers de la longue liste.
pub fn fill(files: &mut impl Files) {
    say_parts(&[b"TEST BUILD: ", TEST_BUILD.get(18..).unwrap_or_default()]);
    let made = (0..FILES)
        .take_while(|n| files.create_file(&alloc::format!("mesure-{n:03}")).is_ok())
        .count();
    say(alloc::format!("TEST BUILD {made} files listed").as_bytes());
}
