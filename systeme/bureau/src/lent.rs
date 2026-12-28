//! Image d'essai seulement : le premier remplissage du moteur s'arrête un
//! moment, une tranche de Réglages copiée (scénario `opale-ferme-4k`).
//!
//! Cette copie dure un dixième de seconde, moins que la touche qui ferme la
//! fenêtre n'en met à agir : sans cette pause, rien ne garantit qu'elle tombe
//! dedans. Vu de Jaspe, c'est un moteur qui tarde à prendre la tranche suivante.

use basalte_sys::clock_now;
use jaspe_gpu::engine::{OP_SURFACE, OP_UPDATE, OP_WIPE};
use silex_pilotes::rendu::Words;

use crate::{NS_PER_MS, say};

/// Marque d'une image d'essai : jamais dans l'image d'une clé.
#[used]
static TEST_BUILD: [u8; 35] = *b"SILEX-TEST-BUILD: bureau essai-lent";

/// Surfaces du premier remplissage, de la plus basse à la plus haute : le fond,
/// « À propos », Réglages.
const SETTINGS: u32 = 3;
/// La pause : bien plus que la touche, moins que les deux secondes que Jaspe
/// accorde à une demande.
const PAUSE_NS: u64 = 1_500 * NS_PER_MS;

/// Où en est ce remplissage.
pub struct Pause {
    surfaces: u32,
    /// La dernière surface, puis la première tranche de Réglages, telles que
    /// demandées : redemandées, elles ne comptent pas deux fois.
    surface: u64,
    slice: Option<u64>,
    /// La fin de la pause (ns).
    until: Option<u64>,
    /// La copie retenue a été abandonnée pendant la pause.
    dropped: bool,
}

impl Pause {
    /// Rien n'est encore demandé.
    pub const fn new() -> Self {
        Self {
            surfaces: 0,
            surface: 0,
            slice: None,
            until: None,
            dropped: false,
        }
    }

    /// La demande `words` est-elle à retenir ?
    ///
    /// Un oubli demandé avant la fin de la pause est dit : la copie n'a pas pu
    /// expirer, Jaspe lui accordant plus que la pause. C'est la fermeture.
    pub fn holds(&mut self, words: &Words) -> bool {
        if words[0] == OP_WIPE
            && !self.dropped
            && let Some(until) = self.until
            && clock_now(0).unwrap_or(u64::MAX) < until
        {
            self.dropped = true;
            say(b"TEST BUILD: held filling dropped before its end");
        }
        if words[0] == OP_SURFACE && words[1] != self.surface {
            self.surface = words[1];
            self.surfaces = self.surfaces.saturating_add(1);
        }
        if words[0] != OP_UPDATE || self.surfaces != SETTINGS {
            return false;
        }
        if *self.slice.get_or_insert(words[2]) == words[2] {
            return false;
        }
        let now = clock_now(0).unwrap_or(u64::MAX);
        let until = *self.until.get_or_insert_with(|| {
            say(TEST_BUILD.get(18..).unwrap_or_default());
            say(b"TEST BUILD: Settings half confided, filling held");
            now.saturating_add(PAUSE_NS)
        });
        now < until
    }
}
