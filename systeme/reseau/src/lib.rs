//! Le réseau de Silex, sans matériel : tout se teste sur l'hôte.
//!
//! - [`Port`] : la carte que sert le pilote de Quartz (protocole des
//!   trames, `quartz_wire::frames`), vue par le gestionnaire de réseau de
//!   Tourmaline comme un lien Ethernet ou Wi-Fi (`tourmaline_link::Link`,
//!   `tourmaline_link::Wifi`) ;
//! - [`saved_network`] : le réseau Wi-Fi enregistré, lu dans l'image ;
//! - [`kept`] : les réseaux enregistrés depuis Réglages, gardés sur le
//!   volume de la partition d'essai ou en mémoire ;
//! - [`journal`] : chaque ligne du journal qui parle d'un réseau, sans
//!   jamais son nom ni une adresse matérielle entière ;
//! - [`Panel`] : le gestionnaire vu par le panneau Réseau de Réglages
//!   (`jaspe_reseau::Network`), que le service sert au bureau ;
//! - [`Probe`] : la sonde de l'image d'essai — un nom résolu, puis un écho
//!   TCP vérifié octet par octet ;
//! - [`Https`] : la sonde HTTPS de l'image d'essai — TLS 1.3 de
//!   Tourmaline vers un serveur dont on ne croit que la racine donnée
//!   ([`trusting`]), puis une demande `GET` et la réponse lue ;
//! - [`Web`] : la sonde d'Internet — un nom résolu, une connexion TCP au
//!   port 80, la ligne d'état d'une réponse à `HEAD`.
//!
//! Le service `reseau` (`src/service.rs`, fonctionnalité `service`)
//! fournit le reste : appels au pilote et mémoire de la fenêtre, reçus de
//! Basalte, et l'horloge.
#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

mod https;
pub mod journal;
pub mod kept;
mod panel;
mod port;
mod probe;
mod saved;
mod web;

/// Entrée de l'image de démarrage qui porte la racine de l'autorité de
/// certification d'essai (DER) : image d'essai seulement ; la sonde HTTPS
/// ne croit qu'elle.
pub const TEST_ROOT_ENTRY: &str = "reseau-racine-essai";
/// Entrée de l'image de démarrage qui porte la liste de révocation de
/// l'autorité d'essai (CRL, DER) : image d'essai seulement ; la sonde
/// HTTPS la passe à Tourmaline.
pub const TEST_CRL_ENTRY: &str = "reseau-revocation-essai";
/// Entrée de l'image de démarrage qui porte le réseau Wi-Fi enregistré
/// (`ssid=`, `psk=`), toujours là, [`NO_SAVED_NETWORK`] sans réseau :
/// `reseau` la reçoit seule, par `boot-entry:reseau-wifi` (Basalte 0.29.0).
pub const SAVED_ENTRY: &str = "reseau-wifi";

pub use https::{
    Distrust, HEAP_BYTES, Https, HttpsReport, HttpsTarget, LISTS_HEAP_PEAK, MAX_LISTS_BYTES,
    Trusted, distrust_lines, get_request, trusting, user_text,
};
pub use panel::{Panel, Tracker};
pub use port::{OpenError, Port, RETRY_FIRST_MS, RETRY_MAX_MS, Recovery, Window};
pub use probe::{PAYLOAD_BYTES, Probe, Report, Target, payload};
pub use saved::{NO_SAVED_NETWORK, SavedError, saved_entry, saved_network};
pub use web::{Web, WebReport, head_request, http_status};
