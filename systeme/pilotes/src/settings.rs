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

use jaspe_bureau::{Files, FilesError, KeyState, KeysError};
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

/// `reglagesd` garde-t-il ses réglages dans le fichier du volume, d'après
/// ce que répond le service de fichiers au démarrage ? Oui s'il sert son
/// volume, et aussi s'il est fermé (ou son état des clés illisible) : le
/// fichier ne se lit pas encore, il sera relu quand le bureau aura ouvert
/// le volume (`Reload`), jamais écrasé d'ici là. Non s'il se tait : en
/// mémoire seulement.
#[must_use]
pub const fn keeps_file(probe: crate::files::Probe) -> bool {
    use crate::files::Probe;
    match probe {
        Probe::Answers | Probe::Locked | Probe::KeysUnread => true,
        Probe::Silent => false,
    }
}

/// Le volume s'est fermé (« Verrouiller maintenant ») : `reglagesd`
/// oublie ce qu'il en a lu. Chaque clé revient à sa valeur du schéma (les
/// abonnés l'apprennent, leurs abonnements sont gardés), le fichier n'est
/// pas touché, et le service attend de nouveau le disque : la relecture
/// qui suit le déverrouillage le relit. `probe` est un accès neuf au même
/// fichier ; s'il se lit, le volume est ouvert et rien ne change. Rend
/// `true` quand les réglages ont été oubliés. Les valeurs d'avant sont
/// rendues à l'allocateur, pas mises à zéro : ce ne sont pas des secrets,
/// et le magasin de Jaspe n'offre pas d'effacement.
pub fn forget_when_closed(service: &mut Service, mut probe: Box<dyn Backend>) -> bool {
    if service.keeping() != Keeping::Disk || probe.load().is_ok() {
        return false;
    }
    let Ok(blank) = Store::new(&SCHEMAS) else {
        return false;
    };
    let mut store = core::mem::replace(service.store_mut(), blank);
    for schema in SCHEMAS {
        for def in schema.keys {
            let _ = store.reset(schema.owner, def.id);
        }
    }
    *service = Service::new(store, Some(probe));
    true
}

/// La ligne du journal quand les réglages sont oubliés.
pub const FORGOTTEN_LINE: &[u8] =
    b"settings forgotten, the volume locked: schema values until it opens again";

/// Tours du fil des clés pendant lesquels l'avis de verrouillage à
/// `reglagesd` est retenté, s'il ne répond pas, avant d'être abandonné.
pub const LOCK_TELL_TRIES: u32 = 10;

/// Ce qu'a donné la demande d'oubli à `reglagesd`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ask {
    /// Il a relu, donc oublié.
    Forgotten,
    /// Il n'a pas répondu.
    NoAnswer,
    /// Aucun service de réglages à prévenir.
    NoService,
}

/// Ce que l'avis de verrouillage a fini par donner, à dire au journal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LockTold {
    /// `reglagesd` a oublié le volume.
    Forgotten,
    /// Personne à prévenir.
    NoService,
    /// Retenté [`LOCK_TELL_TRIES`] tours en vain.
    GaveUp,
}

/// L'avis de verrouillage dû à `reglagesd`, d'après l'état que lit le fil des
/// clés : c'est lui qui le donne, sans rien demander au bureau, que la carte
/// graphique peut retenir.
#[derive(Debug, Default)]
pub struct LockNotice {
    /// Le volume a pu être lu depuis le dernier avis.
    open: bool,
    owed: bool,
    tries: u32,
}

impl LockNotice {
    /// Un tour, l'état venant d'être lu : `ask` si un avis est dû et que rien
    /// n'attend le fil (`waiting`), une phrase passe d'abord ; rien à dire tant
    /// qu'il n'a pas abouti.
    pub fn turn(
        &mut self,
        state: Result<KeyState, KeysError>,
        waiting: bool,
        ask: impl FnOnce() -> Ask,
    ) -> Option<LockTold> {
        match state {
            // Rouvert, les réglages sont relus : plus rien à oublier.
            Ok(KeyState::Clear | KeyState::Unlocked) => {
                *self = Self {
                    open: true,
                    ..Self::default()
                };
            }
            Ok(KeyState::Locked) => self.owed |= core::mem::take(&mut self.open),
            Err(_) => {}
        }
        if !self.owed || waiting {
            return None;
        }
        let told = match ask() {
            Ask::Forgotten => LockTold::Forgotten,
            Ask::NoService => LockTold::NoService,
            Ask::NoAnswer => {
                self.tries = self.tries.saturating_add(1);
                if self.tries < LOCK_TELL_TRIES {
                    return None;
                }
                LockTold::GaveUp
            }
        };
        *self = Self::default();
        Some(told)
    }
}

/// La ligne du journal quand l'endroit change après une demande (la
/// relecture qui suit le déverrouillage) ; `None` s'il ne change pas.
#[must_use]
pub const fn keeping_change(before: Keeping, after: Keeping) -> Option<&'static [u8]> {
    match (before, after) {
        (Keeping::Disk, Keeping::Disk)
        | (Keeping::Memory, Keeping::Memory)
        | (Keeping::DiskFailed, Keeping::DiskFailed) => None,
        (_, Keeping::Disk) => {
            Some(b"settings read again once the volume opened, kept on the test partition")
        }
        (_, other) => Some(keeping_line(other)),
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
            let title: String = if name == "gres" {
                // Le nom du dépôt n'a pas d'accent, celui du projet si.
                String::from("Grès")
            } else {
                chars
                    .next()
                    .map(|c| c.to_uppercase().chain(chars).collect())
                    .unwrap_or_default()
            };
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
    use jaspe_reglages::silex::{
        DOUBLE_CLICK, LEFT_HANDED, LEVEL, POINTER_ACCELERATION, POINTER_SPEED, SCALE, SCHEME,
        SCROLL_DIRECTION, SCROLL_LINES, TERMINAL_BLINK, TERMINAL_COLORS, TERMINAL_CURSOR,
        TERMINAL_FOLLOW_KEYS, TERMINAL_FOLLOW_OUTPUT, TERMINAL_HISTORY, TERMINAL_SIZE, THEME,
    };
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
                (String::from("Grès"), String::from("0.4.1 (08ffe05)")),
            ]
        );
        let real = about_lines(include_str!("../../../dependances.toml"), "x");
        assert_eq!(real.len(), 11, "{real:?}");
        // Jaspe reconnaît sa ligne à ce nom exact, et n'ajoute pas la sienne.
        assert!(real.iter().any(|(name, _)| name == "Jaspe"));
        // Silex en tête, et chaque nom une seule fois.
        assert_eq!(real[0], (String::from("Silex"), String::from("x")));
        for (at, (name, _)) in real.iter().enumerate() {
            assert!(
                real[..at].iter().all(|(n, _)| n != name),
                "{name} deux fois"
            );
        }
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

    /// Réglages de la souris et du Terminal, niveau, échelle gardée : valeurs de départ
    /// sans fichier, puis écrits et relus par un service neuf.
    #[test]
    fn desktop_settings_survive_a_restart() {
        let choice = |v: &str| Value::Choice(v.into());
        let keys = [
            (POINTER_SPEED, Value::Int(100), Value::Int(125)),
            (POINTER_ACCELERATION, Value::Bool(false), Value::Bool(true)),
            (SCROLL_DIRECTION, choice("classique"), choice("naturel")),
            (SCROLL_LINES, Value::Int(3), Value::Int(7)),
            (LEFT_HANDED, Value::Bool(false), Value::Bool(true)),
            (DOUBLE_CLICK, choice("libre"), choice("long")),
            (SCALE, choice("auto"), choice("2")),
            (LEVEL, choice("novice"), choice("expert")),
            (TERMINAL_SIZE, Value::Int(13), Value::Int(24)),
            (TERMINAL_COLORS, choice("bureau"), choice("clair")),
            (TERMINAL_CURSOR, choice("pave"), choice("trait")),
            (TERMINAL_BLINK, Value::Bool(false), Value::Bool(true)),
            (TERMINAL_HISTORY, choice("2000"), choice("500")),
            (
                TERMINAL_FOLLOW_OUTPUT,
                Value::Bool(false),
                Value::Bool(true),
            ),
            (TERMINAL_FOLLOW_KEYS, Value::Bool(true), Value::Bool(false)),
        ];
        let files = Shared::default();
        let mut first = desk(settings_service(on(&files)).unwrap());
        for (key, start, new) in &keys {
            assert_eq!(first.get(key).as_ref(), Ok(start), "{key}");
            first.set(key, new).unwrap();
        }
        let mut again = desk(settings_service(on(&files)).unwrap());
        for (key, _, new) in &keys {
            assert_eq!(again.get(key).as_ref(), Ok(new), "{key}");
        }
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

    /// Un volume fermé : chaque accès répond `Locked` tant que `locked`.
    struct Closed {
        files: Shared,
        locked: Rc<core::cell::Cell<bool>>,
    }

    impl Closed {
        fn open(&self) -> Result<core::cell::RefMut<'_, MemoryFiles>, FilesError> {
            if self.locked.get() {
                Err(FilesError::Locked)
            } else {
                Ok(self.files.borrow_mut())
            }
        }
    }

    impl Files for Closed {
        fn list(
            &mut self,
            dir: &str,
            entry: &mut dyn FnMut(&str, jaspe_bureau::Meta) -> bool,
        ) -> Result<(), FilesError> {
            self.open()?.list(dir, entry)
        }
        fn stat(&mut self, path: &str) -> Result<jaspe_bureau::Meta, FilesError> {
            self.open()?.stat(path)
        }
        fn read(&mut self, path: &str, offset: u64, out: &mut [u8]) -> Result<usize, FilesError> {
            self.open()?.read(path, offset, out)
        }
        fn write(&mut self, path: &str, data: &[u8]) -> Result<(), FilesError> {
            self.open()?.write(path, data)
        }
        fn create_file(&mut self, path: &str) -> Result<(), FilesError> {
            self.open()?.create_file(path)
        }
        fn create_dir(&mut self, path: &str) -> Result<(), FilesError> {
            self.open()?.create_dir(path)
        }
        fn rename(&mut self, from: &str, to: &str) -> Result<(), FilesError> {
            self.open()?.rename(from, to)
        }
        fn remove(&mut self, path: &str) -> Result<(), FilesError> {
            self.open()?.remove(path)
        }
    }

    /// `reglagesd` démarre devant un volume fermé : réglages en mémoire, le
    /// fichier n'est ni lu ni écrasé. Le volume ouvert, la relecture
    /// (`Reload`, envoyée par le bureau après le déverrouillage) prend le
    /// fichier, garde ce qui a été réglé entre-temps, l'écrit, et le journal
    /// dit le changement d'endroit (une seule fois).
    #[test]
    fn a_locked_volume_is_read_again_once_it_opens() {
        let files = Shared::default();
        files
            .borrow_mut()
            .write(SETTINGS_FILE, b"# reglages 1\nbureau.theme=clair\n")
            .unwrap();
        let locked = Rc::new(core::cell::Cell::new(true));
        let closed: Rc<RefCell<dyn Files>> = Rc::new(RefCell::new(Closed {
            files: Rc::clone(&files),
            locked: Rc::clone(&locked),
        }));
        let backend = Box::new(FileBackend::new(closed, SETTINGS_FILE)) as Box<dyn Backend>;
        let service = Rc::new(RefCell::new(settings_service(Some(backend)).unwrap()));
        let mut desk = Client::new(Local::new(Rc::clone(&service), DESKTOP));
        let before = desk.keeping().unwrap();
        assert_eq!(before, Keeping::DiskFailed);
        assert_eq!(keeping_change(before, before), None);
        desk.set(SCHEME, &Value::Choice("onyx".into())).unwrap();
        // Toujours fermé : rien ne change.
        assert_eq!(desk.reload(), Ok(Keeping::DiskFailed));
        locked.set(false);
        let after = desk.reload().unwrap();
        assert_eq!(after, Keeping::Disk);
        assert_eq!(
            keeping_change(before, after),
            Some(
                b"settings read again once the volume opened, kept on the test partition"
                    .as_slice()
            )
        );
        assert_eq!(desk.get(THEME), Ok(Value::Choice("clair".into())));
        assert_eq!(desk.get(SCHEME), Ok(Value::Choice("onyx".into())));
        let mut again = desk_on(&files);
        assert_eq!(again.get(THEME), Ok(Value::Choice("clair".into())));
        assert_eq!(again.get(SCHEME), Ok(Value::Choice("onyx".into())));
    }

    /// L'avis à `reglagesd` suit l'état que lit le fil des clés : dû dès qu'un
    /// volume lu ouvert est lu fermé, une fois ; gardé tant que l'oubli n'est
    /// pas fait, abandonné et dit après [`LOCK_TELL_TRIES`] essais.
    #[test]
    fn the_lock_notice_is_kept_until_the_settings_are_forgotten() {
        let (open, closed) = (Ok(KeyState::Unlocked), Ok(KeyState::Locked));
        let mut notice = LockNotice::default();
        let never = || panic!("rien à dire");
        assert_eq!(notice.turn(closed, false, never), None, "jamais vu ouvert");
        assert_eq!(notice.turn(open, false, never), None);
        let down = Err(KeysError::Unavailable);
        assert_eq!(notice.turn(down, false, never), None, "rien de constaté");
        assert_eq!(notice.turn(closed, false, || Ask::NoAnswer), None);
        assert_eq!(
            notice.turn(closed, false, || Ask::Forgotten),
            Some(LockTold::Forgotten)
        );
        assert_eq!(notice.turn(closed, false, never), None, "une seule fois");
        assert_eq!(notice.turn(Ok(KeyState::Clear), false, never), None);
        assert_eq!(
            notice.turn(closed, false, || Ask::NoService),
            Some(LockTold::NoService)
        );
        // Le compte repart de zéro à chaque avis.
        assert_eq!(notice.turn(open, false, never), None);
        for _ in 1..LOCK_TELL_TRIES {
            assert_eq!(notice.turn(closed, false, || Ask::NoAnswer), None);
        }
        assert_eq!(
            notice.turn(closed, false, || Ask::NoAnswer),
            Some(LockTold::GaveUp)
        );
        // Rouvert avant l'avis : les réglages sont relus, rien à oublier.
        assert_eq!(notice.turn(open, false, never), None);
        assert_eq!(notice.turn(closed, false, || Ask::NoAnswer), None);
        assert_eq!(notice.turn(open, false, never), None);
    }

    /// Une phrase ou un verrouillage attend le fil des clés : `reglagesd` n'est
    /// pas appelé d'abord. L'avis reste dû, sans compter pour un essai.
    #[test]
    fn the_lock_notice_never_goes_before_what_waits() {
        let (open, closed) = (Ok(KeyState::Unlocked), Ok(KeyState::Locked));
        let mut notice = LockNotice::default();
        let never = || panic!("une demande attend");
        assert_eq!(notice.turn(open, true, never), None);
        for _ in 0..2 * LOCK_TELL_TRIES {
            assert_eq!(notice.turn(closed, true, never), None);
        }
        assert_eq!(notice.turn(closed, false, || Ask::NoAnswer), None);
        assert_eq!(notice.turn(closed, true, never), None);
        assert_eq!(
            notice.turn(closed, false, || Ask::Forgotten),
            Some(LockTold::Forgotten)
        );
    }

    /// Verrouillé à la demande : `reglagesd` oublie ce qu'il a lu du
    /// volume (valeurs du schéma, abonnements gardés), sans toucher au
    /// fichier, puis le relit à la réouverture. Volume ouvert : rien.
    #[test]
    fn a_volume_locked_on_demand_makes_the_settings_forgotten_until_it_opens() {
        let files = Shared::default();
        let locked = Rc::new(core::cell::Cell::new(false));
        let closed = || -> Box<dyn Backend> {
            let files: Rc<RefCell<dyn Files>> = Rc::new(RefCell::new(Closed {
                files: Rc::clone(&files),
                locked: Rc::clone(&locked),
            }));
            Box::new(FileBackend::new(files, SETTINGS_FILE))
        };
        let service = Rc::new(RefCell::new(settings_service(Some(closed())).unwrap()));
        let mut desk = Client::new(Local::new(Rc::clone(&service), DESKTOP));
        desk.set(THEME, &Value::Choice("clair".into())).unwrap();
        desk.set(SCHEME, &Value::Choice("onyx".into())).unwrap();
        let content = || {
            let shared: Rc<RefCell<dyn Files>> = files.clone();
            FileBackend::new(shared, SETTINGS_FILE).load().unwrap()
        };
        let written = content();
        assert!(written.is_some());
        let id = service
            .borrow_mut()
            .store_mut()
            .subscribe(DESKTOP, "bureau")
            .unwrap();
        // Ouvert : rien n'est oublié.
        assert!(!forget_when_closed(&mut service.borrow_mut(), closed()));
        assert_eq!(desk.get(THEME), Ok(Value::Choice("clair".into())));
        // Fermé : les valeurs du schéma, le fichier intact.
        locked.set(true);
        assert!(forget_when_closed(&mut service.borrow_mut(), closed()));
        let blank = Client::new(Local::new(
            Rc::new(RefCell::new(settings_service(None).unwrap())),
            DESKTOP,
        ))
        .get(THEME);
        assert_eq!(desk.get(THEME), blank);
        assert_ne!(desk.get(SCHEME), Ok(Value::Choice("onyx".into())));
        assert_eq!(desk.keeping(), Ok(Keeping::DiskFailed));
        assert!(service.borrow().store().subscribed(DESKTOP, id));
        // Déjà oublié : rien de plus.
        assert!(!forget_when_closed(&mut service.borrow_mut(), closed()));
        locked.set(false);
        assert_eq!(content(), written);
        // Rouvert : relu.
        assert_eq!(desk.reload(), Ok(Keeping::Disk));
        assert_eq!(desk.get(THEME), Ok(Value::Choice("clair".into())));
        assert_eq!(desk.get(SCHEME), Ok(Value::Choice("onyx".into())));
    }

    /// `reglagesd` garde son fichier sur un volume qui répond ou qui est
    /// fermé (relu après le déverrouillage) ; en mémoire seulement si le
    /// service se tait. Jusqu'à la 0.45.0, un volume fermé au démarrage
    /// mettait les réglages en mémoire pour toute la session.
    #[test]
    fn a_locked_volume_keeps_the_settings_file_for_later() {
        use crate::files::Probe;
        assert!(keeps_file(Probe::Answers));
        assert!(keeps_file(Probe::Locked));
        assert!(keeps_file(Probe::KeysUnread));
        assert!(!keeps_file(Probe::Silent));
    }

    fn desk_on(files: &Shared) -> impl Settings {
        desk(settings_service(on(files)).unwrap())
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
