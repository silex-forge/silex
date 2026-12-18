//! L'arrêt de la machine, par le service `arret` : le bureau le lui
//! demande, `arret` fait d'abord éteindre la carte Wi-Fi (DMA arrêté, MAC
//! éteinte, `OP_POWER_DOWN` du protocole des trames de Quartz), puis éteint
//! la machine par la capacité `power`, qu'il est seul à tenir.
//!
//! Le bureau a déjà ses huit capacités, le plus que le manifeste en donne ;
//! `arret` tient à sa place l'arrêt et le droit d'appeler le pilote Wi-Fi.
//!
//! | Demande | Mots | Réponse |
//! |---|---|---|
//! | éteindre | [`OP_POWER_OFF`], 0, 0, 0 | aucune si la machine s'éteint ; sinon le code d'erreur de Basalte, 0, 0, 0 |

use quartz_wire::Words;
use quartz_wire::frames::{STATUS_DEVICE, STATUS_OK};

/// Étiquette des messages du service `arret`.
pub const LABEL: u32 = 0x5341_0001;
/// Demande : éteindre la machine.
pub const OP_POWER_OFF: u64 = 1;

/// Les mots de la demande d'arrêt.
#[must_use]
pub const fn request() -> Words {
    [OP_POWER_OFF, 0, 0, 0]
}

/// La demande est-elle celle du protocole : bonne étiquette, mots exacts,
/// ni octets ni poignées ?
#[must_use]
pub fn accepts(label: u32, words: Words, bytes: u16, handles: u8) -> bool {
    label == LABEL && words == request() && bytes == 0 && handles == 0
}

/// Ce que le pilote Wi-Fi a répondu à `OP_POWER_DOWN`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WifiOff {
    /// Carte éteinte.
    SwitchedOff,
    /// Pas de carte servie (aucune trouvée, ou déjà éteinte).
    NoCard,
    /// Le pilote ne répond plus.
    DriverGone,
}

impl WifiOff {
    /// Lit la réponse du pilote ; `None` : l'appel a échoué.
    #[must_use]
    pub fn from_reply(reply: Option<Words>) -> Self {
        match reply {
            Some([STATUS_OK, ..]) => Self::SwitchedOff,
            Some([STATUS_DEVICE, ..]) => Self::NoCard,
            Some(_) | None => Self::DriverGone,
        }
    }

    /// La ligne du journal.
    #[must_use]
    pub const fn line(self) -> &'static [u8] {
        match self {
            Self::SwitchedOff => b"wifi card switched off",
            Self::NoCard => b"no wifi card to switch off",
            Self::DriverGone => b"wifi driver gone, card left as it is",
        }
    }
}

/// Ce que le service `arret` commande : le pilote Wi-Fi, puis la machine.
pub trait Machine {
    /// Demande au pilote Wi-Fi d'éteindre la carte ; sa réponse, `None` si
    /// l'appel a échoué.
    fn wifi_power_down(&mut self) -> Option<Words>;
    /// Éteint la machine ; ne revient qu'en cas de refus, avec le code
    /// d'erreur de Basalte.
    fn power_off(&mut self) -> u64;
}

/// Sert une demande : carte Wi-Fi éteinte d'abord, dite au journal, puis
/// la machine. Rend la réponse au bureau, s'il y en a une : le refus.
pub fn serve<M: Machine>(machine: &mut M, say: &mut dyn FnMut(&[u8])) -> Words {
    say(WifiOff::from_reply(machine.wifi_power_down()).line());
    [machine.power_off(), 0, 0, 0]
}

#[cfg(test)]
mod tests {
    extern crate std;

    use super::*;
    use std::vec::Vec;

    /// Une machine simulée, qui note l'ordre des appels.
    struct Rig {
        wifi: Option<Words>,
        refusal: u64,
        calls: Vec<&'static str>,
    }

    impl Machine for Rig {
        fn wifi_power_down(&mut self) -> Option<Words> {
            self.calls.push("wifi");
            self.wifi
        }

        fn power_off(&mut self) -> u64 {
            self.calls.push("power");
            self.refusal
        }
    }

    fn served(wifi: Option<Words>, refusal: u64) -> (Words, Vec<&'static str>, Vec<Vec<u8>>) {
        let mut rig = Rig {
            wifi,
            refusal,
            calls: Vec::new(),
        };
        let mut lines = Vec::new();
        let reply = serve(&mut rig, &mut |line: &[u8]| lines.push(line.to_vec()));
        (reply, rig.calls, lines)
    }

    #[test]
    fn the_wifi_card_is_switched_off_before_the_machine() {
        let (_, calls, lines) = served(Some([STATUS_OK, 0, 0, 0]), 0);
        assert_eq!(calls, ["wifi", "power"]);
        assert_eq!(lines, [b"wifi card switched off".to_vec()]);
    }

    #[test]
    fn without_a_card_or_a_driver_the_machine_still_stops() {
        let (_, calls, lines) = served(Some([STATUS_DEVICE, 0, 0, 0]), 0);
        assert_eq!(calls, ["wifi", "power"]);
        assert_eq!(lines, [b"no wifi card to switch off".to_vec()]);
        let (_, calls, lines) = served(None, 0);
        assert_eq!(calls, ["wifi", "power"]);
        assert_eq!(lines, [b"wifi driver gone, card left as it is".to_vec()]);
        assert_eq!(
            WifiOff::from_reply(Some([99, 0, 0, 0])),
            WifiOff::DriverGone
        );
    }

    #[test]
    fn a_refused_power_off_goes_back_to_the_desktop_with_its_code() {
        let (reply, _, _) = served(Some([STATUS_OK, 0, 0, 0]), 9);
        assert_eq!(reply, [9, 0, 0, 0]);
    }

    #[test]
    fn only_the_exact_request_is_accepted() {
        assert!(accepts(LABEL, request(), 0, 0));
        assert!(!accepts(LABEL + 1, request(), 0, 0));
        assert!(!accepts(LABEL, [OP_POWER_OFF, 1, 0, 0], 0, 0));
        assert!(!accepts(LABEL, [2, 0, 0, 0], 0, 0));
        assert!(!accepts(LABEL, request(), 1, 0));
        assert!(!accepts(LABEL, request(), 0, 1));
    }
}
