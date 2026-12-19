//! L'aiguillage du bureau : un seul point d'appel vers les services de
//! Réglages et de « Matériel », choisi par l'étiquette du protocole.
//!
//! Un service de Basalte a huit capacités au plus, et le bureau les a
//! toutes. Le processus `aiguillage` tient à sa place les points d'appel
//! vers l'inventaire de Quartz, vers `reglagesd`, vers `reseau` et vers
//! `arret` (le bouton d'arrêt du panneau), et fait
//! suivre chaque appel tel quel (mots, octets, étiquette) au service de son
//! protocole ; la réponse revient telle quelle. Il ne lit ni n'écrit rien
//! du contenu : la phrase secrète d'un réseau Wi-Fi y passe sans être
//! regardée ni écrite. Un appel d'un autre protocole est refusé, et un
//! service qui ne répond pas est dit par l'étiquette [`UNREACHABLE`].

use alloc::vec::Vec;

/// Étiquette du protocole de `reglagesd` (`jaspe_reglages::wire`) : « RG »,
/// version 1.
pub const REGLAGES_LABEL: u32 = 0x5247_0001;
/// Étiquette du protocole du service `reseau` (`jaspe_reseau::wire`) :
/// « RS », version 1.
pub const RESEAU_LABEL: u32 = 0x5253_0001;
/// Étiquette de la réponse de l'aiguillage quand le service visé ne
/// répond pas, ou que le protocole est inconnu.
pub const UNREACHABLE: u32 = 0x4147_FFFF;

/// Le service où va un appel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Route {
    /// L'inventaire de Quartz (« Matériel »).
    Inventory,
    /// Le magasin des réglages.
    Reglages,
    /// Le gestionnaire de réseau.
    Reseau,
    /// L'arrêt de la machine.
    Arret,
}

/// Le service du protocole `label` ; `None` pour un protocole inconnu.
#[must_use]
pub const fn route(label: u32) -> Option<Route> {
    match label {
        quartz_wire::inventory::LABEL => Some(Route::Inventory),
        REGLAGES_LABEL => Some(Route::Reglages),
        RESEAU_LABEL => Some(Route::Reseau),
        crate::arret::LABEL => Some(Route::Arret),
        _ => None,
    }
}

/// Erreur d'un lien d'octets : le service ne répond pas.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Unanswered;

/// Un aller-retour d'octets (256 au plus dans chaque sens) sous une
/// étiquette de protocole : ce que le processus fournit, appels au noyau.
pub trait Wire {
    /// Envoie `request` sous `label` ; rend l'étiquette de la réponse et
    /// ses octets dans `reply` (vidé d'abord).
    ///
    /// # Errors
    /// [`Unanswered`] : l'appel n'est pas arrivé.
    fn exchange(
        &mut self,
        label: u32,
        request: &[u8],
        reply: &mut Vec<u8>,
    ) -> Result<u32, Unanswered>;
}

/// Le côté appelant d'un protocole d'octets à travers l'aiguillage : il
/// réalise le `Link` de `jaspe_reglages` et celui de `jaspe_reseau`.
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
        match self.wire.exchange(self.label, request, reply)? {
            UNREACHABLE => {
                reply.clear();
                Err(Unanswered)
            }
            _ => Ok(()),
        }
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
    use alloc::rc::Rc;
    use core::cell::RefCell;
    use jaspe_reglages::{Settings, Value};
    use jaspe_reseau::{Network, Phase};

    /// Chaque protocole a son service ; un autre n'en a aucun.
    #[test]
    fn each_label_has_its_service() {
        assert_eq!(route(quartz_wire::inventory::LABEL), Some(Route::Inventory));
        assert_eq!(route(REGLAGES_LABEL), Some(Route::Reglages));
        assert_eq!(route(RESEAU_LABEL), Some(Route::Reseau));
        assert_eq!(route(crate::arret::LABEL), Some(Route::Arret));
        assert_eq!(route(ardoise_proto::LABEL), None);
        assert_eq!(route(UNREACHABLE), None);
        assert_eq!(route(0), None);
    }

    /// L'aiguillage : chaque étiquette vers son service, comme le
    /// processus le fait ; un service absent répond [`UNREACHABLE`].
    struct Switch {
        settings: Option<Rc<RefCell<jaspe_reglages::Service>>>,
        network: Option<jaspe_reseau::fake::SimNetwork>,
    }

    impl Wire for Switch {
        fn exchange(
            &mut self,
            label: u32,
            request: &[u8],
            reply: &mut Vec<u8>,
        ) -> Result<u32, Unanswered> {
            match (route(label), &self.settings, &mut self.network) {
                (Some(Route::Reglages), Some(service), _) => {
                    service.borrow_mut().handle("bureau", request, reply);
                    Ok(label)
                }
                (Some(Route::Reseau), _, Some(network)) => {
                    jaspe_reseau::serve(network, request, reply);
                    Ok(label)
                }
                _ => Ok(UNREACHABLE),
            }
        }
    }

    /// Réglages et réseau à travers l'aiguillage, comme dans le bureau.
    #[test]
    fn both_protocols_pass_through_the_switch() {
        let service = crate::settings::settings_service(None).unwrap();
        let shared = Rc::new(RefCell::new(Switch {
            settings: Some(Rc::new(RefCell::new(service))),
            network: Some(jaspe_reseau::fake::SimNetwork::default()),
        }));
        struct Handle(Rc<RefCell<Switch>>);
        impl Wire for Handle {
            fn exchange(
                &mut self,
                label: u32,
                request: &[u8],
                reply: &mut Vec<u8>,
            ) -> Result<u32, Unanswered> {
                self.0.borrow_mut().exchange(label, request, reply)
            }
        }
        let mut settings =
            jaspe_reglages::Client::new(Bytes::new(Handle(Rc::clone(&shared)), REGLAGES_LABEL));
        settings
            .set(jaspe_reglages::silex::THEME, &Value::Choice("clair".into()))
            .unwrap();
        assert_eq!(
            settings.get(jaspe_reglages::silex::THEME),
            Ok(Value::Choice("clair".into()))
        );
        let mut network = jaspe_reseau::Client::new(Bytes::new(Handle(shared), RESEAU_LABEL));
        assert_eq!(network.status().unwrap().phase, Phase::Disconnected);
    }

    /// Un service qui ne répond pas : une erreur de lien, jamais une
    /// réponse mal formée.
    #[test]
    fn an_absent_service_is_a_link_error() {
        let switch = Switch {
            settings: None,
            network: None,
        };
        let mut settings = jaspe_reglages::Client::new(Bytes::new(switch, REGLAGES_LABEL));
        assert_eq!(settings.keeping(), Err(jaspe_reglages::Error::Link));
        let switch = Switch {
            settings: None,
            network: None,
        };
        let mut network = jaspe_reseau::Client::new(Bytes::new(switch, RESEAU_LABEL));
        assert_eq!(network.status(), Err(jaspe_reseau::Error::Unavailable));
    }
}
