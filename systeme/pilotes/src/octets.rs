//! Les protocoles d'octets du bureau : Réglages vers `reglagesd`, le
//! panneau Réseau vers `reseau`.
//!
//! Le bureau tient lui-même le point d'appel de chaque service (Basalte
//! 0.27.0 : 32 capacités par service) : chaque appel va droit au service
//! de son protocole, sans processus entre les deux. Un service qui ne
//! répond pas (`reseau` sans carte a fini) est une erreur de lien.

use alloc::vec::Vec;

/// Étiquette du protocole de `reglagesd` (`jaspe_reglages::wire`) : « RG »,
/// version 1.
pub const REGLAGES_LABEL: u32 = 0x5247_0001;
/// Étiquette du protocole du service `reseau` (`jaspe_reseau::wire`) :
/// « RS », version 1.
pub const RESEAU_LABEL: u32 = 0x5253_0001;

/// Erreur d'un lien d'octets : le service ne répond pas.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Unanswered;

/// Un aller-retour d'octets (256 au plus dans chaque sens) sous une
/// étiquette de protocole, vers un service : ce que le processus fournit,
/// appels au noyau.
pub trait Wire {
    /// Envoie `request` sous `label` ; rend les octets de la réponse dans
    /// `reply` (vidé d'abord).
    ///
    /// # Errors
    /// [`Unanswered`] : l'appel n'est pas arrivé.
    fn exchange(
        &mut self,
        label: u32,
        request: &[u8],
        reply: &mut Vec<u8>,
    ) -> Result<(), Unanswered>;
}

/// Le côté appelant d'un protocole d'octets : il réalise le `Link` de
/// `jaspe_reglages` et celui de `jaspe_reseau`.
#[derive(Debug)]
pub struct Bytes<W> {
    wire: W,
    label: u32,
}

impl<W: Wire> Bytes<W> {
    /// Le protocole `label` sur `wire`.
    pub const fn new(wire: W, label: u32) -> Self {
        Self { wire, label }
    }

    fn call(&mut self, request: &[u8], reply: &mut Vec<u8>) -> Result<(), Unanswered> {
        reply.clear();
        let answered = self.wire.exchange(self.label, request, reply);
        if answered.is_err() {
            reply.clear();
        }
        answered
    }
}

impl<W: Wire> jaspe_reglages::Link for Bytes<W> {
    fn call(
        &mut self,
        request: &[u8],
        reply: &mut Vec<u8>,
    ) -> Result<(), jaspe_reglages::LinkError> {
        Self::call(self, request, reply).map_err(|_| jaspe_reglages::LinkError)
    }
}

impl<W: Wire> jaspe_reseau::Link for Bytes<W> {
    fn call(&mut self, request: &[u8], reply: &mut Vec<u8>) -> Result<(), jaspe_reseau::LinkError> {
        Self::call(self, request, reply).map_err(|_| jaspe_reseau::LinkError)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use jaspe_reglages::{Settings, Value};
    use jaspe_reseau::{Network, Phase};

    /// `reglagesd`, comme le processus le sert : il ne répond qu'à son
    /// protocole.
    struct Reglagesd(Option<jaspe_reglages::Service>);

    impl Wire for Reglagesd {
        fn exchange(
            &mut self,
            label: u32,
            request: &[u8],
            reply: &mut Vec<u8>,
        ) -> Result<(), Unanswered> {
            match (&mut self.0, label) {
                (Some(service), REGLAGES_LABEL) => {
                    service.handle("bureau", request, reply);
                    Ok(())
                }
                _ => Err(Unanswered),
            }
        }
    }

    /// `reseau`, comme le processus le sert.
    struct Reseau(Option<jaspe_reseau::fake::SimNetwork>);

    impl Wire for Reseau {
        fn exchange(
            &mut self,
            label: u32,
            request: &[u8],
            reply: &mut Vec<u8>,
        ) -> Result<(), Unanswered> {
            match (&mut self.0, label) {
                (Some(network), RESEAU_LABEL) => {
                    jaspe_reseau::serve(network, request, reply);
                    Ok(())
                }
                _ => Err(Unanswered),
            }
        }
    }

    /// Réglages et réseau, chacun droit à son service, comme dans le
    /// bureau.
    #[test]
    fn each_protocol_goes_straight_to_its_service() {
        let service = crate::settings::settings_service(None).unwrap();
        let mut settings =
            jaspe_reglages::Client::new(Bytes::new(Reglagesd(Some(service)), REGLAGES_LABEL));
        settings
            .set(jaspe_reglages::silex::THEME, &Value::Choice("clair".into()))
            .unwrap();
        assert_eq!(
            settings.get(jaspe_reglages::silex::THEME),
            Ok(Value::Choice("clair".into()))
        );
        let network = jaspe_reseau::fake::SimNetwork::default();
        let mut network =
            jaspe_reseau::Client::new(Bytes::new(Reseau(Some(network)), RESEAU_LABEL));
        assert_eq!(network.status().unwrap().phase, Phase::Disconnected);
    }

    /// Un service qui ne répond pas, ou un autre protocole : une erreur de
    /// lien, jamais une réponse mal formée.
    #[test]
    fn an_absent_service_is_a_link_error() {
        let mut settings = jaspe_reglages::Client::new(Bytes::new(Reglagesd(None), REGLAGES_LABEL));
        assert_eq!(settings.keeping(), Err(jaspe_reglages::Error::Link));
        let mut network = jaspe_reseau::Client::new(Bytes::new(Reseau(None), RESEAU_LABEL));
        assert_eq!(network.status(), Err(jaspe_reseau::Error::Unavailable));
        let service = crate::settings::settings_service(None).unwrap();
        let mut wrong =
            jaspe_reglages::Client::new(Bytes::new(Reglagesd(Some(service)), RESEAU_LABEL));
        assert_eq!(wrong.keeping(), Err(jaspe_reglages::Error::Link));
    }
}
