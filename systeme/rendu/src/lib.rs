//! `rendud` sans le noyau : la garde du moteur de rendu par carte graphique.
//!
//! `init` relance un service, il ne le tue pas à la demande. Or un moteur qui
//! n'a pas prouvé avoir oublié ce que le bureau lui a confié doit mourir :
//! c'est sa mort qui lui retire toute mémoire. Il lui faut donc un parent, et
//! ce parent ne fait que cela : il ne voit ni pixel, ni scène, ni phrase, et
//! ne parle jamais au moteur.
//!
//! Un moteur à la fois. Le suivant est un processus neuf, avec un point
//! d'appel neuf, et n'est lancé qu'une fois l'ancien mort **et démonté** ;
//! au plus [`LAUNCHES`] en [`WINDOW_MS`].
#![no_std]
#![forbid(unsafe_code)]

use silex_pilotes::rendu::{
    ASK_CARD, ASK_END, ASK_ENGINE, CARD_NO, CARD_UNKNOWN, CARD_YES, END_DEAD, END_DYING,
    ENGINE_LATER, ENGINE_NEVER, ENGINE_READY, REFUSED, Words, ended_bit,
};

/// Moteurs lancés en [`WINDOW_MS`], au plus : la règle `5/30s` d'`init`.
pub const LAUNCHES: usize = 5;
pub const WINDOW_MS: u64 = 30_000;
/// Entre deux essais : la carte qui n'a pas répondu, le moteur qui n'est pas
/// mort.
pub const RETRY_MS: u64 = 50;
/// La carte est cherchée aussi longtemps, au plus ; ensuite il n'y en a pas.
pub const CARD_WAIT_MS: u64 = 30_000;

/// Un moteur lancé.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Engine {
    pub process: u64,
    /// Son point d'appel, sans droit de recevoir : il meurt avec lui.
    pub endpoint: u64,
}

/// Ce que le noyau fait pour `rendud`.
pub trait Kernel {
    /// L'heure (ms).
    fn now(&self) -> u64;
    /// La carte sait-elle dessiner ? `None` : elle ne le dit pas encore.
    fn card(&mut self) -> Option<bool>;
    /// Lance un moteur neuf ; `None` : le noyau a refusé, rien ne reste.
    fn launch(&mut self) -> Option<Engine>;
    /// Il est mort et tout ce qu'il tenait est rendu ; n'attend rien.
    fn gone(&mut self, process: u64) -> bool;
    /// Le tue, puis attend un court instant sa mort ; vrai s'il est mort et
    /// démonté.
    fn kill(&mut self, process: u64) -> bool;
    /// Un double de ce point d'appel, à donner.
    fn double(&mut self, endpoint: u64) -> Option<u64>;
    /// Lève `bits` sur la notification `note`.
    fn notify(&mut self, note: u64, bits: u64);
    /// Ferme une poignée.
    fn close(&mut self, handle: u64);
}

/// Le moteur en cours.
#[derive(Debug)]
struct Kept {
    engine: Engine,
    generation: u64,
    /// La notification du bureau, à prévenir de sa mort.
    note: Option<u64>,
    /// Sa mort est demandée.
    ending: bool,
}

/// Le gardien.
#[derive(Debug)]
pub struct Keeper {
    card: Option<bool>,
    /// Fin de la recherche de la carte (ms).
    until: u64,
    kept: Option<Kept>,
    generation: u64,
    /// L'heure des derniers lancements (ms).
    launches: [Option<u64>; LAUNCHES],
}

impl Keeper {
    /// Le gardien d'une machine qui démarre à `now` (ms) ; sans moteur dans
    /// l'image (`engine` faux), la carte n'est pas cherchée.
    #[must_use]
    pub const fn new(now: u64, engine: bool) -> Self {
        Self {
            card: if engine { None } else { Some(false) },
            until: now.saturating_add(CARD_WAIT_MS),
            kept: None,
            generation: 0,
            launches: [None; LAUNCHES],
        }
    }

    /// Répond à la demande `words`, `note` jointe ; la poignée rendue est à
    /// donner avec la réponse.
    pub fn serve(
        &mut self,
        kernel: &mut impl Kernel,
        words: Words,
        note: Option<u64>,
    ) -> (Words, Option<u64>) {
        self.tick(kernel);
        let answer = |status, detail| [status, detail, 0, 0];
        match (words, note) {
            ([ASK_CARD, 0, 0, 0], None) => {
                let status = match self.card {
                    None => CARD_UNKNOWN,
                    Some(true) => CARD_YES,
                    Some(false) => CARD_NO,
                };
                (answer(status, 0), None)
            }
            ([ASK_ENGINE, 0, 0, 0], Some(note)) => {
                let (status, detail, handle) = self.engine(kernel, note);
                (answer(status, detail), handle)
            }
            ([ASK_END, 0, 0, 0], None) => {
                let dead = self.end(kernel);
                (answer(if dead { END_DEAD } else { END_DYING }, 0), None)
            }
            (_, note) => {
                if let Some(note) = note {
                    kernel.close(note);
                }
                (answer(REFUSED, 0), None)
            }
        }
    }

    fn engine(&mut self, kernel: &mut impl Kernel, note: u64) -> (u64, u64, Option<u64>) {
        if self.card != Some(true) {
            kernel.close(note);
            let status = if self.card.is_none() {
                ENGINE_LATER
            } else {
                ENGINE_NEVER
            };
            return (status, 0, None);
        }
        // Celui d'avant n'a pas fini de mourir : jamais deux.
        if self.kept.as_ref().is_some_and(|kept| kept.ending) {
            kernel.close(note);
            return (ENGINE_LATER, 0, None);
        }
        if self.kept.is_none() && !self.launch(kernel) {
            kernel.close(note);
            return (ENGINE_NEVER, 0, None);
        }
        let Some(kept) = self.kept.as_mut() else {
            kernel.close(note);
            return (ENGINE_NEVER, 0, None);
        };
        if let Some(old) = kept.note.replace(note) {
            kernel.close(old);
        }
        match kernel.double(kept.engine.endpoint) {
            Some(handle) => (ENGINE_READY, kept.generation, Some(handle)),
            None => (ENGINE_LATER, 0, None),
        }
    }

    /// Lance un moteur, si la règle le permet encore.
    fn launch(&mut self, kernel: &mut impl Kernel) -> bool {
        let now = kernel.now();
        // Le plus ancien des lancements gardés, ou une place libre.
        let Some(slot) = self
            .launches
            .iter_mut()
            .min_by_key(|at| at.map_or(0, |at| at.saturating_add(1)))
        else {
            return false;
        };
        if slot.is_some_and(|at| now.saturating_sub(at) < WINDOW_MS) {
            return false;
        }
        *slot = Some(now);
        let Some(engine) = kernel.launch() else {
            return false;
        };
        self.generation = self.generation.wrapping_add(1);
        self.kept = Some(Kept {
            engine,
            generation: self.generation,
            note: None,
            ending: false,
        });
        true
    }

    /// Tue le moteur, s'il y en a un ; vrai une fois mort et démonté.
    pub fn end(&mut self, kernel: &mut impl Kernel) -> bool {
        let Some(kept) = self.kept.as_mut() else {
            return true;
        };
        kept.ending = true;
        if !kernel.kill(kept.engine.process) {
            return false;
        }
        self.buried(kernel);
        true
    }

    /// Le moteur est mort et démonté : ses poignées sont fermées, le bureau
    /// est prévenu.
    fn buried(&mut self, kernel: &mut impl Kernel) {
        if let Some(kept) = self.kept.take() {
            kernel.close(kept.engine.process);
            kernel.close(kept.engine.endpoint);
            if let Some(note) = kept.note {
                kernel.notify(note, ended_bit(kept.generation));
                kernel.close(note);
            }
        }
    }

    /// À chaque réveil : la carte est cherchée, une mort est constatée ou
    /// redemandée.
    pub fn tick(&mut self, kernel: &mut impl Kernel) {
        if self.card.is_none() {
            self.card = kernel
                .card()
                .or_else(|| (kernel.now() >= self.until).then_some(false));
        }
        let Some(kept) = &self.kept else {
            return;
        };
        let process = kept.engine.process;
        if kernel.gone(process) || (kept.ending && kernel.kill(process)) {
            self.buried(kernel);
        }
    }

    /// Quand se réveiller sans être appelé (ms) ; `None` : jamais.
    #[must_use]
    pub fn deadline(&self, now: u64) -> Option<u64> {
        let waiting = self.card.is_none() || self.kept.as_ref().is_some_and(|kept| kept.ending);
        waiting.then(|| now.saturating_add(RETRY_MS))
    }
}
