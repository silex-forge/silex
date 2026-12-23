//! L'arrêt de la machine, par le service `arret` : le bureau le lui
//! demande, `arret` fait d'abord éteindre la carte Wi-Fi (DMA arrêté, MAC
//! éteinte, `OP_POWER_DOWN` du protocole des trames de Quartz), puis éteint
//! la machine par la capacité `power`, qu'il est seul à tenir.
//!
//! Le bureau ne tient ni l'arrêt ni le droit d'appeler le pilote Wi-Fi :
//! seul `arret` les tient, et ne sert qu'à cela.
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

/// Ce qu'`arret` attend le pilote Wi-Fi, au plus (ns) : un pilote bloqué
/// (matériel qui ne répond plus) n'empêche pas l'arrêt.
pub const WIFI_DEADLINE_NS: u64 = 2_000_000_000;
/// Ce que le bureau attend `arret`, au plus (ns) : l'attente du pilote
/// Wi-Fi, puis l'arrêt ; `arret` ne répond que si la machine ne s'éteint
/// pas.
pub const DESKTOP_DEADLINE_NS: u64 = 5_000_000_000;
// Le bureau attend plus longtemps qu'`arret` n'attend le pilote, avec une
// seconde de marge : vérifié à la compilation.
const _: () = assert!(DESKTOP_DEADLINE_NS > WIFI_DEADLINE_NS + 1_000_000_000);

/// Un appel au pilote Wi-Fi resté sans réponse.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unanswered {
    /// Pas de réponse à l'échéance ([`WIFI_DEADLINE_NS`]).
    Late,
    /// L'appel a échoué (pilote mort, poignée refusée).
    Gone,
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
    /// Le pilote n'a pas répondu à l'échéance.
    Late,
}

impl WifiOff {
    /// Lit la réponse du pilote.
    #[must_use]
    pub fn from_reply(reply: Result<Words, Unanswered>) -> Self {
        match reply {
            Ok([STATUS_OK, ..]) => Self::SwitchedOff,
            Ok([STATUS_DEVICE, ..]) => Self::NoCard,
            Err(Unanswered::Late) => Self::Late,
            Ok(_) | Err(Unanswered::Gone) => Self::DriverGone,
        }
    }

    /// La ligne du journal.
    #[must_use]
    pub const fn line(self) -> &'static [u8] {
        match self {
            Self::SwitchedOff => b"wifi card switched off",
            Self::NoCard => b"no wifi card to switch off",
            Self::DriverGone => b"wifi driver gone, card left as it is",
            Self::Late => b"wifi driver did not answer within 2 s, card left as it is",
        }
    }
}

/// Ce que le service `arret` commande : le pilote Wi-Fi, puis la machine.
pub trait Machine {
    /// Demande au pilote Wi-Fi d'éteindre la carte ; sa réponse, ou
    /// pourquoi il n'y en a pas, [`WIFI_DEADLINE_NS`] au plus.
    fn wifi_power_down(&mut self) -> Result<Words, Unanswered>;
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
        wifi: Result<Words, Unanswered>,
        refusal: u64,
        calls: Vec<&'static str>,
    }

    impl Machine for Rig {
        fn wifi_power_down(&mut self) -> Result<Words, Unanswered> {
            self.calls.push("wifi");
            self.wifi
        }

        fn power_off(&mut self) -> u64 {
            self.calls.push("power");
            self.refusal
        }
    }

    fn served(
        wifi: Result<Words, Unanswered>,
        refusal: u64,
    ) -> (Words, Vec<&'static str>, Vec<Vec<u8>>) {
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
        let (_, calls, lines) = served(Ok([STATUS_OK, 0, 0, 0]), 0);
        assert_eq!(calls, ["wifi", "power"]);
        assert_eq!(lines, [b"wifi card switched off".to_vec()]);
    }

    #[test]
    fn without_a_card_or_a_driver_the_machine_still_stops() {
        let (_, calls, lines) = served(Ok([STATUS_DEVICE, 0, 0, 0]), 0);
        assert_eq!(calls, ["wifi", "power"]);
        assert_eq!(lines, [b"no wifi card to switch off".to_vec()]);
        let (_, calls, lines) = served(Err(Unanswered::Gone), 0);
        assert_eq!(calls, ["wifi", "power"]);
        assert_eq!(lines, [b"wifi driver gone, card left as it is".to_vec()]);
        assert_eq!(WifiOff::from_reply(Ok([99, 0, 0, 0])), WifiOff::DriverGone);
    }

    /// Un pilote Wi-Fi bloqué n'empêche plus l'arrêt (L2, Basalte 0.30.0,
    /// `call_until`) : passé l'échéance, la carte est laissée telle quelle,
    /// dit autrement que d'un pilote mort, et la machine s'éteint.
    #[test]
    fn a_wifi_driver_that_does_not_answer_in_time_does_not_hold_the_power_off() {
        assert_eq!(WifiOff::from_reply(Err(Unanswered::Late)), WifiOff::Late);
        let (_, calls, _) = served(Err(Unanswered::Late), 0);
        assert_eq!(calls, ["wifi", "power"]);
        let line = WifiOff::Late.line();
        assert_eq!(
            line,
            b"wifi driver did not answer within 2 s, card left as it is"
        );
    }

    #[test]
    fn a_refused_power_off_goes_back_to_the_desktop_with_its_code() {
        let (reply, _, _) = served(Ok([STATUS_OK, 0, 0, 0]), 9);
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
