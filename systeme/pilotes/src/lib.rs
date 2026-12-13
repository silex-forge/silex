//! Jonction entre les pilotes de Quartz et le bureau de Jaspe, sans
//! matériel : tout se teste sur l'hôte.
//!
//! - [`input`] : ce que sert le pilote des entrées de Quartz, traduit en
//!   événements du bureau (`jaspe_desktop::DeviceEvent`) ;
//! - [`notice`] : le bandeau qui dit à l'écran que le pilote des entrées ne répond pas ;
//! - [`screen`] : l'image du bureau recopiée, zone par zone, vers un tampon
//!   d'écran dont la géométrie a été vérifiée par `quartz-fb`.
//!
//! Le processus `bureau` fournit le reste : appels au pilote et
//! mémoire de l'écran, reçus de Basalte.
#![no_std]
#![forbid(unsafe_code)]

pub mod input;
pub mod notice;
pub mod screen;
