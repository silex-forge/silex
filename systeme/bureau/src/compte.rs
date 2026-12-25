//! Image d'essai : ce que les fenêtres de « Terminal » gardent vraiment,
//! compté par Jaspe (`Session::held`), sans rien demander à l'écran.

use alloc::format;
use alloc::vec::Vec;
use core::sync::atomic::{AtomicBool, Ordering};

use jaspe_bureau::{BureauError, Platform, Services, Setup, session_with};

use crate::say;

/// Marque d'une image d'essai, lisible dans le binaire : jamais dans l'image
/// d'une clé.
#[used]
static TEST_BUILD: [u8; 37] = *b"SILEX-TEST-BUILD: bureau essai-compte";

/// L'ordre des accents d'une cellule qui porte U+0301 à U+0308, chacun une
/// fois, à la suite à partir de l'un d'eux : le rang du premier.
fn order(marks: &str) -> Option<usize> {
    let rank = |c: char| usize::try_from(u32::from(c).checked_sub(0x301)?).ok();
    let first = marks.chars().next().and_then(rank).filter(|r| *r < 8)?;
    let whole = marks
        .chars()
        .map(rank)
        .eq((0..8).map(|at| Some((first + at) % 8)));
    whole.then_some(first)
}

/// Les ordres à partir de celui-ci marquent la première cellule d'une ligne
/// pleine (`xtask`, `STARTS`).
const STARTS: usize = 6;

/// Un compte est demandé.
static ASKED: AtomicBool = AtomicBool::new(false);

/// Demande un compte, fait à la fin de ce tour du bureau.
pub fn ask() {
    ASKED.store(true, Ordering::Relaxed);
}

/// Un compte attend-il que la boucle du bureau s'arrête ?
pub fn asked() -> bool {
    ASKED.load(Ordering::Relaxed)
}

/// [`jaspe_bureau::run_with`], dont la boucle s'arrête quand un compte est
/// demandé, le temps de le faire, puis reprend.
pub fn run_with(
    platform: &mut dyn Platform,
    setup: Setup,
    services: Services,
) -> Result<(), BureauError> {
    let mut session = session_with(setup, services)?;
    loop {
        session.run(platform)?;
        if !ASKED.swap(false, Ordering::Relaxed) {
            return Ok(());
        }
        // Une partie par suite de cellules d'un même ordre : cet ordre, ses
        // lignes pleines, ses cellules. Un début de ligne va à la cellule qui
        // le suit.
        let mut parts: Vec<(usize, usize, usize)> = Vec::new();
        let mut starts = 0usize;
        let held = session.held(&mut |marks| match order(marks) {
            Some(STARTS..) => starts = starts.saturating_add(1),
            Some(order) => {
                if parts.last().is_none_or(|part| part.0 != order) {
                    parts.push((order, 0, 0));
                }
                if let Some((_, rows, cells)) = parts.last_mut() {
                    *rows = rows.saturating_add(starts);
                    *cells = cells.saturating_add(starts).saturating_add(1);
                }
                starts = 0;
            }
            None => {}
        });
        say(format!(
            "TEST BUILD held: {} terminals, {} lines, {} cells, {} marked, {} bytes",
            held.terminals, held.lines, held.cells, held.marked, held.bytes
        )
        .as_bytes());
        for (order, rows, cells) in parts {
            say(format!("TEST BUILD part: {order} {rows} {cells}").as_bytes());
        }
    }
}
