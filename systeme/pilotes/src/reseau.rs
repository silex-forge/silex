//! Le réseau vu du bureau : ce que le protocole de Jaspe ne sait pas dire.
//!
//! Le protocole de Jaspe n'a qu'un mot, [`Error::Refused`], pour une
//! sécurité non prise en charge et pour un réseau retenu avec une sécurité
//! plus forte que celle qu'il montre (un jumeau ouvert d'un réseau protégé,
//! que Tourmaline refuse depuis la 0.10.0). Il ne dit pas non plus que les
//! réseaux retenus ne sont pas encore lisibles (volume fermé), ni qu'un
//! jumeau rejoint pendant ce temps a été coupé au déverrouillage. Le service
//! `reseau` le dit par un second protocole, [`State`], et [`Watch`] en tire
//! le bandeau que montre le bureau.

use alloc::rc::Rc;
use alloc::vec::Vec;
use core::cell::Cell;

use jaspe_reseau::{Error, Network, Status, Visible};

use crate::notice;

/// Étiquette de la question « où en es-tu ? » : « RE », version 1. La
/// demande est vide, la réponse un [`State`].
pub const STATE_LABEL: u32 = 0x5245_0001;

/// Ce que `reseau` dit de lui-même : ni nom de réseau, ni adresse.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct State {
    /// Les réseaux retenus ne sont pas encore connus : leur volume est
    /// fermé.
    pub unknown_yet: bool,
    /// La dernière connexion demandée a été refusée pour déclassement.
    pub downgrade: bool,
    /// La carte n'a pas confirmé la coupure d'un jumeau : plus rien ne passe
    /// par elle en attendant.
    pub uncut: bool,
    /// Jumeaux coupés, confirmé par la carte, depuis le lancement du service (borné).
    pub twins: u8,
}

const UNKNOWN_YET: u8 = 1;
const DOWNGRADE: u8 = 2;
const UNCUT: u8 = 4;

impl State {
    /// La réponse du service.
    #[must_use]
    pub const fn encode(self) -> [u8; 2] {
        let mut flags = 0;
        if self.unknown_yet {
            flags |= UNKNOWN_YET;
        }
        if self.downgrade {
            flags |= DOWNGRADE;
        }
        if self.uncut {
            flags |= UNCUT;
        }
        [flags, self.twins]
    }

    /// Lit une réponse ; `None` si elle s'écarte de la forme.
    #[must_use]
    pub fn decode(bytes: &[u8]) -> Option<Self> {
        let [flags, twins] = *bytes else { return None };
        (flags & !(UNKNOWN_YET | DOWNGRADE | UNCUT) == 0).then_some(Self {
            unknown_yet: flags & UNKNOWN_YET != 0,
            downgrade: flags & DOWNGRADE != 0,
            uncut: flags & UNCUT != 0,
            twins,
        })
    }
}

/// Ce que le bureau dit du réseau par un bandeau.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Band {
    /// La coupure d'un jumeau n'est pas confirmée par la carte.
    Uncut,
    /// Un jumeau moins protégé d'un réseau retenu a été coupé au
    /// déverrouillage.
    Twin,
    /// Un réseau retenu se montre moins protégé : refusé.
    Weaker,
    /// Les réseaux retenus ne sont pas encore connus.
    UnknownYet,
}

impl Band {
    /// Le texte du bandeau.
    #[must_use]
    pub const fn text(self) -> &'static str {
        match self {
            Self::Uncut => notice::UNCUT_NETWORK,
            Self::Twin => notice::TWIN_NETWORK,
            Self::Weaker => notice::WEAKER_NETWORK,
            Self::UnknownYet => notice::UNKNOWN_NETWORKS,
        }
    }

    /// La ligne du journal.
    #[must_use]
    pub const fn line(self) -> &'static str {
        match self {
            Self::Uncut => "network cut NOT confirmed: twin of a saved network, card kept closed",
            Self::Twin => "network cut: less protected twin of a saved network",
            Self::Weaker => "network refused: less protected than when it was saved",
            Self::UnknownYet => "saved networks not known yet, volume locked",
        }
    }
}

/// Ce que le bureau a appris du réseau et doit encore montrer.
#[derive(Debug, Default)]
pub struct Watch {
    weaker: Cell<bool>,
    twin: Cell<bool>,
    uncut: Cell<bool>,
    unknown_yet: Cell<bool>,
    /// Le panneau Réseau a été ouvert, ou une connexion demandée : avant,
    /// des réseaux pas encore connus n'intéressent personne.
    used: Cell<bool>,
    twins_seen: Cell<u8>,
}

impl Watch {
    /// Le bandeau à montrer, le plus grave d'abord.
    #[must_use]
    pub fn band(&self) -> Option<Band> {
        if self.uncut.get() {
            Some(Band::Uncut)
        } else if self.twin.get() {
            Some(Band::Twin)
        } else if self.weaker.get() {
            Some(Band::Weaker)
        } else if self.unknown_yet.get() && self.used.get() {
            Some(Band::UnknownYet)
        } else {
            None
        }
    }

    /// L'état que dit le service, relu de temps en temps.
    pub fn learn(&self, state: State) {
        self.unknown_yet.set(state.unknown_yet);
        self.uncut.set(state.uncut);
        if state.twins > self.twins_seen.get() {
            self.twin.set(true);
        }
        self.twins_seen.set(state.twins);
    }

    /// L'utilisateur a fait une autre demande : ce qui a été dit est lu.
    pub fn told(&self) {
        self.weaker.set(false);
        self.twin.set(false);
    }
}

/// Un réseau, dont chaque demande tient [`Watch`] à jour. `state` rend
/// l'état du service, demandé seulement après un refus.
pub struct Downgrades<N, F> {
    network: N,
    state: F,
    watch: Rc<Watch>,
}

impl<N, F> core::fmt::Debug for Downgrades<N, F> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("Downgrades").finish_non_exhaustive()
    }
}

impl<N: Network, F: FnMut() -> Option<State>> Downgrades<N, F> {
    /// `network`, vu par `watch`.
    pub const fn new(network: N, state: F, watch: Rc<Watch>) -> Self {
        Self {
            network,
            state,
            watch,
        }
    }
}

impl<N: Network, F: FnMut() -> Option<State>> Network for Downgrades<N, F> {
    fn status(&mut self) -> Result<Status, Error> {
        self.network.status()
    }

    fn networks(&mut self, out: &mut Vec<Visible>) -> Result<(), Error> {
        self.watch.used.set(true);
        self.network.networks(out)
    }

    fn scan(&mut self) -> Result<(), Error> {
        self.network.scan()
    }

    fn connect(&mut self, ssid: &str) -> Result<(), Error> {
        self.watch.told();
        self.watch.used.set(true);
        let outcome = self.network.connect(ssid);
        if outcome == Err(Error::Refused) {
            let weaker = (self.state)().is_some_and(|state| state.downgrade);
            self.watch.weaker.set(weaker);
        }
        outcome
    }

    fn passphrase(&mut self, ssid: &str, secret: &[u8], remember: bool) -> Result<(), Error> {
        self.network.passphrase(ssid, secret, remember)
    }

    fn disconnect(&mut self) -> Result<(), Error> {
        self.network.disconnect()
    }

    fn forget(&mut self, ssid: &str) -> Result<(), Error> {
        let outcome = self.network.forget(ssid);
        if outcome.is_ok() {
            self.watch.told();
        }
        outcome
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Un service qui refuse toute connexion.
    struct Refusing;

    impl Network for Refusing {
        fn status(&mut self) -> Result<Status, Error> {
            Err(Error::Unavailable)
        }
        fn networks(&mut self, _: &mut Vec<Visible>) -> Result<(), Error> {
            Ok(())
        }
        fn scan(&mut self) -> Result<(), Error> {
            Ok(())
        }
        fn connect(&mut self, _: &str) -> Result<(), Error> {
            Err(Error::Refused)
        }
        fn passphrase(&mut self, _: &str, _: &[u8], _: bool) -> Result<(), Error> {
            Ok(())
        }
        fn disconnect(&mut self) -> Result<(), Error> {
            Ok(())
        }
        fn forget(&mut self, _: &str) -> Result<(), Error> {
            Ok(())
        }
    }

    #[test]
    fn a_state_round_trips_and_a_foreign_answer_is_refused() {
        for flags in 0..8 {
            let state = State {
                unknown_yet: flags & 1 != 0,
                downgrade: flags & 2 != 0,
                uncut: flags & 4 != 0,
                twins: 7,
            };
            assert_eq!(State::decode(&state.encode()), Some(state));
        }
        for foreign in [&[][..], &[0], &[8, 0], &[0, 0, 0]] {
            assert_eq!(State::decode(foreign), None, "{foreign:?}");
        }
    }

    /// Le service seul sait pourquoi il refuse ; muet, ou pour une autre
    /// raison, la phrase de Jaspe suffit.
    #[test]
    fn a_refusal_is_a_downgrade_only_when_the_service_says_so() {
        for (state, expected) in [
            (None, None),
            (Some(false), None),
            (Some(true), Some(Band::Weaker)),
        ] {
            let watch = Rc::new(Watch::default());
            let said = state.map(|downgrade| State {
                downgrade,
                ..State::default()
            });
            let mut net = Downgrades::new(Refusing, || said, Rc::clone(&watch));
            assert_eq!(net.connect("Maison"), Err(Error::Refused));
            assert_eq!(watch.band(), expected);
            net.forget("Maison").unwrap();
            assert_eq!(watch.band(), None);
        }
    }

    /// Réseaux pas encore connus : dit dès que le panneau sert, jusqu'à ce
    /// qu'ils le soient. Un jumeau coupé : dit une fois, avant tout, jusqu'à
    /// la demande suivante, même si le service redémarre entre-temps.
    #[test]
    fn unknown_networks_and_cut_twins_are_told() {
        let watch = Rc::new(Watch::default());
        let locked = State {
            unknown_yet: true,
            ..State::default()
        };
        watch.learn(locked);
        assert_eq!(watch.band(), None, "personne n'a ouvert le panneau");
        let mut net = Downgrades::new(Refusing, || Some(locked), Rc::clone(&watch));
        net.networks(&mut Vec::new()).unwrap();
        assert_eq!(watch.band(), Some(Band::UnknownYet));
        // Pas confirmée, la coupure n'est pas annoncée, et une autre demande
        // ne fait pas taire le doute.
        watch.learn(State {
            uncut: true,
            ..State::default()
        });
        watch.told();
        assert_eq!(watch.band(), Some(Band::Uncut));
        let cut = State {
            twins: 1,
            ..State::default()
        };
        watch.learn(cut);
        assert_eq!(watch.band(), Some(Band::Twin));
        watch.told();
        watch.learn(cut);
        assert_eq!(watch.band(), None, "déjà dit");
        watch.learn(State::default());
        assert_eq!(watch.band(), None);
        watch.learn(cut);
        assert_eq!(watch.band(), Some(Band::Twin), "service relancé");
    }
}
