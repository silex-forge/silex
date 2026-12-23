//! Secrets d'essai du chiffrement : la phrase que les scénarios tapent
//! pour protéger, puis ouvrir, le volume d'une image de disque d'essai.
//!
//! Tirée à la première construction dans `target/silex/cles-essai/`,
//! jamais commitée, jamais réelle : elle ne protège qu'un fichier d'image
//! que QEMU sert, jamais une partition d'un vrai disque. La clé USB
//! publiée ne doit en porter aucun octet ([`carrier`], vérifié par
//! `cargo xtask cle` avant toute écriture).

use std::fs;
use std::hash::{BuildHasher, RandomState};
use std::io;
use std::path::{Path, PathBuf};

/// Lettres que QWERTY et AZERTY placent sur les mêmes touches : la
/// touche que le moniteur de QEMU nomme `b` donne « b » dans les deux.
pub const SAME_ON_BOTH: &str = "bcdefghijklnoprstuvxy";

/// Longueur de la phrase d'essai : 16 lettres parmi 21, 70 bits.
pub const PHRASE_LETTERS: usize = 16;

/// Dossier des secrets d'essai.
#[must_use]
pub fn dir(work: &Path) -> PathBuf {
    work.join("cles-essai")
}

/// La phrase d'essai de `work` (`target/silex`), tirée et gardée la
/// première fois (fichier lisible du seul propriétaire).
///
/// # Errors
/// Lecture ou écriture du dossier.
pub fn phrase(work: &Path) -> io::Result<String> {
    let dir = dir(work);
    let path = dir.join("phrase");
    if let Ok(text) = fs::read_to_string(&path)
        && valid(&text)
    {
        return Ok(text);
    }
    fs::create_dir_all(&dir)?;
    let text = draw();
    write_private(&path, text.as_bytes())?;
    Ok(text)
}

/// Une phrase d'essai bien formée.
fn valid(text: &str) -> bool {
    text.chars().count() == PHRASE_LETTERS && text.chars().all(|c| SAME_ON_BOTH.contains(c))
}

/// Tire une phrase : les clés aléatoires de `RandomState` (que la
/// bibliothèque standard prend du système, sans lire de fichier),
/// une lettre par mot haché. Assez pour une image jetable, pas pour un
/// vrai secret.
fn draw() -> String {
    let letters: Vec<char> = SAME_ON_BOTH.chars().collect();
    let state = RandomState::new();
    (0..PHRASE_LETTERS)
        .map(|i| {
            let word = state.hash_one(i);
            let at = usize::try_from(word % letters.len() as u64).unwrap_or(0);
            letters.get(at).copied().unwrap_or('b')
        })
        .collect()
}

/// Écrit `bytes` dans un fichier lisible du seul propriétaire : créé
/// d'emblée en 0600, ou ramené à 0600 avant d'être réécrit s'il existait ;
/// le secret n'est jamais dans un fichier aux droits plus larges.
#[cfg(unix)]
fn write_private(path: &Path, bytes: &[u8]) -> io::Result<()> {
    use std::io::Write;
    use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(0o600)
        .open(path)?;
    file.set_permissions(fs::Permissions::from_mode(0o600))?;
    file.write_all(bytes)
}

#[cfg(not(unix))]
fn write_private(path: &Path, bytes: &[u8]) -> io::Result<()> {
    fs::write(path, bytes)
}

/// La clé de secours de l'image chiffrée d'essai, gardée (fichier lisible
/// du seul propriétaire) pour le scénario qui la tape.
///
/// # Errors
/// Écriture du dossier.
pub fn keep_recovery(work: &Path, text: &[u8]) -> io::Result<()> {
    let dir = dir(work);
    fs::create_dir_all(&dir)?;
    write_private(&dir.join("secours"), text)
}

/// La clé de secours gardée par [`keep_recovery`].
///
/// # Errors
/// Lecture, ou texte qui n'est pas de l'UTF-8.
pub fn recovery(work: &Path) -> io::Result<String> {
    let bytes = fs::read(dir(work).join("secours"))?;
    String::from_utf8(bytes).map_err(io::Error::other)
}

/// L'aléa de l'hôte pour l'image chiffrée d'essai : SipHash à clés tirées
/// par la bibliothèque standard (sans lire de fichier), sur un compteur.
/// Pour une image jetable, jamais pour un vrai secret.
pub struct HostRandom {
    state: RandomState,
    counter: u64,
}

impl HostRandom {
    #[must_use]
    pub fn new() -> Self {
        Self {
            state: RandomState::new(),
            counter: 0,
        }
    }
}

impl Default for HostRandom {
    fn default() -> Self {
        Self::new()
    }
}

impl ardoise_core::EntropySource for HostRandom {
    fn fill(&mut self, out: &mut [u8]) -> Result<(), ardoise_core::RandomError> {
        for chunk in out.chunks_mut(8) {
            self.counter = self.counter.wrapping_add(1);
            let word = self.state.hash_one(self.counter).to_le_bytes();
            chunk.copy_from_slice(word.get(..chunk.len()).unwrap_or_default());
        }
        Ok(())
    }
}

/// Les formes cherchées des secrets d'essai tirés dans `work` : la phrase
/// et la clé de secours en texte, la clé brute (32 octets), et chacune en
/// UTF-16. Une autre forme (compressée, chiffrée) n'est pas reconnue : ce
/// contrôle est un filet, rien dans la construction de l'ESP ne lit ce
/// dossier.
///
/// # Errors
/// Phrase ou clé de secours absente ou mal formée (après un `cargo
/// clean`, ou avant tout scénario du chiffrement) : le contrôle ne passe
/// pas à vide.
fn drawn(work: &Path) -> Result<Vec<Vec<u8>>, String> {
    let missing = |what: &str| {
        format!(
            "{what} d'essai absente ou abîmée dans {} : lancez d'abord les scénarios \
             (cargo xtask test), le contrôle de la clé ne passe pas à vide",
            dir(work).display()
        )
    };
    let phrase = fs::read(dir(work).join("phrase"))
        .ok()
        .filter(|bytes| std::str::from_utf8(bytes).is_ok_and(valid))
        .ok_or_else(|| missing("phrase"))?;
    let text = fs::read(dir(work).join("secours")).map_err(|_| missing("clé de secours"))?;
    let raw = ardoise_proto::parse_recovery(&text).ok_or_else(|| missing("clé de secours"))?;
    let utf16 = |t: &[u8]| t.iter().flat_map(|&b| [b, 0]).collect::<Vec<u8>>();
    Ok(vec![
        utf16(&phrase),
        utf16(&text),
        phrase,
        text,
        raw.to_vec(),
    ])
}

/// Le chemin du premier fichier de `lot` (chemin, contenu) qui porte un
/// secret d'essai tiré dans `work` ; `None` si aucun n'en porte.
///
/// # Errors
/// Les secrets d'essai manquent ([`drawn`]).
pub fn carrier<'a>(work: &Path, lot: &'a [(String, Vec<u8>)]) -> Result<Option<&'a str>, String> {
    let secrets = drawn(work)?;
    Ok(lot
        .iter()
        .find(|(_, bytes)| {
            secrets
                .iter()
                .any(|s| bytes.windows(s.len()).any(|w| w == s.as_slice()))
        })
        .map(|(path, _)| path.as_str()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let dir = crate::build::work_dir().join("essais").join(name);
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// Tirée une fois, gardée, de lettres que les deux claviers tapent
    /// pareil ; une phrase abîmée est tirée de nouveau.
    #[test]
    fn the_phrase_is_drawn_once_and_typed_the_same_on_both_layouts() {
        let work = scratch("secrets-phrase");
        let first = phrase(&work).unwrap();
        assert!(valid(&first), "{first}");
        assert_eq!(phrase(&work).unwrap(), first);
        for bad in ["aqzwm", "", "pierre de silex"] {
            assert!(!valid(bad), "{bad}");
        }
        fs::write(dir(&work).join("phrase"), "court").unwrap();
        let again = phrase(&work).unwrap();
        assert!(valid(&again));
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = fs::metadata(dir(&work).join("phrase"))
                .unwrap()
                .permissions()
                .mode();
            assert_eq!(mode & 0o077, 0, "{mode:o}");
        }
    }

    /// Un lot qui porte la phrase ou la clé de secours, en texte, brute (32
    /// octets) ou en UTF-16, est refusé, avec le chemin. Sans les secrets
    /// tirés (après un `cargo clean`), le contrôle échoue au lieu de passer
    /// à vide (relecture de Silex 0.45.0, m5).
    #[test]
    fn a_lot_carrying_a_test_secret_is_named() {
        let work = scratch("secrets-lot");
        let lot = vec![("EFI/a.bin".to_string(), b"rien".to_vec())];
        assert!(carrier(&work, &lot).is_err());
        let text = phrase(&work).unwrap();
        assert!(carrier(&work, &lot).is_err(), "sans clé de secours");
        let key = ardoise_proto::recovery_text(&[0xA7; 32]);
        keep_recovery(&work, &key).unwrap();
        assert_eq!(carrier(&work, &lot), Ok(None));
        let utf16 = |t: &[u8]| t.iter().flat_map(|&b| [b, 0]).collect::<Vec<u8>>();
        for (name, bytes) in [
            ("phrase", format!("xx{text}yy").into_bytes()),
            ("phrase-utf16", utf16(text.as_bytes())),
            ("secours", key.to_vec()),
            ("secours-brute", [b"x".as_slice(), &[0xA7; 32]].concat()),
            ("secours-utf16", utf16(&key)),
        ] {
            let mut lot = lot.clone();
            lot.push((format!("EFI/{name}"), bytes));
            assert_eq!(
                carrier(&work, &lot),
                Ok(Some(format!("EFI/{name}").as_str())),
                "{name}"
            );
        }
        fs::write(dir(&work).join("secours"), b"abime").unwrap();
        assert!(carrier(&work, &lot).is_err(), "clé de secours abîmée");
    }

    /// Les fichiers des secrets ne sont lisibles que du propriétaire, même
    /// quand ils remplacent un fichier plus ouvert.
    #[cfg(unix)]
    #[test]
    fn secret_files_are_private_even_when_replacing_an_open_file() {
        use std::os::unix::fs::PermissionsExt;
        let work = scratch("secrets-droits");
        fs::create_dir_all(dir(&work)).unwrap();
        let path = dir(&work).join("secours");
        fs::write(&path, b"ancien").unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o644)).unwrap();
        keep_recovery(&work, b"nouveau").unwrap();
        let mode = fs::metadata(&path).unwrap().permissions().mode();
        assert_eq!(mode & 0o077, 0, "{mode:o}");
        assert_eq!(fs::read(&path).unwrap(), b"nouveau");
    }
}
