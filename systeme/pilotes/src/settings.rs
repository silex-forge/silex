//! Les réglages de Silex, sans matériel :
//!
//! - [`settings_service`] : le magasin de `jaspe-reglages` que sert le
//!   service `reglagesd`, avec ses accords ;
//! - [`FileBackend`] : un fichier entier sur un volume d'Ardoise, derrière
//!   le trait [`Files`] du bureau ; le fichier des réglages
//!   ([`SETTINGS_FILE`]) et celui des réseaux enregistrés du service
//!   `reseau` ;
//! - [`keeping_line`] : ce que `reglagesd` écrit au journal de l'endroit
//!   où il garde les réglages ;
//! - [`about_lines`] : ce qu'« À propos » de Réglages montre.

use alloc::boxed::Box;
use alloc::format;
use alloc::rc::Rc;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use core::cell::RefCell;

use jaspe_bureau::{Files, FilesError};
use jaspe_reglages::file::MAX_FILE;
use jaspe_reglages::silex::{DESKTOP, SCHEMAS, SETTINGS_APP};
use jaspe_reglages::{Access, Backend, BackendError, Keeping, Service, Store};

/// Nom du fichier des réglages, à la racine que le service de fichiers
/// donne à son client (pour `reglagesd`, son dossier privé).
pub const SETTINGS_FILE: &str = ".reglages";

/// Le service des réglages : le magasin des schémas de Silex, où
/// Réglages (dans le processus du bureau) écrit les clés du bureau ; le
/// fichier sur `backend` s'il y en a un, en mémoire seulement sinon.
///
/// # Errors
/// `None` si les schémas de Silex sont refusés (les essais le
/// vérifient : jamais).
#[must_use]
pub fn settings_service(backend: Option<Box<dyn Backend>>) -> Option<Service> {
    let mut store = Store::new(&SCHEMAS).ok()?;
    store.grant(SETTINGS_APP, DESKTOP, Access::Write).ok()?;
    Some(Service::new(store, backend))
}

/// La ligne du journal qui dit où sont gardés les réglages.
#[must_use]
pub const fn keeping_line(keeping: Keeping) -> &'static [u8] {
    match keeping {
        Keeping::Disk => b"settings kept on the test partition",
        Keeping::Memory => b"settings kept in memory, lost at shutdown",
        Keeping::DiskFailed => b"settings in memory, the volume refused them",
    }
}

/// Un fichier entier sur un service de fichiers : relu en entier, remplacé
/// d'un coup (et validé) à chaque écriture.
pub struct FileBackend {
    files: Rc<RefCell<dyn Files>>,
    name: &'static str,
}

impl FileBackend {
    /// Le fichier `name`, à la racine que `files` donne.
    pub fn new(files: Rc<RefCell<dyn Files>>, name: &'static str) -> Self {
        Self { files, name }
    }
}

impl Backend for FileBackend {
    fn load(&mut self) -> Result<Option<Vec<u8>>, BackendError> {
        // Un octet de plus que la borne : un fichier trop grand se voit,
        // et le magasin l'ignore en entier.
        let mut out = vec![0u8; MAX_FILE.saturating_add(1)];
        let mut len = 0usize;
        while let Some(rest) = out.get_mut(len..).filter(|r| !r.is_empty()) {
            match self.files.borrow_mut().read(self.name, len as u64, rest) {
                Ok(0) => break,
                Ok(n) => len = len.saturating_add(n),
                Err(FilesError::NotFound) if len == 0 => return Ok(None),
                Err(_) => return Err(BackendError),
            }
        }
        out.truncate(len);
        Ok(Some(out))
    }

    fn save(&mut self, bytes: &[u8]) -> Result<(), BackendError> {
        self.files
            .borrow_mut()
            .write(self.name, bytes)
            .map_err(|_| BackendError)
    }
}

/// Ce qu'« À propos » de Réglages montre : Silex à la version `silex`,
/// puis chaque dépendance du manifeste (`dependances.toml`, tables
/// `[[dependance]]` : `nom`, `sha`, `version`), dans son ordre, à sa version
/// et aux sept premiers caractères de sa révision. Une table à qui il
/// manque l'un des trois, ou à la révision de moins de sept caractères,
/// est ignorée.
#[must_use]
pub fn about_lines(manifest: &str, silex: &str) -> Vec<(String, String)> {
    let mut lines = vec![(String::from("Silex"), String::from(silex))];
    let value = |line: &str, key: &str| -> Option<String> {
        let rest = line.strip_prefix(key)?.trim_start().strip_prefix('=')?;
        Some(String::from(
            rest.trim().strip_prefix('"')?.strip_suffix('"')?,
        ))
    };
    let mut push = |entry: &mut [Option<String>; 3]| {
        if let [Some(name), Some(revision), Some(version)] = entry.clone()
            && revision.len() >= 7
            && !name.is_empty()
        {
            let mut chars = name.chars();
            let title: String = chars
                .next()
                .map(|c| c.to_uppercase().chain(chars).collect())
                .unwrap_or_default();
            let short = revision.get(..7).unwrap_or(&revision);
            lines.push((title, format!("{version} ({short})")));
        }
        *entry = [None, None, None];
    };
    let mut entry: [Option<String>; 3] = [None, None, None];
    let mut open = false;
    for line in manifest.lines().map(str::trim) {
        if line == "[[dependance]]" {
            if open {
                push(&mut entry);
            }
            open = true;
        } else if open {
            for (slot, key) in entry.iter_mut().zip(["nom", "sha", "version"]) {
                if let Some(found) = value(line, key) {
                    *slot = Some(found);
                }
            }
        }
    }
    if open {
        push(&mut entry);
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;
    use jaspe_bureau::fake::MemoryFiles;
    use jaspe_reglages::silex::{SCHEME, THEME};
    use jaspe_reglages::{Client, Local, Settings, Value};

    /// « À propos » : Silex, puis chaque brique épinglée.
    #[test]
    fn about_lists_silex_then_each_pinned_brick() {
        let pins = "# Dépendances de l'assemblage\nformat = 1\n\n\
                    [[dependance]]\nnom = \"ardoise\"\n\
                    sha = \"3495d31b9df3abec10b3fa28e8bfbcc249c31925\"\nversion = \"0.15.0\"\n\
                    # publication : étiquette `v0.15.0`\nchemins = [\"outils/freres.sh\"]\n\n\
                    [[dependance]]\nnom = \"gres\"\n\
                    sha = \"08ffe05c9927b78773f85591823fa65402fb5914\"\nversion = \"0.4.1\"\n\n\
                    [[dependance]]\nnom = \"cassé\"\nsha = \"abc\"\n";
        assert_eq!(
            about_lines(pins, "0.29.0"),
            [
                (String::from("Silex"), String::from("0.29.0")),
                (String::from("Ardoise"), String::from("0.15.0 (3495d31)")),
                (String::from("Gres"), String::from("0.4.1 (08ffe05)")),
            ]
        );
        let real = about_lines(include_str!("../../../dependances.toml"), "x");
        assert_eq!(real.len(), 9, "{real:?}");
        assert!(real.iter().all(|(_, v)| !v.contains('·')), "{real:?}");
    }

    type Shared = Rc<RefCell<MemoryFiles>>;

    fn on(files: &Shared) -> Option<Box<dyn Backend>> {
        let files: Rc<RefCell<dyn Files>> = files.clone();
        Some(Box::new(FileBackend::new(files, SETTINGS_FILE)))
    }

    /// Le bureau, client du service : Réglages écrit sous son identité.
    fn desk(service: Service) -> impl Settings {
        Client::new(Local::new(Rc::new(RefCell::new(service)), DESKTOP))
    }

    /// Le fichier n'existe pas encore : réglages du schéma, gardés sur le
    /// disque ; un changement l'écrit, un service neuf le relit.
    #[test]
    fn settings_are_written_to_the_volume_and_read_back() {
        let files = Shared::default();
        let mut first = desk(settings_service(on(&files)).unwrap());
        assert_eq!(first.keeping(), Ok(Keeping::Disk));
        first.set(THEME, &Value::Choice("clair".into())).unwrap();
        first.set(SCHEME, &Value::Choice("onyx".into())).unwrap();
        let mut again = desk(settings_service(on(&files)).unwrap());
        assert_eq!(again.get(THEME), Ok(Value::Choice("clair".into())));
        assert_eq!(again.get(SCHEME), Ok(Value::Choice("onyx".into())));
    }

    /// Sans volume, en mémoire ; le journal le dit, comme chaque cas.
    #[test]
    fn without_a_volume_settings_stay_in_memory_and_say_it() {
        let mut memory = desk(settings_service(None).unwrap());
        assert_eq!(memory.keeping(), Ok(Keeping::Memory));
        assert_eq!(
            keeping_line(Keeping::Memory),
            b"settings kept in memory, lost at shutdown"
        );
        assert_eq!(
            keeping_line(Keeping::Disk),
            b"settings kept on the test partition"
        );
        assert_ne!(
            keeping_line(Keeping::DiskFailed),
            keeping_line(Keeping::Memory)
        );
    }

    /// Un fichier plus grand que la borne est lu jusqu'à elle plus un
    /// octet, et le magasin l'ignore : les valeurs du schéma restent.
    #[test]
    fn a_file_too_big_is_ignored() {
        let files = Shared::default();
        let mut big = b"# reglages 1\nbureau.theme=clair\n".to_vec();
        big.resize(MAX_FILE + 10, b'\n');
        files.borrow_mut().write(SETTINGS_FILE, &big).unwrap();
        let mut desk = desk(settings_service(on(&files)).unwrap());
        assert_eq!(desk.get(THEME), Ok(Value::Choice("sombre".into())));
    }

    /// Un fichier qui ne se lit pas n'est jamais écrasé : en mémoire, dit.
    #[test]
    fn an_unreadable_volume_is_not_overwritten() {
        struct Broken;
        impl Backend for Broken {
            fn load(&mut self) -> Result<Option<Vec<u8>>, BackendError> {
                Err(BackendError)
            }
            fn save(&mut self, _: &[u8]) -> Result<(), BackendError> {
                panic!("un volume illisible a été écrit");
            }
        }
        let mut desk = desk(settings_service(Some(Box::new(Broken))).unwrap());
        assert_eq!(desk.keeping(), Ok(Keeping::DiskFailed));
        desk.set(THEME, &Value::Choice("clair".into())).unwrap();
    }
}
