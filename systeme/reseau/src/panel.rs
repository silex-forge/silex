//! Le gestionnaire de Tourmaline vu par le panneau Réseau de Réglages :
//! le trait `jaspe_reseau::Network`, que le service `reseau` sert par le
//! protocole de `jaspe_reseau::wire`.
//!
//! Le gestionnaire ne garde pas pourquoi il attend une phrase ni pourquoi
//! il a abandonné : ses événements le disent une fois, le [`Tracker`] les
//! retient jusqu'à la demande suivante de l'interface. La phrase secrète
//! passe du protocole au gestionnaire (`Passphrase`, effacée à la
//! libération) sans être copiée ailleurs ni écrite au journal.

use alloc::string::String;
use alloc::vec::Vec;

use jaspe_reseau::{
    Address, Error, Failure, MAX_VISIBLE, Network, Phase, Prompt, Security, Status, Visible,
};
use tourmaline_link::{Instant, Link, LinkKind, Ssid};
use tourmaline_manager::machine::{self, PromptReason};
use tourmaline_manager::{
    Authenticator, ConnectError, Event, IpLayer, Manager, Passphrase, SecretId, SecretStore,
};

/// Ce que les événements du gestionnaire ont dit et que l'état ne garde
/// pas : pourquoi une phrase est demandée, le dernier échec.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Tracker {
    prompt: Option<Prompt>,
    failure: Option<Failure>,
    downgrade: bool,
}

impl Tracker {
    /// La dernière connexion demandée a été refusée parce que le réseau est
    /// retenu mieux protégé qu'il ne se montre.
    #[must_use]
    pub const fn downgrade(&self) -> bool {
        self.downgrade
    }

    /// Retient ce qu'un événement apprend à l'interface.
    pub fn observe(&mut self, event: &Event) {
        match event {
            Event::PassphraseRequired(request) => {
                self.prompt = Some(match request.reason {
                    PromptReason::Missing => Prompt::Missing,
                    PromptReason::Rejected => Prompt::Rejected,
                });
            }
            Event::GaveUp { failure, .. } => {
                self.failure = Some(match failure {
                    machine::Failure::Association => Failure::Association,
                    machine::Failure::Authentication => Failure::Authentication,
                    machine::Failure::Addressing => Failure::Addressing,
                });
            }
            Event::Connected(_) => self.failure = None,
            _ => {}
        }
    }

    /// Une demande de l'utilisateur : l'échec d'avant n'est plus à dire.
    fn asked(&mut self) {
        self.failure = None;
        self.downgrade = false;
    }
}

/// La sécurité vue par l'interface.
const fn security(of: tourmaline_link::Security) -> Security {
    match of {
        tourmaline_link::Security::Open => Security::Open,
        tourmaline_link::Security::Wep => Security::Wep,
        tourmaline_link::Security::Wpa2Personal => Security::Wpa2Personal,
        tourmaline_link::Security::Wpa3Personal => Security::Wpa3Personal,
        tourmaline_link::Security::Enterprise => Security::Enterprise,
    }
}

/// Un nom de réseau en texte : les octets qui ne sont pas de l'UTF-8
/// deviennent « � ».
fn text(ssid: &Ssid) -> String {
    String::from_utf8_lossy(ssid.as_bytes()).into_owned()
}

/// Le gestionnaire, à l'instant `now`, vu par l'interface.
pub struct Panel<'a, L, A, I, S> {
    /// Le gestionnaire.
    pub manager: &'a mut Manager<L, A, I, S>,
    /// Ce que ses événements ont dit.
    pub tracker: &'a mut Tracker,
    /// L'instant de la demande.
    pub now: Instant,
}

impl<L: Link, A: Authenticator, I: IpLayer, S: SecretStore> Panel<'_, L, A, I, S> {
    fn wifi(&self) -> bool {
        self.manager.link().kind() == LinkKind::Wifi
    }

    /// Une phrase est-elle gardée pour `ssid`, ou le réseau ouvert est-il
    /// connu ?
    fn known(&mut self, ssid: &Ssid) -> bool {
        let open = self
            .manager
            .profiles()
            .find(ssid)
            .is_some_and(|p| !p.security.needs_passphrase());
        open || self
            .manager
            .secrets_mut()
            .load(&SecretId::wifi(ssid))
            .is_some()
    }

    /// Le nom d'un réseau du dernier balayage, ou [`Error::Unknown`].
    fn seen(&self, name: &str) -> Result<Ssid, Error> {
        let ssid = Ssid::new(name.as_bytes()).map_err(|_| Error::Unknown)?;
        if self.manager.networks().iter().any(|bss| bss.ssid == ssid) {
            Ok(ssid)
        } else {
            Err(Error::Unknown)
        }
    }
}

impl<L: Link, A: Authenticator, I: IpLayer, S: SecretStore> Network for Panel<'_, L, A, I, S> {
    fn status(&mut self) -> Result<Status, Error> {
        let status = self.manager.status();
        let phase = match status.phase {
            machine::Phase::Disconnected => Phase::Disconnected,
            machine::Phase::Associating
            | machine::Phase::Authenticating
            | machine::Phase::Addressing => Phase::Connecting,
            machine::Phase::AwaitingPassphrase => Phase::AwaitingPassphrase,
            machine::Phase::Connected => Phase::Connected,
        };
        let address = status
            .address
            .filter(|_| phase == Phase::Connected)
            .map(|config| Address::new(config.address.octets(), config.prefix_len));
        Ok(Status {
            phase,
            wifi: self.wifi(),
            ssid: status.ssid.as_ref().map(text),
            address,
            prompt: self
                .tracker
                .prompt
                .filter(|_| phase == Phase::AwaitingPassphrase),
            failure: self.tracker.failure,
        })
    }

    fn networks(&mut self, out: &mut Vec<Visible>) -> Result<(), Error> {
        let mut names: Vec<Ssid> = Vec::new();
        // Du plus fort au plus faible ; un nom une fois, au plus fort de
        // ses points d'accès.
        let seen: Vec<_> = self.manager.networks().to_vec();
        for bss in seen {
            if names.len() >= MAX_VISIBLE {
                break;
            }
            if names.contains(&bss.ssid) {
                continue;
            }
            names.push(bss.ssid);
            out.push(Visible {
                ssid: text(&bss.ssid),
                signal_dbm: bss.signal_dbm,
                security: security(bss.security),
                known: self.known(&bss.ssid),
            });
        }
        Ok(())
    }

    fn scan(&mut self) -> Result<(), Error> {
        self.tracker.asked();
        self.manager.scan();
        Ok(())
    }

    fn connect(&mut self, ssid: &str) -> Result<(), Error> {
        self.tracker.asked();
        if !self.wifi() {
            return Err(Error::Refused);
        }
        let ssid = self.seen(ssid)?;
        self.manager
            .connect(&ssid, self.now)
            .map_err(|why| match why {
                ConnectError::NotSeen => Error::Unknown,
                // Vu, mais d'une sécurité qui n'est pas prise en charge, ou
                // plus faible que celle sous laquelle il est retenu : le
                // protocole de Jaspe n'a qu'un mot pour les deux ; le bureau
                // demande lequel (`silex_pilotes::reseau::State`).
                ConnectError::Unsupported => Error::Refused,
                ConnectError::Downgrade => {
                    self.tracker.downgrade = true;
                    Error::Refused
                }
            })
    }

    fn passphrase(&mut self, ssid: &str, secret: &[u8], remember: bool) -> Result<(), Error> {
        self.tracker.asked();
        let ssid = Ssid::new(ssid.as_bytes()).map_err(|_| Error::Unknown)?;
        let passphrase = Passphrase::new(secret).map_err(|_| Error::BadPassphrase)?;
        if self
            .manager
            .provide_passphrase(&ssid, passphrase, remember, self.now)
        {
            self.tracker.prompt = None;
            Ok(())
        } else {
            Err(Error::Refused)
        }
    }

    fn disconnect(&mut self) -> Result<(), Error> {
        self.tracker.asked();
        self.manager.disconnect(self.now);
        Ok(())
    }

    fn forget(&mut self, ssid: &str) -> Result<(), Error> {
        self.tracker.asked();
        let ssid = Ssid::new(ssid.as_bytes()).map_err(|_| Error::Unknown)?;
        let known = self.manager.profiles().find(&ssid).is_some() || self.known(&ssid);
        if !known {
            return Err(Error::Unknown);
        }
        self.manager.forget(&ssid, self.now);
        Ok(())
    }
}
