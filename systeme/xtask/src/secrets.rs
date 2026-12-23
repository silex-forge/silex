//! Secrets d'essai du chiffrement : la phrase que les scénarios tapent
//! pour protéger, puis ouvrir, le volume d'une image de disque d'essai.
//!
//! Tirée à la première construction dans `target/silex/cles-essai/`,
//! jamais commitée, jamais réelle : elle ne protège qu'un fichier d'image
//! que QEMU sert, jamais une partition d'un vrai disque. La clé USB
//! publiée ne doit en porter aucun octet ([`search`], vérifié par
//! `cargo xtask cle` avant toute écriture ; un arbre sans aucune trace
//! d'essai n'a rien à chercher, [`traces`]).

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
fn drawn(work: &Path) -> Result<Vec<Vec<u8>>, String> {
    let missing = |what: &str| {
        format!(
            "{what} d'essai absente ou abîmée dans {}",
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
    non_empty(vec![
        utf16(&phrase),
        utf16(&text),
        phrase,
        text,
        raw.to_vec(),
    ])
}

/// Les formes cherchées, aucune vide : une forme de longueur nulle
/// ferait paniquer `windows(0)` et serait « trouvée » dans tout fichier.
/// Une liste vide ne chercherait rien : refusée aussi.
fn non_empty(forms: Vec<Vec<u8>>) -> Result<Vec<Vec<u8>>, String> {
    if forms.is_empty() || forms.iter().any(Vec::is_empty) {
        return Err("secret d'essai de longueur nulle : contrôle impossible".to_string());
    }
    Ok(forms)
}

/// Les traces, dans `work`, d'un usage des secrets d'essai : ce qui existe
/// réellement, pas une supposition. Les secrets n'entrent que dans des
/// images de disque : celles que fait `disque::make` (`disque/*.img`, et
/// `test-disque/*.img` pour l'essai de l'hôte), dont `chiffre.img` est
/// chiffrée sous la phrase et dont la clé de secours est gardée, et la
/// copie que chaque scénario reçoit (`scenarios/<nom>/disque.img`), que
/// l'activation chiffre sous la phrase. S'y ajoute le dossier des secrets
/// lui-même, s'il a la moindre entrée. L'ESP (`esp*/`) et la clé (`cle*/`)
/// ne sont pas des traces : leur `boot.img` est l'image de démarrage,
/// construite sans jamais lire ce dossier. Un arbre neuf, ou celui de
/// `outils/cle-recente.sh`, n'en a aucune.
#[must_use]
pub fn traces(work: &Path) -> Vec<PathBuf> {
    let images_in = |folder: &Path| -> Vec<PathBuf> {
        let mut found: Vec<PathBuf> = fs::read_dir(folder)
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.is_file() && p.extension().is_some_and(|e| e == "img"))
            .collect();
        found.sort();
        found
    };
    let mut found = Vec::new();
    let mut secrets: Vec<PathBuf> = fs::read_dir(dir(work))
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .collect();
    secrets.sort();
    found.extend(secrets);
    found.extend(images_in(&work.join("disque")));
    found.extend(images_in(&work.join("test-disque")));
    let mut scenarios: Vec<PathBuf> = fs::read_dir(work.join("scenarios"))
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_dir())
        .collect();
    scenarios.sort();
    for scenario in scenarios {
        found.extend(images_in(&scenario));
    }
    found
}

/// Ce que la recherche des secrets d'essai a trouvé dans un lot.
#[derive(Debug, PartialEq, Eq)]
pub enum Search<'a> {
    /// (a) Aucun secret tiré, aucune trace ([`traces`]) : rien ne peut
    /// fuir, rien à chercher.
    NothingDrawn,
    /// (b) Les secrets sont là, et aucun fichier du lot n'en porte.
    Clean,
    /// (b) Ce fichier du lot porte un secret d'essai.
    Carrier(&'a str),
}

/// Cherche les secrets d'essai tirés dans `work` dans `lot` (chemin,
/// contenu), sous leurs cinq formes ([`drawn`]).
///
/// # Errors
/// (c) Une trace existe ([`traces`]) mais la phrase ou la clé de secours
/// manque ou est abîmée (après un `cargo clean` partiel, par exemple) : le
/// contrôle ne passe pas à vide. Le message nomme les traces.
pub fn search<'a>(work: &Path, lot: &'a [(String, Vec<u8>)]) -> Result<Search<'a>, String> {
    let found = traces(work);
    if found.is_empty() {
        return Ok(Search::NothingDrawn);
    }
    let secrets = drawn(work).map_err(|why| {
        let names: Vec<String> = found.iter().map(|p| p.display().to_string()).collect();
        format!(
            "{why}, alors que cet arbre porte des traces d'essai du chiffrement ({}) : \
             relancez les scénarios du chiffrement (cargo xtask test chiffre) ou retirez \
             ces traces ; le contrôle de la clé ne passe pas à vide",
            names.join(", ")
        )
    })?;
    Ok(lot
        .iter()
        .find(|(_, bytes)| {
            secrets
                .iter()
                .any(|s| bytes.windows(s.len()).any(|w| w == s.as_slice()))
        })
        .map_or(Search::Clean, |(path, _)| Search::Carrier(path.as_str())))
}

/// Variable qui donne au contrôle de la clé le mot de passe Wi-Fi d'essai,
/// pour le chercher ; absente, il n'est pas cherché (une clé publique n'en
/// a pas besoin : l'image ne porte un réseau enregistré que si
/// `SILEX_WIFI_RESEAU` est défini, et `ssid=` est toujours cherché).
pub const WIFI_SECRET_VAR: &str = "SILEX_SECRET_WIFI";

/// Le premier fichier de `lot` qui porte un réseau enregistré (`ssid=`)
/// ou, s'il est donné et non vide, le mot de passe Wi-Fi d'essai.
#[must_use]
pub fn wifi_carrier<'a>(lot: &'a [(String, Vec<u8>)], secret: Option<&[u8]>) -> Option<&'a str> {
    let mut needles: Vec<&[u8]> = vec![b"ssid="];
    if let Some(secret) = secret.filter(|s| !s.is_empty()) {
        needles.push(secret);
    }
    lot.iter()
        .find(|(_, bytes)| {
            needles
                .iter()
                .any(|n| bytes.windows(n.len()).any(|w| w == *n))
        })
        .map(|(path, _)| path.as_str())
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

    /// Cas (b) : les secrets sont là. Un lot qui porte la phrase ou la clé
    /// de secours, en texte, brute (32 octets) ou en UTF-16, est refusé,
    /// avec le chemin ; un lot propre passe.
    #[test]
    fn a_lot_carrying_a_test_secret_is_named() {
        let work = scratch("secrets-lot");
        let lot = vec![("EFI/a.bin".to_string(), b"rien".to_vec())];
        let text = phrase(&work).unwrap();
        let key = ardoise_proto::recovery_text(&[0xA7; 32]);
        keep_recovery(&work, &key).unwrap();
        assert_eq!(search(&work, &lot), Ok(Search::Clean));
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
                search(&work, &lot),
                Ok(Search::Carrier(format!("EFI/{name}").as_str())),
                "{name}"
            );
        }
    }

    /// Cas (a) : un arbre où rien n'a été tiré ni chiffré (arbre neuf,
    /// procédure de publication, `outils/cle-recente.sh`) : rien ne peut
    /// fuir, la clé se fait. L'ESP construite (`esp/silex/boot.img`) et la
    /// clé elle-même ne sont pas des traces : elles ne portent jamais de
    /// secret d'essai.
    #[test]
    fn a_tree_without_any_test_secret_or_image_has_nothing_to_search() {
        let work = scratch("secrets-arbre-neuf");
        let lot = vec![("EFI/a.bin".to_string(), b"rien".to_vec())];
        assert_eq!(search(&work, &lot), Ok(Search::NothingDrawn));
        fs::create_dir_all(work.join("esp/silex")).unwrap();
        fs::write(work.join("esp/silex/boot.img"), b"image").unwrap();
        fs::create_dir_all(work.join("cle/silex")).unwrap();
        fs::write(work.join("cle/silex/boot.img"), b"image").unwrap();
        fs::create_dir_all(work.join("scenarios/bureau-1360x768")).unwrap();
        fs::write(work.join("scenarios/bureau-1360x768/serial.log"), b"").unwrap();
        assert_eq!(traces(&work), Vec::<PathBuf>::new());
        assert_eq!(search(&work, &lot), Ok(Search::NothingDrawn));
    }

    /// Cas (c) : une image de disque d'essai (faite par `disque::make`, ou
    /// la copie d'un scénario, que l'activation a pu chiffrer sous la
    /// phrase) ou un dossier des secrets existe, mais les secrets manquent
    /// ou sont abîmés : refusé, la trace nommée (relecture de Silex
    /// 0.45.0, m5 : le contrôle ne passe pas à vide).
    #[test]
    fn a_trace_without_its_secrets_is_refused() {
        let lot = vec![("EFI/a.bin".to_string(), b"rien".to_vec())];
        for (name, trace) in [
            ("secrets-trace-disque", "disque/chiffre.img"),
            ("secrets-trace-essai", "test-disque/chiffre.img"),
            (
                "secrets-trace-scenario",
                "scenarios/chiffre-1360x768-nvme/disque.img",
            ),
            ("secrets-trace-dossier", "cles-essai/vide"),
        ] {
            let work = scratch(name);
            let path = work.join(trace);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(&path, b"image").unwrap();
            assert_eq!(traces(&work), vec![path.clone()], "{trace}");
            let err = search(&work, &lot).unwrap_err();
            assert!(err.contains(trace), "{err}");
        }
        // Phrase seule, ou clé de secours abîmée : refusé aussi.
        let work = scratch("secrets-trace-phrase");
        phrase(&work).unwrap();
        assert!(search(&work, &lot).is_err(), "sans clé de secours");
        fs::write(dir(&work).join("secours"), b"abime").unwrap();
        assert!(search(&work, &lot).is_err(), "clé de secours abîmée");
    }

    /// Une forme de longueur nulle ne passe jamais à la recherche (où
    /// `windows(0)` paniquerait, et où elle serait « trouvée » partout) :
    /// refusée par `drawn`.
    #[test]
    fn an_empty_secret_form_is_refused() {
        assert!(non_empty(vec![b"abc".to_vec(), Vec::new()]).is_err());
        assert_eq!(non_empty(vec![b"abc".to_vec()]), Ok(vec![b"abc".to_vec()]));
        assert!(non_empty(Vec::new()).is_err());
    }

    /// Le mot de passe Wi-Fi d'essai n'est cherché que s'il est donné (par
    /// l'environnement) ; `ssid=` (un réseau enregistré) l'est toujours.
    /// La valeur d'essai ici n'est pas le vrai mot de passe.
    #[test]
    fn the_wifi_secret_is_searched_when_known_and_ssid_always() {
        let clean = vec![("EFI/a.bin".to_string(), b"rien".to_vec())];
        assert_eq!(wifi_carrier(&clean, None), None);
        assert_eq!(wifi_carrier(&clean, Some(b"faux-secret-d-essai")), None);
        let saved = vec![("silex/boot.img".to_string(), b"..ssid=Maison..".to_vec())];
        assert_eq!(wifi_carrier(&saved, None), Some("silex/boot.img"));
        let typed = vec![(
            "silex/boot.img".to_string(),
            b"xfaux-secret-d-essaix".to_vec(),
        )];
        assert_eq!(wifi_carrier(&typed, None), None);
        assert_eq!(
            wifi_carrier(&typed, Some(b"faux-secret-d-essai")),
            Some("silex/boot.img")
        );
        // Un secret vide ne cherche rien (il serait partout).
        assert_eq!(wifi_carrier(&typed, Some(b"")), None);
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
