//! Jonction entre les pilotes de Quartz et le bureau de Jaspe, sans
//! matériel : tout se teste sur l'hôte.
//!
//! - [`arret`] : l'arrêt de la machine par le service `arret`, carte Wi-Fi
//!   éteinte d'abord ;
//! - [`disk`] : la racine d'un volume du disque, servi en lecture seule par
//!   `ext4d`, écrite au journal ;
//! - [`files`] : le service de fichiers d'Ardoise (`ardoise-proto`) vu par
//!   l'explorateur de Jaspe (`jaspe_bureau::Files`) ;
//! - [`inventory`] : l'inventaire servi par Quartz, et ce que le bureau sait
//!   lui-même, pour l'application « Matériel » de Jaspe ;
//! - [`input`] : ce que sert le pilote des entrées de Quartz, traduit en
//!   événements du bureau (`jaspe_desktop::DeviceEvent`) ;
//! - [`settings`] : le magasin des réglages que sert `reglagesd`, un
//!   fichier entier sur Ardoise et les lignes d'« À propos » ;
//! - [`journal`] : le journal du noyau relu par la capacité `log-read`,
//!   pour la session du journal de « Terminal » ;
//! - [`mesures`] : les mesures de « Moniteur », tirées de la capacité
//!   `stats` du noyau ;
//! - [`manifeste`] : l'indice de chaque service du manifeste de
//!   l'assemblage, par lequel un processus lit ses poignées par leur
//!   capacité ;
//! - [`materiel`] : les disques et le micrologiciel que le service
//!   `materiel` décrit au bureau, sans numéro de série ;
//! - [`octets`] : les protocoles d'octets du bureau vers `reglagesd` et
//!   `reseau`, chacun droit à son service ;
//! - [`relay`] : les clés sans attente, par un second fil du bureau ;
//! - [`rendu`] : le moteur de rendu par carte graphique, gardé par `rendud` ;
//! - [`reseau`] : ce qu'un refus de se connecter veut dire ;
//! - [`shell`] : le shell d'une fenêtre de Terminal, demandé à `terminald` ;
//! - [`notice`] : le bandeau qui dit à l'écran que le pilote des entrées ne répond pas ;
//! - [`screen`] : l'image du bureau recopiée, zone par zone, vers un tampon
//!   d'écran dont la géométrie a été vérifiée par `quartz-fb`.
//!
//! Le processus `bureau` fournit le reste : appels au pilote et
//! mémoire de l'écran, reçus de Basalte.
#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

pub mod arret;
pub mod disk;
pub mod ecran;
pub mod files;
pub mod fluidite;
pub mod input;
pub mod inventory;
pub mod journal;
pub mod keys;
pub mod manifeste;
pub mod materiel;
pub mod mesures;
pub mod notice;
pub mod octets;
pub mod relay;
pub mod rendu;
pub mod reseau;
pub mod retour;
pub mod screen;
pub mod settings;
pub mod shell;
