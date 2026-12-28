//! Image d'essai seulement : la mémoire d'une fenêtre partagée est reprise sous
//! le bureau qui la peint (scénario `opale-reprise`).
//!
//! Tuer le moteur ne suffit pas à l'éprouver : le bureau s'en aperçoit presque
//! toujours avant de peindre. Ici, la mémoire du moteur est échangée contre une
//! du bureau, prêtée et reprise comme le pilote de la carte le fait
//! (`memory_derive`, `memory_revoke`), **juste avant** une écriture, jamais au
//! milieu d'une : la faute de page, le relais et le retrait sont ceux du noyau.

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

/// La mémoire prêtée au bureau par lui-même : la surface, la source, et ce qui
/// en est dérivé, seul à pouvoir se reprendre.
struct Loan {
    number: u32,
    source: u64,
    derived: u64,
}

impl Loan {
    /// Une mémoire de `bytes` octets pour la surface `number`, et la poignée à
    /// projeter. Rien ne reste d'un échec.
    fn new(number: u32, bytes: u64) -> Option<(Self, u64)> {
        let shared = Rights::READ.union(Rights::WRITE).union(Rights::MAP);
        let rights = shared.union(Rights::DUPLICATE).union(Rights::REVOKE);
        let bits = |rights: Rights| u64::from(rights.bits());
        let pages = bytes / PAGE;
        let source = memory_create(pages).ok()?;
        let Ok(derived) = memory_derive(source, 0, pages, bits(rights), 0) else {
            let _ = handle_close(source);
            return None;
        };
        let loan = Self {
            number,
            source,
            derived,
        };
        match handle_duplicate(derived, bits(shared), 0, 0) {
            Ok(lent) => Some((loan, lent)),
            Err(_) => {
                loan.close();
                None
            }
        }
    }

    /// Ferme les poignées de l'auteur ; la projection de l'étagère, si elle est
    /// encore là, garde la mémoire jusqu'à son retrait.
    fn close(self) {
        let _ = handle_close(self.derived);
        let _ = handle_close(self.source);
    }

    /// Reprend la mémoire : toutes les poignées dérivées meurent avec elle.
    fn take_back(self) -> bool {
        let taken = memory_revoke(self.derived).is_ok();
        let _ = handle_close(self.source);
        taken
    }
}

/// La dernière mémoire échangée, tant qu'aucune n'a été reprise.
pub struct Trap {
    loan: Option<Loan>,
    painted: u32,
    sprung: bool,
}

impl Trap {
    /// Rien n'est encore prêté.
    pub const fn new() -> Self {
        Self {
            loan: None,
            painted: 0,
            sprung: false,
        }
    }

    /// Une mémoire du bureau au lieu de `handle`, pour la surface `number`.
    pub fn swap(&mut self, number: u32, handle: u64, bytes: u64) -> u64 {
        if self.sprung {
            return handle;
        }
        let Some((loan, lent)) = Loan::new(number, bytes) else {
            say(b"FAILED: TEST BUILD: memory not lent");
            return handle;
        };
        if let Some(before) = self.loan.replace(loan) {
            before.close();
        }
        self.painted = 0;
        let _ = handle_close(handle);
        lent
    }

    /// Avant chaque peinture : la dernière mémoire prêtée est reprise, une fois.
    pub fn painting(&mut self, number: u32) {
        if self.loan.as_ref().is_none_or(|loan| loan.number != number) {
            return;
        }
        self.painted = self.painted.saturating_add(1);
        if self.painted <= PAINTED {
            return;
        }
        let Some(loan) = self.loan.take() else {
            return;
        };
        self.sprung = true;
        say(TEST_BUILD.get(18..).unwrap_or_default());
        say(if loan.take_back() {
            b"TEST BUILD: lent memory taken back before a painting"
        } else {
            b"FAILED: TEST BUILD: memory not taken back"
        });
    }
}
