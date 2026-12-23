//! Les réseaux Wi-Fi enregistrés, gardés d'un démarrage à l'autre.
//!
//! Le service `reseau` les garde dans le fichier [`SAVED_FILE`] de son
//! dossier privé (`prive/reseau/`, sa seule racine chez Ardoise 0.17.0) sur
//! le volume de la partition d'essai quand ce volume répond, en mémoire seulement sinon (il le dit au journal). Le texte est
//! celui de l'entrée `reseau-wifi` de l'image ([`crate::saved_network`]),
//! un bloc par réseau, séparés par une ligne vide :
//!
//! ```text
//! ssid=<nom>
//! psk=<phrase secrète>
//!
//! ssid=<réseau ouvert>
//! ```
//!
//! Ce dossier, Ardoise ne le donne qu'à l'étiquette de `reseau` : ni le
//! bureau ni `reglagesd` ne l'atteignent. Les phrases y restent en clair
//! au repos, lisibles par `ardoised` et par qui lit la partition : le
//! chiffrement viendra avec Obsidienne et Onyx. Les tampons
//! qui l'ont porté sont remis à zéro dès qu'ils ne servent plus ; la
//! phrase n'est jamais écrite au journal.

use alloc::boxed::Box;
use alloc::vec::Vec;

use jaspe_reglages::Backend;
use jaspe_reglages::file::MAX_FILE;
use tourmaline_link::{Security, Ssid};
use tourmaline_manager::{Passphrase, Profile, Profiles, SecretId, SecretStore};

use crate::saved::{SavedError, saved_network};

/// Nom du fichier, à la racine que le service de fichiers donne à `reseau`
/// (son dossier privé).
pub const SAVED_FILE: &str = ".reseau";

/// Remet à zéro des octets qui ont porté une phrase : l'effacement unique
/// de l'assemblage (`ardoise_proto::wipe`, écritures volatiles).
pub use ardoise_proto::wipe;

/// Le texte des réseaux à garder : chaque profil Wi-Fi ouvert, et chaque
/// profil protégé dont la phrase est gardée. Un nom qui porte un saut de
/// ligne ne s'écrit pas dans ce texte : il n'est pas gardé.
pub fn encode(profiles: &Profiles, secrets: &mut impl SecretStore) -> Vec<u8> {
    let mut out = Vec::new();
    for profile in profiles.iter() {
        let name = profile.ssid.as_bytes();
        if name.iter().any(|b| matches!(b, b'\n' | b'\r')) {
            continue;
        }
        let secret = if profile.security.needs_passphrase() {
            match secrets.load(&SecretId::wifi(&profile.ssid)) {
                Some(secret) => Some(secret),
                None => continue,
            }
        } else {
            None
        };
        if !out.is_empty() {
            out.push(b'\n');
        }
        out.extend_from_slice(b"ssid=");
        out.extend_from_slice(name);
        out.push(b'\n');
        if let Some(secret) = secret {
            out.extend_from_slice(b"psk=");
            out.extend_from_slice(secret.expose());
            out.push(b'\n');
        }
    }
    out
}

/// Les réseaux du texte, dans l'ordre ; un bloc refusé est sauté et sa
/// raison rendue à part (jamais la phrase).
pub fn decode(text: &[u8]) -> (Vec<(Ssid, Option<Passphrase>)>, Vec<SavedError>) {
    let mut found = Vec::new();
    let mut refused = Vec::new();
    // Les blocs : des lignes non vides consécutives.
    let mut from = None;
    let mut offset = 0;
    let mut blocks = Vec::new();
    for line in text.split(|b| *b == b'\n') {
        let blank = line.strip_suffix(b"\r").unwrap_or(line).is_empty();
        match (blank, from) {
            (false, None) => from = Some(offset),
            (true, Some(start)) => {
                blocks.push(start..offset);
                from = None;
            }
            _ => {}
        }
        offset += line.len() + 1;
    }
    if let Some(start) = from {
        blocks.push(start..text.len());
    }
    for block in blocks {
        match text.get(block).map(saved_network) {
            Some(Ok(network)) => found.push(network),
            Some(Err(why)) => refused.push(why),
            None => {}
        }
    }
    (found, refused)
}

/// Le profil d'un réseau gardé.
#[must_use]
pub fn profile(ssid: Ssid, passphrase: Option<&Passphrase>) -> Profile {
    let security = if passphrase.is_some() {
        Security::Wpa2Personal
    } else {
        Security::Open
    };
    Profile::wifi(ssid, security)
}

/// Empreinte d'un texte (FNV-1a) : savoir qu'il a changé sans le garder.
fn fingerprint(text: &[u8]) -> u64 {
    text.iter().fold(0xcbf2_9ce4_8422_2325, |hash, byte| {
        (hash ^ u64::from(*byte)).wrapping_mul(0x0100_0000_01b3)
    })
}

/// Où sont gardés les réseaux enregistrés : ce que le journal dit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Keeping {
    /// Sur le volume de la partition d'essai.
    Disk,
    /// En mémoire seulement : perdus à l'arrêt.
    Memory,
    /// Le volume ne s'est pas lu : rien n'y est écrit, en mémoire.
    DiskFailed,
}

impl Keeping {
    /// La ligne du journal.
    #[must_use]
    pub const fn line(self) -> &'static str {
        match self {
            Self::Disk => "saved networks kept on the test partition",
            Self::Memory => "saved networks kept in memory, lost at shutdown",
            Self::DiskFailed => "saved networks in memory, the volume refused them",
        }
    }
}

/// Ce qu'une mise à jour a fait du fichier.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Saved {
    /// Rien n'a changé, ou les réseaux ne vivent qu'en mémoire.
    Unchanged,
    /// Le fichier a été réécrit.
    Written,
    /// Le volume a refusé l'écriture.
    Refused,
    /// Plus que la borne des fichiers de réglages : rien d'écrit, le
    /// fichier d'avant reste.
    TooLarge,
}

/// Le fichier des réseaux : relu au démarrage, réécrit quand le texte
/// change.
pub struct Keeper {
    backend: Option<Box<dyn Backend>>,
    keeping: Keeping,
    last: u64,
}

/// Les réseaux relus d'un fichier, et les raisons des blocs refusés.
pub type Read = (Vec<(Ssid, Option<Passphrase>)>, Vec<SavedError>);

impl Keeper {
    /// Relit le fichier de `backend` (aucun : en mémoire) et rend les
    /// réseaux lus. Un volume qui ne se lit pas n'est jamais réécrit.
    pub fn open(backend: Option<Box<dyn Backend>>) -> (Self, Read) {
        let memory = |keeping| Self {
            backend: None,
            keeping,
            last: fingerprint(b""),
        };
        let Some(mut backend) = backend else {
            return (memory(Keeping::Memory), (Vec::new(), Vec::new()));
        };
        let Ok(text) = backend.load() else {
            return (memory(Keeping::DiskFailed), (Vec::new(), Vec::new()));
        };
        let mut text = text.unwrap_or_default();
        // `FileBackend` rend un octet de plus que la borne d'un fichier
        // trop grand : lu en partie, il ferait adopter un réseau coupé (une
        // phrase tronquée). Refusé en entier, et jamais réécrit.
        if text.len() > MAX_FILE {
            wipe(&mut text);
            return (
                memory(Keeping::DiskFailed),
                (Vec::new(), alloc::vec![SavedError::TooLarge]),
            );
        }
        let read = decode(&text);
        let last = fingerprint(&text);
        wipe(&mut text);
        let keeper = Self {
            backend: Some(backend),
            keeping: Keeping::Disk,
            last,
        };
        (keeper, read)
    }

    /// Où sont gardés les réseaux.
    #[must_use]
    pub const fn keeping(&self) -> Keeping {
        self.keeping
    }

    /// Réécrit le fichier si les réseaux à garder ont changé.
    pub fn update(&mut self, profiles: &Profiles, secrets: &mut impl SecretStore) -> Saved {
        let Some(backend) = self.backend.as_mut() else {
            return Saved::Unchanged;
        };
        let mut text = encode(profiles, secrets);
        let now = fingerprint(&text);
        let saved = if now == self.last {
            Saved::Unchanged
        } else if text.len() > MAX_FILE {
            // Il ne serait relu qu'en partie : le fichier d'avant reste.
            Saved::TooLarge
        } else if backend.save(&text).is_ok() {
            self.last = now;
            Saved::Written
        } else {
            Saved::Refused
        };
        wipe(&mut text);
        saved
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::format;
    use alloc::rc::Rc;
    use core::cell::RefCell;
    use jaspe_reglages::BackendError;
    use tourmaline_manager::VolatileSecrets;

    fn ssid(name: &str) -> Ssid {
        Ssid::new(name.as_bytes()).unwrap()
    }

    /// Un fichier en mémoire, partagé entre deux démarrages, et le
    /// nombre de ses écritures.
    #[derive(Clone, Default)]
    struct File(Rc<RefCell<Option<Vec<u8>>>>, Rc<RefCell<u32>>);

    impl Backend for File {
        fn load(&mut self) -> Result<Option<Vec<u8>>, BackendError> {
            Ok(self.0.borrow().clone())
        }
        fn save(&mut self, bytes: &[u8]) -> Result<(), BackendError> {
            *self.1.borrow_mut() += 1;
            *self.0.borrow_mut() = Some(bytes.to_vec());
            Ok(())
        }
    }

    fn maison() -> (Profiles, VolatileSecrets) {
        let mut profiles = Profiles::default();
        profiles.add(Profile::wifi(ssid("Maison"), Security::Wpa2Personal));
        profiles.add(Profile::wifi(ssid("Café"), Security::Open));
        profiles.add(Profile::wifi(ssid("Voisin"), Security::Wpa2Personal));
        let mut secrets = VolatileSecrets::default();
        secrets
            .store(
                &SecretId::wifi(&ssid("Maison")),
                &Passphrase::new(b"cle-de-maison").unwrap(),
            )
            .unwrap();
        (profiles, secrets)
    }

    /// Ouvert, protégé avec sa phrase, protégé sans phrase (pas gardé) :
    /// le texte relu rend les deux premiers.
    #[test]
    fn saved_networks_round_trip() {
        let (profiles, mut secrets) = maison();
        let mut text = encode(&profiles, &mut secrets);
        let (found, refused) = decode(&text);
        assert!(refused.is_empty());
        let names: Vec<_> = found.iter().map(|(s, _)| *s).collect();
        assert!(names.contains(&ssid("Maison")) && names.contains(&ssid("Café")));
        assert_eq!(names.len(), 2);
        let maison = found.iter().find(|(s, _)| *s == ssid("Maison")).unwrap();
        assert_eq!(maison.1.as_ref().unwrap().expose(), b"cle-de-maison");
        assert!(found.iter().any(|(s, p)| *s == ssid("Café") && p.is_none()));
        wipe(&mut text);
        assert!(text.iter().all(|b| *b == 0));
    }

    /// Un bloc abîmé est sauté, les autres restent ; la raison ne porte
    /// pas la phrase.
    #[test]
    fn a_damaged_block_is_skipped() {
        let text = b"ssid=Maison\npsk=court\n\nssid=Cafe\n\n\nbizarre=1\n";
        let (found, refused) = decode(text);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].0, ssid("Cafe"));
        assert_eq!(refused.len(), 2);
        for why in refused {
            assert!(!format!("{why:?}").contains("court"));
        }
        assert_eq!(decode(b"").0.len(), 0);
    }

    /// Écrit au premier changement seulement, relu au démarrage suivant.
    #[test]
    fn the_keeper_writes_on_change_and_reads_back() {
        let file = File::default();
        let (mut keeper, (found, _)) = Keeper::open(Some(Box::new(file.clone())));
        assert_eq!(keeper.keeping(), Keeping::Disk);
        assert!(found.is_empty());
        let (profiles, mut secrets) = maison();
        assert_eq!(keeper.update(&profiles, &mut secrets), Saved::Written);
        assert_eq!(keeper.update(&profiles, &mut secrets), Saved::Unchanged);
        assert_eq!(*file.1.borrow(), 1);
        let (mut again, (found, _)) = Keeper::open(Some(Box::new(file.clone())));
        assert_eq!(found.len(), 2);
        // Relu tel quel : rien à réécrire.
        assert_eq!(again.update(&profiles, &mut secrets), Saved::Unchanged);
        assert_eq!(*file.1.borrow(), 1);
        // Oublié : réécrit sans lui.
        let mut fewer = Profiles::default();
        fewer.add(Profile::wifi(ssid("Café"), Security::Open));
        assert_eq!(again.update(&fewer, &mut secrets), Saved::Written);
        assert_eq!(file.0.borrow().as_deref(), Some("ssid=Café\n".as_bytes()));
    }

    /// Sans volume : en mémoire ; volume illisible : jamais réécrit.
    #[test]
    fn without_a_readable_volume_nothing_is_written() {
        struct Broken;
        impl Backend for Broken {
            fn load(&mut self) -> Result<Option<Vec<u8>>, BackendError> {
                Err(BackendError)
            }
            fn save(&mut self, _: &[u8]) -> Result<(), BackendError> {
                panic!("un volume illisible a été écrit");
            }
        }
        let (profiles, mut secrets) = maison();
        let (mut memory, _) = Keeper::open(None);
        assert_eq!(memory.keeping(), Keeping::Memory);
        assert_eq!(memory.update(&profiles, &mut secrets), Saved::Unchanged);
        let (mut broken, _) = Keeper::open(Some(Box::new(Broken)));
        assert_eq!(broken.keeping(), Keeping::DiskFailed);
        assert_eq!(broken.update(&profiles, &mut secrets), Saved::Unchanged);
        assert_ne!(Keeping::DiskFailed.line(), Keeping::Memory.line());
    }

    /// Un fichier plus grand que la borne des fichiers de réglages
    /// (`MAX_FILE`) : `FileBackend` n'en rend que `MAX_FILE + 1` octets.
    /// Lus tels quels, ils feraient adopter un réseau coupé — ici une
    /// phrase tronquée qui tient encore dans les huit caractères permis.
    /// Le fichier est refusé en entier, et jamais réécrit.
    #[test]
    fn a_file_beyond_the_bound_is_refused_whole_and_kept() {
        let mut text = Vec::new();
        let mut at = 0;
        while text.len() < MAX_FILE - 40 {
            text.extend_from_slice(format!("ssid=remplissage-{at}\n\n").as_bytes());
            at += 1;
        }
        let cut = MAX_FILE + 1 - text.len();
        text.extend_from_slice(b"ssid=Victime\npsk=");
        let psk_at = text.len();
        text.extend_from_slice(b"phrase-entiere-de-la-victime\n");
        assert!(MAX_FILE + 1 - psk_at >= 8, "la coupe tombe dans la phrase");
        assert!(cut > 0);
        // Ce que `FileBackend` rend d'un tel fichier.
        text.truncate(MAX_FILE + 1);
        let file = File(Rc::new(RefCell::new(Some(text))), Rc::default());
        let (mut keeper, (found, refused)) = Keeper::open(Some(Box::new(file.clone())));
        assert!(found.is_empty(), "{} réseaux lus", found.len());
        assert_eq!(refused, [SavedError::TooLarge]);
        assert_eq!(keeper.keeping(), Keeping::DiskFailed);
        let (profiles, mut secrets) = maison();
        assert_eq!(keeper.update(&profiles, &mut secrets), Saved::Unchanged);
        assert_eq!(*file.1.borrow(), 0);
    }

    /// Plus de réseaux que la borne n'en tient : rien n'est écrit, le
    /// fichier d'avant reste, et la raison est dite.
    #[test]
    fn networks_beyond_the_bound_are_not_written() {
        let file = File::default();
        let (mut keeper, _) = Keeper::open(Some(Box::new(file.clone())));
        let (few, mut secrets) = maison();
        assert_eq!(keeper.update(&few, &mut secrets), Saved::Written);
        let before = file.0.borrow().clone();
        let mut many = Profiles::default();
        for at in 0..2_000 {
            let name = format!("{at:0>32}");
            many.add(Profile::wifi(ssid(&name), Security::Open));
        }
        assert!(encode(&many, &mut secrets).len() > MAX_FILE);
        assert_eq!(keeper.update(&many, &mut secrets), Saved::TooLarge);
        assert_eq!(*file.0.borrow(), before);
        assert_eq!(*file.1.borrow(), 1);
    }

    /// Le profil d'un réseau gardé suit la présence de sa phrase.
    #[test]
    fn a_kept_network_has_its_profile() {
        assert_eq!(profile(ssid("Café"), None).security, Security::Open);
        let secret = Passphrase::new(b"cle-de-maison").unwrap();
        assert_eq!(
            profile(ssid("Maison"), Some(&secret)).security,
            Security::Wpa2Personal
        );
    }
}
