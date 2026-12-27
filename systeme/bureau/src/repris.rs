//! Image d'essai seulement : la mémoire d'une fenêtre partagée est reprise sous
//! le bureau qui la peint (scénario `opale-reprise`).
//!
//! Tuer le moteur ne suffit pas à l'éprouver : le bureau s'en aperçoit presque
//! toujours avant de peindre. Ici, la mémoire du moteur est échangée contre une
//! du bureau, prêtée et reprise comme le pilote de la carte le fait
//! (`memory_derive`, `memory_revoke`), juste avant une peinture : la faute de
//! page, le relais et le retrait sont ceux du noyau.

use basalte_sys::{
    Rights, handle_close, handle_duplicate, memory_create, memory_derive, memory_revoke,
};

use crate::say;

/// Marque d'une image d'essai : jamais dans l'image d'une clé.
#[used]
static TEST_BUILD: [u8; 37] = *b"SILEX-TEST-BUILD: bureau essai-repris";

/// Peintures laissées à la mémoire avant de la reprendre.
const PAINTED: u32 = 20;
const PAGE: u64 = 4096;

/// La mémoire échangée, tant qu'aucune n'a été reprise.
pub struct Trap {
    held: Option<(u32, u64)>,
    painted: u32,
    sprung: bool,
}

impl Trap {
    /// Rien n'est encore prêté.
    pub const fn new() -> Self {
        Self {
            held: None,
            painted: 0,
            sprung: false,
        }
    }

    /// Une mémoire du bureau au lieu de `handle`, pour la surface `number`.
    pub fn swap(&mut self, number: u32, handle: u64, bytes: u64) -> u64 {
        if self.sprung {
            return handle;
        }
        let shared = Rights::READ.union(Rights::WRITE).union(Rights::MAP);
        let rights = shared.union(Rights::DUPLICATE).union(Rights::REVOKE);
        let bits = |rights: Rights| u64::from(rights.bits());
        let pages = bytes / PAGE;
        let Ok(memory) = memory_create(pages) else {
            say(b"FAILED: TEST BUILD: no memory to lend");
            return handle;
        };
        let derived = memory_derive(memory, 0, pages, bits(rights), 0);
        let lent = derived.and_then(|derived| {
            self.held = Some((number, derived));
            self.painted = 0;
            handle_duplicate(derived, bits(shared), 0, 0)
        });
        let Ok(lent) = lent else {
            say(b"FAILED: TEST BUILD: memory not lent");
            return handle;
        };
        let _ = handle_close(handle);
        lent
    }

    /// Avant chaque peinture : la dernière mémoire prêtée est reprise, une fois.
    pub fn painting(&mut self, number: u32) {
        let Some((held, derived)) = self.held else {
            return;
        };
        if held != number {
            return;
        }
        self.painted = self.painted.saturating_add(1);
        if self.painted > PAINTED {
            (self.held, self.sprung) = (None, true);
            say(TEST_BUILD.get(18..).unwrap_or_default());
            say(if memory_revoke(derived).is_ok() {
                b"TEST BUILD: lent memory taken back under a painting"
            } else {
                b"FAILED: TEST BUILD: memory not taken back"
            });
        }
    }
}
