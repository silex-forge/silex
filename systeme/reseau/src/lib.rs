//! Le réseau de Silex, sans matériel : tout se teste sur l'hôte.
//!
//! - [`Port`] : la carte que sert le pilote de Quartz (protocole des
//!   trames, `quartz_wire::frames`), vue par le gestionnaire de réseau de
//!   Tourmaline comme un lien Ethernet (`tourmaline_link::Link`) ;
//! - [`Probe`] : la sonde de l'image d'essai — un nom résolu, puis un écho
//!   TCP vérifié octet par octet.
//!
//! Le service `reseau` (`src/service.rs`, fonctionnalité `service`)
//! fournit le reste : appels au pilote et mémoire de la fenêtre, reçus de
//! Basalte, et l'horloge.
#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

mod port;
mod probe;

pub use port::{OpenError, Port, Window};
pub use probe::{PAYLOAD_BYTES, Probe, Report, Target, payload};
