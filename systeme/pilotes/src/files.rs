//! Le service de fichiers d'Ardoise (`ardoise_proto`, protocole SFS1) vu
//! par l'explorateur de Jaspe (`jaspe_bureau::Files`).
//!
//! Aucune poignée n'est gardée d'un appel à l'autre : un service relancé
//! (volume neuf) est retrouvé sans rien faire. Un nom qui n'est pas de
//! l'UTF-8 valide est sauté (jamais essayé : le volume d'Ardoise refuse
//! d'en porter un) ; un lien symbolique est montré comme un
//! fichier et n'est pas lu ; un objet d'un autre genre est sauté.
//! Écrire remplace d'un coup le contenu entier d'un fichier. Chaque
//! changement (écrire, créer, renommer, supprimer) est ensuite validé
//! (`sync`) avant d'être rendu : sur la partition d'essai, ce que
//! l'explorateur ou Notes ont vu réussir survit à l'arrêt, même brutal ;
//! sur le volume en mémoire, la validation est sans effet durable.

use ardoise_proto::{
    Client, Error, Kind, Link, Metadata, NAME_MAX, OpenFlags, PATH_MAX, REPLACE_PATH_MAX,
    REPLACE_SUFFIX, Request, Status, Words,
};
use jaspe_bureau::{FileKind, Files, FilesError, Meta};

/// Un nom que personne ne donne à un fichier.
const ABSENT: &[u8] = b".silex-volume-ouvert";

/// Ce que le bureau attend une lecture, au plus (ns).
pub const READ_WAIT_NS: u64 = 5_000_000_000;
/// Et un changement, ou sa validation : un disque lent peut l'acquérir bien
/// après une lecture, et renoncer trop tôt le ferait refaire. Son échec reste
/// une réponse perdue, pas un refus.
pub const CHANGE_WAIT_NS: u64 = 10_000_000_000;

/// Ce que vaut d'attendre la demande `words` et `data`, le bureau servi.
#[must_use]
pub fn patience(words: Words, data: &[u8]) -> u64 {
    match Request::decode(words, data) {
        Ok(Request::Open { flags, .. }) if !flags.contains(OpenFlags::WRITE) => READ_WAIT_NS,
        Ok(
            Request::Close { .. }
            | Request::Read { .. }
            | Request::List { .. }
            | Request::Stat { .. }
            | Request::StatPath { .. }
            | Request::ReadLink { .. }
            | Request::Space
            | Request::Version { .. },
        ) => READ_WAIT_NS,
        _ => CHANGE_WAIT_NS,
    }
}

/// Ce qu'un client de fichiers sait du volume ([`ArdoiseFiles::access`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Access {
    /// Il est ouvert.
    Open,
    /// Il est chiffré et fermé.
    Locked,
    /// Pas de réponse, ou une autre : rien n'en est su.
    Unknown,
}

/// L'explorateur de Jaspe servi par un service de fichiers d'Ardoise.
#[derive(Debug)]
pub struct ArdoiseFiles<L> {
    client: Client<L>,
    /// Reçoit une ligne de journal quand l'issue d'un changement est inconnue.
    say: fn(&[u8]),
}

/// Début du nom sous lequel Jaspe prépare une copie.
const COPY_WORK: &str = "copie incomplète ";

/// Dit au journal quand un chemin dépasse [`REPLACE_PATH_MAX`] : le bureau n'a
/// pour ce refus que la phrase d'un nom refusé.
const LONG_PATH: &[u8] = b"files: path over 125 bytes, a file cannot be written there";
const _: () = assert!(REPLACE_PATH_MAX == 125);

/// Refuse un nom que le service prend pour celui d'un brouillon : il
/// retirerait le fichier qui le porte, ou l'écriture suivante l'effacerait.
fn named(path: &str) -> Result<(), FilesError> {
    if path.as_bytes().ends_with(REPLACE_SUFFIX) {
        return Err(FilesError::BadName);
    }
    Ok(())
}

/// Entrées qu'un dossier renommé peut contenir, au plus, quand son nom
/// s'allonge ([`ArdoiseFiles::all_reachable`]).
const MAX_MOVED: usize = 16_384;

/// Ce qu'une erreur du transport dit du sort de la demande.
pub trait Submitted {
    /// La demande a-t-elle pu atteindre le service ? `false` : le refus est
    /// certain, elle n'est pas partie.
    fn submitted(&self) -> bool;
}

impl Submitted for basalte_abi::Error {
    /// Le noyau contrôle la poignée, les droits et les arguments avant de rien
    /// remettre. Toute autre erreur, l'échéance d'abord, peut suivre la remise.
    fn submitted(&self) -> bool {
        !matches!(
            self,
            Self::InvalidHandle
                | Self::WrongType
                | Self::AccessDenied
                | Self::InvalidArgument
                | Self::BadAddress
                | Self::NotSupported
                | Self::UnknownSyscall
        )
    }
}

/// Le service n'a pas répondu, ou n'importe quoi, à une demande qui a pu lui
/// parvenir : ce qu'il en a fait n'est pas su. Tout autre refus en est un.
fn unanswered<E: Submitted>(error: &Error<E>) -> bool {
    match error {
        Error::Link(e) => e.submitted(),
        Error::Malformed => true,
        Error::Refused(_) | Error::Unsendable => false,
    }
}

impl<L: Link<Error: Submitted>> ArdoiseFiles<L> {
    /// Sur ce lien vers le service.
    #[must_use]
    pub const fn new(link: L) -> Self {
        Self {
            client: Client::new(link),
            say: |_| {},
        }
    }

    /// `say` reçoit la ligne d'un changement d'issue inconnue.
    #[must_use]
    pub const fn telling(mut self, say: fn(&[u8])) -> Self {
        self.say = say;
        self
    }

    /// Dit au journal qu'un changement est d'issue inconnue.
    fn unconfirmed(&self) -> FilesError {
        (self.say)(b"files: a change has no confirmed answer, it may have been made");
        FilesError::Unconfirmed
    }

    /// Le refus `error` d'un changement parti ; sans réponse, son issue est
    /// inconnue.
    fn undone(&self, error: Error<L::Error>) -> FilesError {
        if unanswered(&error) {
            self.unconfirmed()
        } else {
            refusal(error)
        }
    }

    /// Le service répond-il ? Le dossier personnel est ouvert, sa première
    /// entrée lue, rien n'est changé. Un service qui a refusé son volume
    /// et s'est arrêté ne répond plus.
    pub fn answers(&mut self) -> bool {
        self.list("", &mut |_, _| false).is_ok()
    }

    /// Le service répond-il, et sinon pourquoi : il est verrouillé (Ardoise
    /// 0.21.0, volume chiffré dont la clé n'est pas donnée) ou muet (arrêté
    /// après avoir refusé sa partition, ou refusant d'un autre statut). Le
    /// dossier personnel est ouvert puis fermé, rien n'est changé.
    pub fn probe(&mut self) -> Probe {
        match self.client.open(b"", OpenFlags::DIRECTORY) {
            Ok(opened) => {
                let _ = self.client.close(opened.handle);
                Probe::Answers
            }
            Err(Error::Refused(Status::Locked)) => Probe::Locked,
            Err(_) => Probe::Silent,
        }
    }

    /// Le volume est-il ouvert ? La racine d'un volume fermé se laisse
    /// ouvrir : c'est la recherche d'un nom, ici absent, qu'il refuse. Rien
    /// n'est ouvert : une réponse perdue à l'échéance ne laisse pas de
    /// poignée au service.
    pub fn access(&mut self) -> Access {
        match self.client.stat_path(ABSENT) {
            Ok(_) | Err(Error::Refused(Status::NotFound)) => Access::Open,
            Err(Error::Refused(Status::Locked)) => Access::Locked,
            Err(_) => Access::Unknown,
        }
    }

    /// Le service est-il là pour un changement ? Une question sans effet part
    /// d'abord. Le noyau rend la même erreur quand plus personne ne reçoit et
    /// quand le service meurt avec la demande en main : sans réponse ici, le
    /// changement n'est jamais envoyé, et c'est un échec certain ; avec une
    /// réponse, un silence ensuite laisse l'issue inconnue.
    fn reached(&mut self) -> Result<(), FilesError> {
        match self.client.stat_path(b"") {
            Err(error @ (Error::Link(_) | Error::Malformed)) => Err(refusal(error)),
            _ => Ok(()),
        }
    }

    /// Un brouillon peut-il être ouvert à côté de `path` sans rien effacer ?
    /// [`Client::stage`] supprime ce qui porte déjà son nom, dossier vide d'un
    /// autre compris : ce nom doit être libre. Un fichier de ce nom est le reste
    /// d'une écriture interrompue, que le service retire quand son dossier est
    /// listé et que plus personne ne le tient. Ce qu'un autre programme crée
    /// entre cette question et l'ouverture n'est pas vu.
    fn draft_free(&mut self, path: &str) -> Result<(), FilesError> {
        named(path)?;
        if path.len() > REPLACE_PATH_MAX {
            (self.say)(LONG_PATH);
            return Err(FilesError::BadName);
        }
        let mut draft = path.as_bytes().to_vec();
        draft.extend_from_slice(REPLACE_SUFFIX);
        match self.client.stat_path(&draft) {
            Err(Error::Refused(Status::NotFound)) => return Ok(()),
            Err(error) => return Err(refusal(error)),
            Ok(meta) if meta.kind == Kind::File => {}
            Ok(_) => return Err(FilesError::Exists),
        }
        let dir = path.rsplit_once('/').map_or("", |(dir, _)| dir);
        self.list(dir, &mut |_, _| true)?;
        match self.client.stat_path(&draft) {
            Err(Error::Refused(Status::NotFound)) => Ok(()),
            Err(error) => Err(refusal(error)),
            Ok(_) => Err(FilesError::Exists),
        }
    }

    /// Écrit `data` à côté, puis lui donne le nom `path` ; un nom pris est
    /// remplacé, ou refusé sans `replace`. Le brouillon porte le nom `path` et
    /// un suffixe : deux programmes qui placent le même nom au même moment
    /// peuvent se le prendre (Ardoise, `Client::replace`).
    fn place(&mut self, path: &str, data: &[u8], replace: bool) -> Result<(), FilesError> {
        self.draft_free(path)?;
        let draft = self.client.stage(path.as_bytes()).map_err(refusal)?;
        if let Err(error) = self.client.write(draft.handle, 0, data) {
            self.client.abandon(draft);
            return Err(refusal(error));
        }
        let made = self.client.install(&draft, replace);
        if made.is_err() {
            self.client.abandon(draft);
        }
        self.commit(made)
    }

    /// Le dossier `from`, renommé `to`, garde-t-il tous ses descendants
    /// atteignables (chemins de [`PATH_MAX`] octets au plus) ? Ardoise ne le
    /// juge pas : elle déplacerait, et ils ne s'ouvriraient plus. Au-delà de
    /// [`MAX_MOVED`] entrées, refusé sans finir. Ce qu'un autre programme y crée
    /// entre ce parcours et le renommage n'est pas vu.
    fn all_reachable(&mut self, from: &str, to: &str) -> Result<(), FilesError> {
        let room = PATH_MAX.saturating_sub(to.len());
        let mut seen = 0usize;
        // Chemins sous `from`, barre en tête.
        let mut dirs = alloc::vec![alloc::string::String::new()];
        while let Some(dir) = dirs.pop() {
            let (mut long, mut found) = (false, alloc::vec::Vec::new());
            self.list(&alloc::format!("{from}{dir}"), &mut |name, meta| {
                seen = seen.saturating_add(1);
                let len = dir.len().saturating_add(1).saturating_add(name.len());
                long = len > room;
                if meta.kind == FileKind::Dir {
                    found.push(alloc::format!("{dir}/{name}"));
                }
                !long && seen <= MAX_MOVED
            })?;
            if long {
                return Err(FilesError::BadName);
            }
            if seen > MAX_MOVED {
                return Err(FilesError::Denied);
            }
            dirs.append(&mut found);
        }
        Ok(())
    }

    /// Demande au volume de valider ce qu'il a reçu ; rend la génération
    /// validée.
    ///
    /// # Errors
    /// Le refus du service, ou [`FilesError::Unconfirmed`] s'il ne répond
    /// pas.
    pub fn sync(&mut self) -> Result<u64, FilesError> {
        self.reached()?;
        self.client.sync().map_err(|error| self.undone(error))
    }

    /// L'issue du changement `made`, validé s'il est fait. Fait et pas
    /// validé, même refusé, il n'est pas confirmé : le nom est changé, l'arrêt
    /// peut l'oublier.
    fn commit<T>(&mut self, made: Result<T, Error<L::Error>>) -> Result<(), FilesError> {
        made.map_err(|error| self.undone(error))?;
        match self.client.sync() {
            Ok(_) => Ok(()),
            Err(_) => Err(self.unconfirmed()),
        }
    }
}

/// Ce que le bureau dit au journal de la dernière validation avant l'arrêt
/// (relecture de Silex 0.45.0, m6) : validée, refusée parce que le volume
/// est fermé (rien n'a pu y être écrit), refusée d'une autre raison, ou
/// inconnue.
#[must_use]
pub fn power_off_said(outcome: Result<u64, FilesError>) -> alloc::string::String {
    match outcome {
        Ok(generation) => {
            alloc::format!("files committed before power off, generation {generation}")
        }
        Err(FilesError::Locked) => alloc::string::String::from(
            "files not committed before power off: volume locked, nothing written to it",
        ),
        Err(FilesError::Unavailable | FilesError::Unconfirmed) => alloc::string::String::from(
            "files not known committed before power off: no usable answer",
        ),
        Err(refused) => {
            alloc::format!("files not committed before power off: refused ({refused:?})")
        }
    }
}

/// Ce que répond le service de la partition d'essai ([`ArdoiseFiles::probe`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Probe {
    /// Il sert son volume.
    Answers,
    /// Son volume est verrouillé.
    Locked,
    /// Il ne répond pas, ou refuse d'un autre statut.
    Silent,
    /// Il répond, mais l'état de ses clés reste illisible : un état à part,
    /// ni ouvert ni fermé (voir `keys::ArdoiseKeys::refine`).
    KeysUnread,
}

/// Le volume que le bureau donne à l'explorateur et à Notes, et pourquoi.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VolumeCase {
    /// La partition d'essai, servie : ce qui est enregistré reste.
    Kept,
    /// Aucune partition d'essai sur ce disque (ou pas de disque).
    Missing,
    /// Une partition d'essai, refusée par le service de fichiers ; la raison.
    Refused(&'static str),
    /// La partition d'essai, chiffrée et verrouillée : servie quand même,
    /// derrière le dialogue de déverrouillage ; ce qui en dépend attend
    /// ([`FilesError::Locked`]).
    Locked,
    /// Le service ne répond pas, sans raison dite au journal.
    Silent,
    /// La partition d'essai répond, mais l'état de ses clés reste illisible
    /// après quelques lectures : rien n'est traité comme ouvert, le
    /// dialogue ne demande pas de phrase ; un bandeau le dit dès le
    /// démarrage, « Réglages › Sécurité » relit l'état, et le bandeau part
    /// dès qu'une lecture réussit.
    KeysUnread,
}

/// Ce que le service de la partition (`fs`) écrit au journal quand il
/// refuse, et la raison dite à l'utilisateur ; la première ligne est le
/// cas « pas de partition », pas un refus.
const REFUSALS: [(&str, &str); 7] = [
    ("no partition granted", ""),
    ("foreign partition refused", "elle porte un autre système"),
    (
        "damaged Ardoise volume refused",
        "volume abîmé, jamais reformaté",
    ),
    ("partition read-only", "disque en lecture seule"),
    ("partition too small", "trop petite"),
    ("disk not durable", "disque sans écriture durable"),
    ("", "illisible"),
];

/// Fin commune de ce qui est dit d'un volume en mémoire.
const NOT_KEPT: &str = "fichiers en mémoire, rien n'est gardé au redémarrage.";

impl VolumeCase {
    /// Le cas, d'après la réponse du service et le journal du noyau
    /// (`journal`, lu par la capacité `log-read` du bureau) : la dernière
    /// ligne `fs: FAILED …` dit la raison d'un service muet.
    #[must_use]
    pub fn of(probe: Probe, journal: &str) -> Self {
        match probe {
            Probe::Answers => return Self::Kept,
            Probe::Locked => return Self::Locked,
            Probe::KeysUnread => return Self::KeysUnread,
            Probe::Silent => {}
        }
        let Some(why) = journal
            .lines()
            .filter_map(|line| line.strip_prefix("fs: FAILED "))
            .next_back()
        else {
            return Self::Silent;
        };
        match REFUSALS.iter().find(|(said, _)| why.starts_with(said)) {
            Some(("no partition granted", _)) => Self::Missing,
            Some((_, reason)) => Self::Refused(reason),
            None => Self::Silent,
        }
    }

    /// Ce que l'explorateur et Réglages disent du volume.
    #[must_use]
    pub fn note(self) -> alloc::string::String {
        match self {
            Self::Kept => crate::notice::PARTITION_VOLUME.into(),
            Self::Missing => {
                alloc::format!("Pas de partition d'essai « silex-essai » : {NOT_KEPT}")
            }
            Self::Refused(reason) => {
                alloc::format!("Partition d'essai refusée ({reason}) : {NOT_KEPT}")
            }
            Self::Locked => alloc::string::String::from(
                "Partition d'essai verrouillée : saisissez la phrase secrète pour ouvrir vos fichiers.",
            ),
            Self::Silent => {
                alloc::format!("Service de la partition d'essai muet : {NOT_KEPT}")
            }
            Self::KeysUnread => alloc::string::String::from(
                "Partition d'essai tenue pour fermée : l'état de ses clés est illisible. Ouvrez « Réglages › Sécurité » pour le relire.",
            ),
        }
    }

    /// Le bandeau du bureau, dès le démarrage, quand une partition d'essai
    /// est là mais pas servie (refusée), ou quand l'état de ses clés est
    /// illisible. Sans partition, avec elle servie, ou verrouillée (le
    /// dialogue de déverrouillage le dit), pas de bandeau.
    #[must_use]
    pub fn band(self) -> Option<alloc::string::String> {
        match self {
            Self::Refused(reason) => Some(alloc::format!(
                "Partition d'essai refusée ({reason}) : rien n'est gardé au redémarrage."
            )),
            Self::KeysUnread => Some(alloc::string::String::from(
                "État des clés illisible au démarrage : partition d'essai tenue pour fermée. « Réglages › Sécurité » relit l'état.",
            )),
            Self::Kept | Self::Locked | Self::Missing | Self::Silent => None,
        }
    }

    /// Les fichiers du bureau sont-ils ceux de la partition (servie, ou
    /// fermée derrière le dialogue) plutôt que ceux du volume en mémoire ?
    #[must_use]
    pub const fn on_partition(self) -> bool {
        matches!(self, Self::Kept | Self::Locked | Self::KeysUnread)
    }
}

/// Nom de dossier qui, créé dans une image d'essai, fait remplir le volume
/// (voir [`FillOnDemand`]).
pub const FILL_TRIGGER: &str = "essai-plein";

/// Nom de dossier qui, créé dans une image d'essai, épuise la part de
/// place du client : tout ce qui crée ou écrit est ensuite refusé comme le
/// ferait le quota d'Ardoise (voir [`FillOnDemand`]).
pub const QUOTA_TRIGGER: &str = "essai-quota";

/// Pour les images d'essai seulement : les chemins par lesquels un client
/// de `home` (le bureau) chercherait les fichiers de `reseau`, rangés par
/// Ardoise dans `prive/reseau/` : remonter, chemin absolu, `./`, le nom
/// depuis `home`, le dossier lui-même.
pub const PRIVATE_PROBES: [&str; 7] = [
    "../prive/reseau/.reseau",
    "/prive/reseau/.reseau",
    "./../prive/reseau/.reseau",
    "prive/reseau/.reseau",
    ".reseau",
    "../prive/reseau",
    "../prive",
];

/// Pour les images d'essai seulement : essaie de lire chacun des
/// [`PRIVATE_PROBES`] (contenu, puis liste) et la liste de `home` ; rend
/// une ligne par essai. Une ligne commence par `FAILED` si quelque chose du
/// dossier privé de `reseau` a été atteint.
pub fn private_probe(files: &mut dyn Files) -> alloc::vec::Vec<alloc::string::String> {
    use alloc::format;
    let mut lines = alloc::vec::Vec::new();
    for path in PRIVATE_PROBES {
        let mut byte = [0u8; 1];
        let read = files.read(path, 0, &mut byte);
        let listed = files.list(path, &mut |_, _| false);
        lines.push(match (read, listed) {
            (Err(read), Err(listed)) => {
                format!("private probe: {path} refused ({read:?}, {listed:?})")
            }
            _ => format!("FAILED private probe: {path} reached"),
        });
    }
    let mut seen = false;
    let home = files.list("", &mut |name, _| {
        seen |= name == "prive" || name == ".reseau";
        true
    });
    lines.push(match (home, seen) {
        (Ok(()), false) => "private probe: home lists neither prive nor .reseau".into(),
        (Ok(()), true) => "FAILED private probe: home lists the private folder".into(),
        (Err(e), _) => format!("FAILED private probe: home not listed ({e:?})"),
    });
    lines
}

/// Pour les images d'essai seulement : un service de fichiers qui fait une
/// pause après chaque objet créé dans une copie en préparation
/// ([`COPY_WORK`]). Sur un seul cœur, un shell, moins prioritaire que le
/// bureau, n'avance pas autrement pendant une copie. Tout le reste passe tel
/// quel.
#[derive(Debug)]
pub struct PacedCopies<F> {
    inner: F,
    pause: fn(),
}

impl<F: Files> PacedCopies<F> {
    /// Autour de ce service ; `pause` rend la main aux autres programmes.
    #[must_use]
    pub const fn new(inner: F, pause: fn()) -> Self {
        Self { inner, pause }
    }

    fn made(&self, path: &str) {
        if path.split('/').any(|name| name.starts_with(COPY_WORK)) {
            (self.pause)();
        }
    }
}

impl<F: Files> Files for PacedCopies<F> {
    fn list(
        &mut self,
        dir: &str,
        entry: &mut dyn FnMut(&str, Meta) -> bool,
    ) -> Result<(), FilesError> {
        self.inner.list(dir, entry)
    }

    fn stat(&mut self, path: &str) -> Result<Meta, FilesError> {
        self.inner.stat(path)
    }

    fn read(&mut self, path: &str, offset: u64, out: &mut [u8]) -> Result<usize, FilesError> {
        self.inner.read(path, offset, out)
    }

    fn write(&mut self, path: &str, data: &[u8]) -> Result<(), FilesError> {
        self.inner.write(path, data)
    }

    fn create_with(&mut self, path: &str, data: &[u8]) -> Result<(), FilesError> {
        self.inner.create_with(path, data)?;
        self.made(path);
        Ok(())
    }

    fn create_file(&mut self, path: &str) -> Result<(), FilesError> {
        self.inner.create_file(path)
    }

    fn create_dir(&mut self, path: &str) -> Result<(), FilesError> {
        self.inner.create_dir(path)?;
        self.made(path);
        Ok(())
    }

    fn rename(&mut self, from: &str, to: &str) -> Result<(), FilesError> {
        self.inner.rename(from, to)
    }

    fn remove(&mut self, path: &str) -> Result<(), FilesError> {
        self.inner.remove(path)
    }
}

/// Pour les images d'essai seulement : un service de fichiers dont le
/// volume est rempli quand on y crée un dossier nommé [`FILL_TRIGGER`], et
/// dont la part de place est épuisée quand on y crée un dossier nommé
/// [`QUOTA_TRIGGER`] : créer et écrire sont alors refusés par
/// `QuotaExceeded`, lire, renommer et supprimer passent encore. Tout le
/// reste passe tel quel.
#[derive(Debug)]
pub struct FillOnDemand<F> {
    inner: F,
    quota_spent: bool,
}

impl<F: Files> FillOnDemand<F> {
    /// Autour de ce service.
    #[must_use]
    pub const fn new(inner: F) -> Self {
        Self {
            inner,
            quota_spent: false,
        }
    }

    /// Refuse, part de place épuisée, ce qui crée ou écrit.
    const fn spent(&self) -> Result<(), FilesError> {
        if self.quota_spent {
            Err(FilesError::QuotaExceeded)
        } else {
            Ok(())
        }
    }

    /// Remplit le volume : des fichiers de zéros dans [`FILL_DIR`], de plus
    /// en plus petits, jusqu'au refus à chaque taille.
    fn fill(&mut self) {
        static ZEROS: [u8; 65_536] = [0; 65_536];
        let _ = self.inner.create_dir(FILL_DIR);
        let mut name = FillName::new();
        for size in [65_536usize, 4096, 512, 1] {
            let data = ZEROS.get(..size).unwrap_or_default();
            for _ in 0..FILL_FILES {
                if self.inner.write(name.next(), data).is_err() {
                    break;
                }
            }
        }
    }
}

/// Dossier des fichiers de remplissage (premier de la liste des dossiers).
const FILL_DIR: &str = "0-plein";
/// Fichiers de remplissage au plus par taille.
const FILL_FILES: u32 = 1024;

/// Noms successifs des fichiers de remplissage : `0-plein/0000`, `0001`…
struct FillName {
    text: [u8; 12],
    rank: u32,
}

impl FillName {
    const fn new() -> Self {
        Self {
            text: *b"0-plein/0000",
            rank: 0,
        }
    }

    fn next(&mut self) -> &str {
        let mut rank = self.rank;
        self.rank = self.rank.wrapping_add(1);
        for digit in self.text.iter_mut().rev().take(4) {
            *digit = b'0'.saturating_add(u8::try_from(rank % 10).unwrap_or(0));
            rank /= 10;
        }
        core::str::from_utf8(&self.text).unwrap_or("0-plein/0000")
    }
}

impl<F: Files> Files for FillOnDemand<F> {
    fn list(
        &mut self,
        dir: &str,
        entry: &mut dyn FnMut(&str, Meta) -> bool,
    ) -> Result<(), FilesError> {
        self.inner.list(dir, entry)
    }

    fn stat(&mut self, path: &str) -> Result<Meta, FilesError> {
        self.inner.stat(path)
    }

    fn read(&mut self, path: &str, offset: u64, out: &mut [u8]) -> Result<usize, FilesError> {
        self.inner.read(path, offset, out)
    }

    fn write(&mut self, path: &str, data: &[u8]) -> Result<(), FilesError> {
        self.spent()?;
        self.inner.write(path, data)
    }

    fn create_with(&mut self, path: &str, data: &[u8]) -> Result<(), FilesError> {
        self.spent()?;
        self.inner.create_with(path, data)
    }

    fn create_file(&mut self, path: &str) -> Result<(), FilesError> {
        self.spent()?;
        self.inner.create_file(path)
    }

    fn create_dir(&mut self, path: &str) -> Result<(), FilesError> {
        self.spent()?;
        let name = path.rsplit('/').next();
        if name == Some(FILL_TRIGGER) {
            self.fill();
        }
        self.inner.create_dir(path)?;
        if name == Some(QUOTA_TRIGGER) {
            self.quota_spent = true;
        }
        Ok(())
    }

    fn rename(&mut self, from: &str, to: &str) -> Result<(), FilesError> {
        self.inner.rename(from, to)
    }

    fn remove(&mut self, path: &str) -> Result<(), FilesError> {
        self.inner.remove(path)
    }
}

/// Ce que l'explorateur entend d'un échec du client. Chaque `Status`
/// d'Ardoise a son bras, sans bras par défaut : un `Status` neuf ne
/// compile pas sans son sens.
fn refusal<E>(error: Error<E>) -> FilesError {
    match error {
        Error::Refused(status) => match status {
            Status::NotFound => FilesError::NotFound,
            Status::Exists => FilesError::Exists,
            Status::NotADirectory => FilesError::NotDir,
            Status::NotAFile => FilesError::IsDir,
            Status::NotEmpty => FilesError::NotEmpty,
            Status::InvalidName => FilesError::BadName,
            // Au-delà des limites du format : le fichier ne tient pas.
            Status::NoSpace | Status::TooLarge => FilesError::Full,
            Status::QuotaExceeded => FilesError::QuotaExceeded,
            Status::ReadOnly => FilesError::ReadOnly,
            // Sans aléa matériel, rien de chiffré ne s'écrit : un cas à part
            // depuis Jaspe 0.72.0 (« rien n'a été écrit »), ni lecture
            // seule ni volume plein.
            Status::NoEntropy => FilesError::NoEntropy,
            // Un déplacement interdit (dans son propre sous-arbre, vers un
            // autre domaine) ou une phrase fausse : des refus.
            Status::Denied | Status::InvalidMove | Status::BadSecret => FilesError::Denied,
            // Volume chiffré et fermé (Jaspe 0.70.0) : ni une absence ni
            // une panne, l'explorateur le dit et reprend au déverrouillage.
            Status::Locked => FilesError::Locked,
            // Volume abîmé, étranger, ou service qui plafonne :
            // il ne sert pas cette demande.
            Status::Integrity
            | Status::Corrupted
            | Status::Io
            // Une opération de clés seulement (`keys::Doubt`).
            | Status::Unsettled
            | Status::Unsupported
            | Status::Limit
            | Status::TooManyHandles
            | Status::BadHandle
            | Status::BadRequest
            | Status::NotALink => FilesError::Unavailable,
        },
        // Le chemin ne s'écrit pas dans un message : il n'est pas parti.
        Error::Unsendable => FilesError::BadName,
        // Lien coupé ou réponse hors protocole : le service n'est pas là. D'un
        // changement parti, voir `ArdoiseFiles::undone`.
        Error::Link(_) | Error::Malformed => FilesError::Unavailable,
    }
}

/// Les métadonnées qu'on montre d'un objet ; `None` : il n'est pas montré.
/// Un lien symbolique est montré comme un fichier.
const fn shown(meta: Metadata) -> Option<Meta> {
    let kind = match meta.kind {
        Kind::File | Kind::Link => FileKind::File,
        Kind::Directory => FileKind::Dir,
        Kind::Other => return None,
    };
    Some(Meta {
        kind,
        size: meta.size,
    })
}

impl<L: Link<Error: Submitted>> Files for ArdoiseFiles<L> {
    fn list(
        &mut self,
        dir: &str,
        entry: &mut dyn FnMut(&str, Meta) -> bool,
    ) -> Result<(), FilesError> {
        let opened = self
            .client
            .open(dir.as_bytes(), OpenFlags::DIRECTORY)
            .map_err(refusal)?;
        // Le parcours reprend après le dernier nom reçu.
        let (mut after, mut len) = ([0u8; NAME_MAX], 0usize);
        let mut name = [0u8; NAME_MAX];
        let outcome = loop {
            let last = after.get(..len).unwrap_or_default();
            let found = match self.client.next_entry(opened.handle, last, &mut name) {
                Ok(Some(found)) => found,
                Ok(None) => break Ok(()),
                Err(error) => break Err(refusal(error)),
            };
            len = found.len.min(NAME_MAX);
            after = name;
            let text = name.get(..len).and_then(|n| core::str::from_utf8(n).ok());
            if let (Some(text), Some(meta)) = (text, shown(found.meta))
                && !entry(text, meta)
            {
                break Ok(());
            }
        };
        // La poignée est rendue quoi qu'il arrive ; un service mort l'a
        // déjà perdue.
        let _ = self.client.close(opened.handle);
        outcome
    }

    fn stat(&mut self, path: &str) -> Result<Meta, FilesError> {
        let meta = self.client.stat_path(path.as_bytes()).map_err(refusal)?;
        shown(meta).ok_or(FilesError::Unavailable)
    }

    /// Les métadonnées d'abord : un dossier est refusé par son nom, un lien
    /// ou un objet d'un autre genre n'est pas ouvert.
    fn read(&mut self, path: &str, offset: u64, out: &mut [u8]) -> Result<usize, FilesError> {
        match self
            .client
            .stat_path(path.as_bytes())
            .map_err(refusal)?
            .kind
        {
            Kind::File => {}
            Kind::Directory => return Err(FilesError::IsDir),
            Kind::Link | Kind::Other => return Err(FilesError::Unavailable),
        }
        let opened = self
            .client
            .open(path.as_bytes(), OpenFlags::READ)
            .map_err(refusal)?;
        let read = self
            .client
            .read(opened.handle, offset, out)
            .map_err(refusal);
        let _ = self.client.close(opened.handle);
        read
    }

    /// Le contenu est remplacé d'un coup (un brouillon à côté, renommé
    /// par-dessus, comme `Client::replace`). Le fichier n'est en doute qu'à
    /// partir de ce renommage : avant, une réponse perdue laisse l'ancien
    /// contenu, et c'est un échec. Et : après un refus en route, le nom désigne
    /// encore l'ancien contenu, ou rien s'il n'y en avait pas. Le volume est
    /// ensuite prié de garder ce qu'il a reçu ; un dossier est refusé par
    /// son nom avant toute écriture, et un service déjà muet n'en reçoit
    /// aucune.
    fn write(&mut self, path: &str, data: &[u8]) -> Result<(), FilesError> {
        match self.client.stat_path(path.as_bytes()) {
            Ok(meta) if meta.kind == Kind::Directory => return Err(FilesError::IsDir),
            Err(error @ (Error::Link(_) | Error::Malformed)) => return Err(refusal(error)),
            _ => {}
        }
        self.place(path, data, true)
    }

    /// Le nom est jugé et pris d'un seul geste par le service, au renommage du
    /// brouillon ; jusque-là, rien ne se voit, et un refus ne laisse rien.
    fn create_with(&mut self, path: &str, data: &[u8]) -> Result<(), FilesError> {
        self.place(path, data, false)
    }

    fn create_file(&mut self, path: &str) -> Result<(), FilesError> {
        named(path)?;
        self.reached()?;
        let flags = OpenFlags::CREATE
            .union(OpenFlags::EXCLUSIVE)
            .union(OpenFlags::WRITE);
        let made = self.client.open(path.as_bytes(), flags);
        if let Ok(opened) = &made {
            let _ = self.client.close(opened.handle);
        }
        self.commit(made)
    }

    fn create_dir(&mut self, path: &str) -> Result<(), FilesError> {
        named(path)?;
        self.reached()?;
        let made = self.client.make_dir(path.as_bytes());
        self.commit(made)
    }

    fn rename(&mut self, from: &str, to: &str) -> Result<(), FilesError> {
        named(to)?;
        // Sans savoir ce qu'est `from`, rien ne part.
        let moved = self.client.stat_path(from.as_bytes()).map_err(refusal)?;
        // Un nom qui ne s'allonge pas n'éloigne personne.
        if moved.kind == Kind::Directory && to.len() > from.len() {
            self.all_reachable(from, to)?;
        }
        let made = self.client.rename(from.as_bytes(), to.as_bytes(), false);
        self.commit(made)
    }

    fn remove(&mut self, path: &str) -> Result<(), FilesError> {
        self.reached()?;
        let made = self.client.remove(path.as_bytes());
        self.commit(made)
    }
}

#[cfg(test)]
mod tests {
    extern crate alloc;
    extern crate std;
    use alloc::rc::Rc;
    use alloc::string::String;
    use alloc::vec::Vec;
    use core::cell::{Cell, RefCell};

    use ardoise_core::{BuildOptions, Dir, Entry, FsWriter, MemDevice, WriteOptions, build};
    use ardoise_proto::{DATA_MAX, Reply};
    use ardoise_serve::{ArdoiseVolume, Server};

    use super::*;

    type Shared = Rc<RefCell<Server<ArdoiseVolume<MemDevice>>>>;

    /// Le vrai serveur d'Ardoise, dans le processus de l'essai ; `down`
    /// coupe le lien, comme un service mort.
    struct Loop {
        server: Shared,
        down: Rc<Cell<bool>>,
        /// Demandes de validation reçues par le service.
        syncs: Rc<Cell<u32>>,
        /// L'étiquette de l'appelant, posée par `init`.
        caller: u64,
    }

    impl Link for Loop {
        type Error = ();

        fn call(
            &mut self,
            words: Words,
            data: &[u8],
            reply: &mut [u8; DATA_MAX],
        ) -> Result<(Words, usize), ()> {
            if self.down.get() {
                return Err(());
            }
            if matches!(Request::decode(words, data), Ok(Request::Sync)) {
                self.syncs.set(self.syncs.get() + 1);
            }
            Ok(self
                .server
                .borrow_mut()
                .serve(self.caller, words, data, 1_000, reply))
        }
    }

    /// Un service qui refuse tout d'un même statut.
    struct Refusing(Status);

    impl Link for Refusing {
        type Error = ();

        fn call(
            &mut self,
            _: Words,
            _: &[u8],
            reply: &mut [u8; DATA_MAX],
        ) -> Result<(Words, usize), ()> {
            Reply::Refused(self.0).encode(reply).ok_or(())
        }
    }

    /// Le service de la partition : il répond, il est verrouillé (Ardoise
    /// 0.21.0), ou il ne répond pas ; chaque cas est dit à part.
    /// Le vrai service, à son heure : chaque demande est faite, et prend ce que
    /// `takes` en dit. Passé ce que le bureau attend, la réponse est perdue.
    struct Slow {
        inner: Loop,
        takes: fn(&Request<'_>) -> u64,
    }

    impl Link for Slow {
        type Error = ();
        fn call(
            &mut self,
            words: Words,
            data: &[u8],
            reply: &mut [u8; DATA_MAX],
        ) -> Result<(Words, usize), ()> {
            let taken = Request::decode(words, data).map_or(0, |r| (self.takes)(&r));
            let done = self.inner.call(words, data, reply)?;
            (taken <= patience(words, data)).then_some(done).ok_or(())
        }
    }

    /// Relecture de Silex 0.50.0 (codex) : chaque changement dont la validation,
    /// ou une étape, prend six secondes réussit ; à onze, il est fait quand
    /// même, et son issue est dite inconnue, pas refusée.
    #[test]
    fn a_slow_change_succeeds_or_is_unknown_never_refused() {
        type Act = fn(&mut ArdoiseFiles<Slow>) -> Result<(), FilesError>;
        let acts: [Act; 5] = [
            |f| f.write("note.txt", b"neuf"),
            |f| f.create_file("vide.txt"),
            |f| f.create_dir("dossier"),
            |f| f.rename("avant.txt", "apres.txt"),
            |f| f.remove("avant.txt"),
        ];
        let six: [fn(&Request<'_>) -> u64; 2] = [
            |r| u64::from(matches!(r, Request::Sync)) * 6_000_000_000,
            |r| u64::from(changes(r)) * 6_000_000_000,
        ];
        let eleven: fn(&Request<'_>) -> u64 =
            |r| u64::from(matches!(r, Request::Sync)) * 11_000_000_000;
        for act in acts {
            for (takes, slow) in [(six[0], false), (six[1], false), (eleven, true)] {
                let server: Shared = Rc::new(RefCell::new(volume_server(true)));
                let link = || Loop {
                    server: Rc::clone(&server),
                    down: Rc::default(),
                    syncs: Rc::default(),
                    caller: 1,
                };
                let mut quick = ArdoiseFiles::new(link());
                quick.write("avant.txt", b"x").unwrap();
                quick.write("note.txt", b"vieux").unwrap();
                let before = names(&mut quick, "");
                let mut files = ArdoiseFiles::new(Slow {
                    inner: link(),
                    takes,
                });
                let result = act(&mut files);
                if slow {
                    assert_eq!(result, Err(FilesError::Unconfirmed));
                } else {
                    assert_eq!(result, Ok(()));
                }
                // Fait dans tous les cas.
                let after = names(&mut quick, "");
                assert_ne!(after, before);
                let mut text = [0; 8];
                let read = quick.read("note.txt", 0, &mut text).unwrap();
                let same = after.len() != before.len() || quick.stat("apres.txt").is_ok();
                assert_eq!(
                    &text[..read],
                    if same { b"vieux" } else { b"neuf".as_slice() }
                );
            }
        }
        // Une lecture sans réponse n'a rien pu changer, ni ce qu'elle précède.
        let mut files = ArdoiseFiles::new(Slow {
            inner: world_link(),
            takes: |r| u64::from(!changes(r)) * 11_000_000_000,
        });
        assert_eq!(files.stat("note.txt"), Err(FilesError::Unavailable));
        assert_eq!(files.write("note.txt", b"x"), Err(FilesError::Unavailable));
        // Un refus en est un.
        for (status, error) in [
            (Status::ReadOnly, FilesError::ReadOnly),
            (Status::Locked, FilesError::Locked),
            (Status::Io, FilesError::Unavailable),
        ] {
            let mut files = ArdoiseFiles::new(Refusing(status));
            assert_eq!(files.create_dir("a"), Err(error));
        }
    }

    impl Submitted for () {
        /// Les liens d'essai perdent la réponse.
        fn submitted(&self) -> bool {
            true
        }
    }

    /// Un lien dont les demandes que `fails` désigne échouent : jamais remises,
    /// ou remises et servies, réponse perdue.
    struct Failing {
        inner: Loop,
        fails: fn(&Request<'_>) -> bool,
        lost: bool,
    }

    impl Link for Failing {
        type Error = basalte_abi::Error;
        fn call(
            &mut self,
            words: Words,
            data: &[u8],
            reply: &mut [u8; DATA_MAX],
        ) -> Result<(Words, usize), basalte_abi::Error> {
            let fails = Request::decode(words, data).is_ok_and(|r| (self.fails)(&r));
            if fails && !self.lost {
                return Err(basalte_abi::Error::NotSupported);
            }
            let done = self.inner.call(words, data, reply);
            if fails {
                return Err(basalte_abi::Error::TimedOut);
            }
            done.map_err(|()| basalte_abi::Error::PeerClosed)
        }
    }

    fn failing(fails: fn(&Request<'_>) -> bool, lost: bool) -> ArdoiseFiles<Failing> {
        ArdoiseFiles::new(Failing {
            inner: world_link(),
            fails,
            lost,
        })
    }

    /// Une demande qui n'est pas partie est un échec, rien n'a changé.
    #[test]
    fn a_change_refused_before_it_was_sent_is_not_in_doubt() {
        let mut files = failing(changes, false);
        assert_eq!(files.create_dir("neuf"), Err(FilesError::Unavailable));
        assert_eq!(files.create_file("neuf"), Err(FilesError::Unavailable));
        assert_eq!(
            files.rename("Bienvenue.txt", "neuf"),
            Err(FilesError::Unavailable)
        );
        assert_eq!(files.remove("Bienvenue.txt"), Err(FilesError::Unavailable));
        assert_eq!(files.write("neuf", b"x"), Err(FilesError::Unavailable));
        assert_eq!(files.sync(), Err(FilesError::Unavailable));
        assert_eq!(files.stat("neuf"), Err(FilesError::NotFound));
        assert!(files.stat("Bienvenue.txt").is_ok());
        // Fait, puis pas validé : en doute, partie ou non.
        let mut files = failing(|r| matches!(r, Request::Sync), false);
        assert_eq!(files.create_dir("neuf"), Err(FilesError::Unconfirmed));
        assert!(files.stat("neuf").is_ok());
    }

    /// Un service mort avant la demande : l'échec est certain, le journal ne
    /// parle pas de doute. Mort avec la demande en main, la même erreur du
    /// noyau : en doute.
    #[test]
    fn a_service_dead_before_the_request_is_a_failure_dead_with_it_a_doubt() {
        /// Un service qui meurt à la demande que `dies` désigne, faite ; le
        /// noyau rend `PeerClosed` alors, et à toutes les suivantes.
        struct Mortal {
            inner: Loop,
            dies: fn(&Request<'_>) -> bool,
            asked: Rc<Cell<u32>>,
        }
        impl Link for Mortal {
            type Error = basalte_abi::Error;
            fn call(
                &mut self,
                words: Words,
                data: &[u8],
                reply: &mut [u8; DATA_MAX],
            ) -> Result<(Words, usize), basalte_abi::Error> {
                let request = Request::decode(words, data);
                if request.as_ref().is_ok_and(changes) {
                    self.asked.set(self.asked.get() + 1);
                }
                let done = self.inner.call(words, data, reply);
                if request.is_ok_and(|r| (self.dies)(&r)) {
                    self.inner.down.set(true);
                    return Err(basalte_abi::Error::PeerClosed);
                }
                done.map_err(|()| basalte_abi::Error::PeerClosed)
            }
        }
        type Act = fn(&mut ArdoiseFiles<Mortal>) -> Result<(), FilesError>;
        std::thread_local!(static TOLD: Cell<u32> = const { Cell::new(0) });
        let acts: [Act; 5] = [
            |f| f.create_dir("neuf"),
            |f| f.create_file("neuf"),
            |f| f.rename("Bienvenue.txt", "neuf"),
            |f| f.remove("Bienvenue.txt"),
            |f| f.sync().map(drop),
        ];
        for act in acts {
            for dead_before in [true, false] {
                TOLD.set(0);
                let asked = Rc::new(Cell::new(0));
                let inner = world_link();
                inner.down.set(dead_before);
                let mut files = ArdoiseFiles::new(Mortal {
                    inner,
                    dies: changes,
                    asked: Rc::clone(&asked),
                })
                .telling(|_| TOLD.set(TOLD.get() + 1));
                let (issue, sent) = if dead_before {
                    (FilesError::Unavailable, 0)
                } else {
                    (FilesError::Unconfirmed, 1)
                };
                assert_eq!(act(&mut files), Err(issue));
                assert_eq!(asked.get(), sent, "demandes de changement envoyées");
                assert_eq!(TOLD.get(), sent);
            }
        }
    }

    /// Un fichier créé avec son contenu ne remplace jamais rien, fichier ou
    /// dossier ; refusé, il ne laisse rien. Le nom peut être pris après la
    /// dernière question : le service seul en juge.
    #[test]
    fn a_file_created_with_its_content_never_replaces_anything() {
        /// Un autre programme crée `neuf` juste avant que le brouillon prenne
        /// ce nom.
        struct Raced(Loop);
        impl Link for Raced {
            type Error = ();
            fn call(
                &mut self,
                words: Words,
                data: &[u8],
                reply: &mut [u8; DATA_MAX],
            ) -> Result<(Words, usize), ()> {
                if matches!(Request::decode(words, data), Ok(Request::Rename { .. })) {
                    let mut other = ArdoiseFiles::new(Loop {
                        server: Rc::clone(&self.0.server),
                        down: Rc::default(),
                        syncs: Rc::default(),
                        caller: 1,
                    });
                    let _ = other.create_file("neuf");
                }
                self.0.call(words, data, reply)
            }
        }
        let (mut files, _) = world(true);
        files.create_with("neuf", b"moi").unwrap();
        assert_eq!(content(&mut files, "neuf"), b"moi");
        files.create_dir("dossier").unwrap();
        for taken in ["neuf", "Bienvenue.txt", "dossier"] {
            assert_eq!(files.create_with(taken, b"x"), Err(FilesError::Exists));
        }
        assert_eq!(content(&mut files, "neuf"), b"moi");
        assert_eq!(content(&mut files, "Bienvenue.txt"), b"bonjour");
        assert_eq!(names(&mut files, "dossier"), []);
        let long = "n".repeat(200);
        assert_eq!(files.create_with(&long, b"x"), Err(FilesError::BadName));
        assert_eq!(files.stat(&long), Err(FilesError::NotFound));

        let mut files = ArdoiseFiles::new(Raced(world_link()));
        let before = names(&mut files, "").len();
        assert_eq!(files.create_with("neuf", b"moi"), Err(FilesError::Exists));
        assert_eq!(content(&mut files, "neuf"), b"", "celui de l'autre");
        assert_eq!(names(&mut files, "").len(), before + 1, "aucun brouillon");

        let mut files = failing(|r| matches!(r, Request::Rename { .. }), true);
        assert_eq!(
            files.create_with("neuf", b"moi"),
            Err(FilesError::Unconfirmed)
        );
        let mut files = failing(|r| matches!(r, Request::Write { .. }), true);
        assert_eq!(
            files.create_with("neuf", b"moi"),
            Err(FilesError::Unavailable)
        );
        assert_eq!(files.stat("neuf"), Err(FilesError::NotFound));
    }

    /// L'enveloppe des images d'essai rend la main après chaque objet d'une
    /// copie en préparation, et seulement alors.
    #[test]
    fn the_test_wrapper_pauses_inside_a_copy_only() {
        std::thread_local!(static PAUSES: Cell<u32> = const { Cell::new(0) });
        let pauses = || PAUSES.with(Cell::get);
        let (files, _) = world(true);
        let mut files = PacedCopies::new(files, || PAUSES.with(|p| p.set(p.get() + 1)));
        files.create_dir("d").unwrap();
        files.create_with("d/a", b"a").unwrap();
        assert_eq!(pauses(), 0);
        files.create_dir("copie incomplète 0").unwrap();
        files.create_with("copie incomplète 0/a", b"a").unwrap();
        assert_eq!(pauses(), 2);
        assert_eq!(
            files.create_with("copie incomplète 0/a", b"b"),
            Err(FilesError::Exists)
        );
        assert_eq!(pauses(), 2, "rien de créé");
        assert_eq!(content(&mut files.inner, "copie incomplète 0/a"), b"a");
    }

    /// Un dossier vide qui porte le nom d'un brouillon est à quelqu'un, et se
    /// voit : ni un enregistrement ni une copie ne l'efface, sans que personne
    /// d'autre n'écrive. Un fichier de ce nom n'est qu'un reste d'une écriture
    /// interrompue : le service le retire, et l'enregistrement se fait.
    #[test]
    fn a_folder_named_like_a_draft_is_never_removed() {
        for made_with in [
            (|f: &mut ArdoiseFiles<Loop>| f.write("note.txt", b"x")) as fn(&mut _) -> _,
            |f| f.create_with("note.txt", b"x"),
        ] {
            let (mut files, _) = world(true);
            files.client.make_dir(b"note.txt.~sfs").unwrap();
            let before = names(&mut files, "");
            assert!(before.iter().any(|e| e.0 == "note.txt.~sfs"), "il se voit");
            assert_eq!(made_with(&mut files), Err(FilesError::Exists));
            assert_eq!(names(&mut files, ""), before);

            let (mut files, _) = world(true);
            let left = files.client.stage(b"note.txt").unwrap();
            assert_eq!(made_with(&mut files), Err(FilesError::Exists), "tenu");
            files.client.close(left.handle).unwrap();
            assert_eq!(made_with(&mut files), Ok(()));
            assert_eq!(content(&mut files, "note.txt"), b"x");
        }
    }

    /// Le bureau ne crée rien sous un nom que le service prend pour un
    /// brouillon : il l'effacerait.
    #[test]
    fn nothing_is_given_a_name_kept_for_drafts() {
        let (mut files, _) = world(true);
        files.create_dir("d").unwrap();
        let before = names(&mut files, "");
        for name in ["a.~sfs", ".~sfs", "d/a.~sfs"] {
            assert_eq!(files.create_file(name), Err(FilesError::BadName));
            assert_eq!(files.create_dir(name), Err(FilesError::BadName));
            assert_eq!(files.create_with(name, b"x"), Err(FilesError::BadName));
            assert_eq!(files.write(name, b"x"), Err(FilesError::BadName));
            assert_eq!(files.rename("d", name), Err(FilesError::BadName));
            assert_eq!(
                files.rename("Bienvenue.txt", name),
                Err(FilesError::BadName)
            );
        }
        assert_eq!(names(&mut files, ""), before);
        assert_eq!(names(&mut files, "d"), []);
        files.create_file("a.~sfs.txt").unwrap();
    }

    /// Une copie passe par « copie incomplète N », plus long que le nom
    /// voulu : dans un dossier de 105 octets elle se fait, de 106 non. Le
    /// refus vient avant toute écriture et sa cause est au journal.
    #[test]
    fn a_path_too_long_for_a_draft_is_refused_and_told() {
        std::thread_local!(static TOLD: RefCell<Vec<Vec<u8>>> = const { RefCell::new(Vec::new()) });
        let (files, _) = world(true);
        let mut files = files.telling(|line| TOLD.with_borrow_mut(|t| t.push(line.to_vec())));
        for (len, outcome) in [(105, Ok(())), (106, Err(FilesError::BadName))] {
            let dir = "d".repeat(len);
            files.create_dir(&dir).unwrap();
            let work = std::format!("{dir}/copie incomplète 0");
            assert_eq!(files.create_with(&work, b"x"), outcome, "{len}");
            assert_eq!(names(&mut files, &dir).len(), usize::from(outcome.is_ok()));
            // Le nom voulu, lui, tiendrait.
            assert_eq!(files.create_with(&std::format!("{dir}/x"), b"x"), Ok(()));
        }
        TOLD.with_borrow(|told| {
            assert_eq!(told.len(), 1);
            assert_eq!(
                told[0],
                b"files: path over 125 bytes, a file cannot be written there"
            );
        });
    }

    /// Le dossier à renommer n'a pas pu être jugé : rien n'est envoyé.
    #[test]
    fn a_rename_that_cannot_be_checked_is_not_sent() {
        struct Blind(Loop, Status, Rc<Cell<u32>>);
        impl Link for Blind {
            type Error = ();
            fn call(
                &mut self,
                words: Words,
                data: &[u8],
                reply: &mut [u8; DATA_MAX],
            ) -> Result<(Words, usize), ()> {
                match Request::decode(words, data) {
                    Ok(Request::StatPath { .. }) => {
                        return Reply::Refused(self.1).encode(reply).ok_or(());
                    }
                    Ok(Request::Rename { .. }) => self.2.set(self.2.get() + 1),
                    _ => {}
                }
                self.0.call(words, data, reply)
            }
        }
        for status in [Status::Io, Status::Limit, Status::Denied, Status::NotFound] {
            let sent = Rc::new(Cell::new(0));
            let mut files = ArdoiseFiles::new(Blind(world_link(), status, Rc::clone(&sent)));
            let outcome = files.rename("Documents", "Documents plus longs");
            assert_eq!(outcome, Err(refusal(Error::<()>::Refused(status))));
            assert_eq!(sent.get(), 0, "{status:?}");
        }
    }

    /// Un renommage refuse un nom pris, et tout dossier dont un descendant ne
    /// s'ouvrirait plus : rien n'est déplacé.
    #[test]
    fn a_rename_replaces_nothing_and_leaves_no_one_out_of_reach() {
        let (mut files, _) = world(true);
        files.create_with("a", b"a").unwrap();
        files.create_dir("d").unwrap();
        assert_eq!(files.rename("a", "Bienvenue.txt"), Err(FilesError::Exists));
        assert_eq!(files.rename("d", "a"), Err(FilesError::Exists));
        assert_eq!(content(&mut files, "Bienvenue.txt"), b"bonjour");

        let part = "p".repeat(60);
        let deep = std::format!("d/{part}/{part}/{part}");
        for end in [2 + 60, 2 + 121, 2 + 182] {
            files.create_dir(&deep[..end]).unwrap();
        }
        // 1 + 183 octets sous « d » : 71 pour le nouveau nom, pas 72.
        assert_eq!(files.rename("d", &"n".repeat(73)), Err(FilesError::BadName));
        assert!(files.stat(&deep).is_ok(), "rien n'a bougé");
        let last = "n".repeat(PATH_MAX - (deep.len() - 1));
        files.rename("d", &last).unwrap();
        let moved = std::format!("{last}{}", &deep[1..]);
        assert_eq!(moved.len(), PATH_MAX);
        assert!(files.stat(&moved).is_ok());
        // Plus court : rien à parcourir, tout reste atteignable.
        files.rename(&last, "d").unwrap();
        assert!(files.stat(&deep).is_ok());
    }

    /// Une demande partie, sa réponse perdue : en doute, et elle est faite.
    #[test]
    fn a_change_whose_answer_is_lost_is_in_doubt() {
        let mut files = failing(|r| matches!(r, Request::MakeDir { .. }), true);
        assert_eq!(files.create_dir("neuf"), Err(FilesError::Unconfirmed));
        assert!(files.stat("neuf").is_ok());
    }

    /// Un remplacement n'est en doute qu'à partir du renommage.
    #[test]
    fn a_write_is_in_doubt_only_once_its_draft_is_renamed() {
        type Step = fn(&Request<'_>) -> bool;
        let draft: [Step; 2] = [
            |r| matches!(r, Request::Open { flags, .. } if flags.contains(OpenFlags::WRITE)),
            |r| matches!(r, Request::Write { .. }),
        ];
        for step in draft {
            let mut files = failing(step, true);
            assert_eq!(
                files.write("Bienvenue.txt", b"neuf"),
                Err(FilesError::Unavailable)
            );
            assert_eq!(content(&mut files, "Bienvenue.txt"), b"bonjour");
            assert_eq!(names(&mut files, "").len(), 3, "aucun brouillon montré");
        }
        let last: [Step; 2] = [
            |r| matches!(r, Request::Rename { .. }),
            |r| matches!(r, Request::Sync),
        ];
        for step in last {
            let mut files = failing(step, true);
            assert_eq!(
                files.write("Bienvenue.txt", b"neuf"),
                Err(FilesError::Unconfirmed)
            );
            assert_eq!(content(&mut files, "Bienvenue.txt"), b"neuf");
        }
    }

    /// Fait, puis sa validation refusée : l'arrêt peut l'oublier.
    #[test]
    fn a_change_whose_validation_is_refused_is_unconfirmed_and_told() {
        struct Unsynced(Loop);
        impl Link for Unsynced {
            type Error = ();
            fn call(
                &mut self,
                words: Words,
                data: &[u8],
                reply: &mut [u8; DATA_MAX],
            ) -> Result<(Words, usize), ()> {
                if matches!(Request::decode(words, data), Ok(Request::Sync)) {
                    return Refusing(Status::Io).call(words, data, reply);
                }
                self.0.call(words, data, reply)
            }
        }
        std::thread_local!(static TOLD: Cell<u32> = const { Cell::new(0) });
        let mut files = ArdoiseFiles::new(Unsynced(world_link()))
            .telling(|_| TOLD.with(|t| t.set(t.get() + 1)));
        assert_eq!(files.create_dir("neuf"), Err(FilesError::Unconfirmed));
        assert!(files.stat("neuf").is_ok());
        assert_eq!(TOLD.with(Cell::get), 1);
        assert_eq!(files.create_dir("neuf"), Err(FilesError::Exists));
        assert_eq!(TOLD.with(Cell::get), 1, "un refus n'est pas un doute");
    }

    /// Le lien ordinaire d'un volume neuf.
    fn world_link() -> Loop {
        Loop {
            server: Rc::new(RefCell::new(volume_server(true))),
            down: Rc::default(),
            syncs: Rc::default(),
            caller: 1,
        }
    }

    /// Une demande qui change le volume.
    fn changes(request: &Request<'_>) -> bool {
        match request {
            Request::Open { flags, .. } => flags.contains(OpenFlags::WRITE),
            Request::Write { .. }
            | Request::Truncate { .. }
            | Request::MakeDir { .. }
            | Request::Rename { .. }
            | Request::Remove { .. }
            | Request::Sync => true,
            _ => false,
        }
    }

    #[test]
    fn the_partition_service_is_told_answering_locked_or_silent() {
        let (mut files, down) = world(true);
        assert_eq!(files.probe(), Probe::Answers);
        down.set(true);
        assert_eq!(files.probe(), Probe::Silent);
        assert_eq!(
            ArdoiseFiles::new(Refusing(Status::Locked)).probe(),
            Probe::Locked
        );
        assert_eq!(
            ArdoiseFiles::new(Refusing(Status::Corrupted)).probe(),
            Probe::Silent
        );
    }

    /// Demander si le volume est ouvert n'y prend rien, même quand la réponse se
    /// perd ; un refus n'est pas une absence.
    #[test]
    fn asking_whether_the_volume_is_open_leaves_nothing_open() {
        /// Le service fait la demande, la réponse n'arrive pas.
        struct Late<L>(L);
        impl<L: Link<Error = ()>> Link for Late<L> {
            type Error = ();
            fn call(
                &mut self,
                words: Words,
                data: &[u8],
                reply: &mut [u8; DATA_MAX],
            ) -> Result<(Words, usize), ()> {
                self.0.call(words, data, reply).and(Err(()))
            }
        }
        let server: Shared = Rc::new(RefCell::new(volume_server(true)));
        let link = || Loop {
            server: Rc::clone(&server),
            down: Rc::default(),
            syncs: Rc::default(),
            caller: 1,
        };
        let mut late = ArdoiseFiles::new(Late(link()));
        for _ in 0..2_000 {
            assert_eq!(late.access(), Access::Unknown);
        }
        let mut files = ArdoiseFiles::new(link());
        assert_eq!(files.access(), Access::Open);
        assert_eq!(files.probe(), Probe::Answers, "table des poignées pleine");
        let refusing = |status| ArdoiseFiles::new(Refusing(status)).access();
        assert_eq!(refusing(Status::Locked), Access::Locked);
        assert_eq!(refusing(Status::Io), Access::Unknown);
        assert_eq!(refusing(Status::TooManyHandles), Access::Unknown);
    }

    /// Relecture de Silex 0.45.0, m6 : l'arrêt sur un volume fermé ne dit
    /// pas « service gone ».
    #[test]
    fn the_last_commit_before_power_off_is_told_as_it_went() {
        assert_eq!(
            power_off_said(Ok(7)),
            "files committed before power off, generation 7"
        );
        assert_eq!(
            power_off_said(Err(FilesError::Locked)),
            "files not committed before power off: volume locked, nothing written to it"
        );
        for unknown in [FilesError::Unavailable, FilesError::Unconfirmed] {
            assert_eq!(
                power_off_said(Err(unknown)),
                "files not known committed before power off: no usable answer"
            );
        }
        assert_eq!(
            power_off_said(Err(FilesError::ReadOnly)),
            "files not committed before power off: refused (ReadOnly)"
        );
        let (mut files, _) = world(true);
        assert!(power_off_said(files.sync()).starts_with("files committed"));
    }

    /// Ce que l'explorateur, Réglages et le bandeau disent du volume, avant
    /// tout enregistrement : gardé, ou en mémoire, et pourquoi.
    #[test]
    fn each_volume_case_is_told_apart_and_says_nothing_is_kept() {
        use VolumeCase::*;
        let journal = |line: &str| std::format!("disk: x\n{line}\nbureau: y\n");
        assert_eq!(VolumeCase::of(Probe::Answers, ""), Kept);
        assert_eq!(VolumeCase::of(Probe::Locked, ""), Locked);
        assert_eq!(
            VolumeCase::of(
                Probe::Silent,
                &journal("fs: FAILED no partition granted, nothing written")
            ),
            Missing
        );
        assert_eq!(
            VolumeCase::of(
                Probe::Silent,
                &journal("fs: FAILED foreign partition refused, nothing written")
            ),
            Refused("elle porte un autre système")
        );
        assert_eq!(
            VolumeCase::of(
                Probe::Silent,
                &journal("fs: FAILED damaged Ardoise volume refused, never reformatted")
            ),
            Refused("volume abîmé, jamais reformaté")
        );
        assert_eq!(
            VolumeCase::of(
                Probe::Silent,
                &journal("fs: FAILED partition read-only, nothing written")
            ),
            Refused("disque en lecture seule")
        );
        assert_eq!(
            VolumeCase::of(Probe::Silent, &journal("fs: FAILED partition too small")),
            Refused("trop petite")
        );
        assert_eq!(
            VolumeCase::of(
                Probe::Silent,
                &journal("fs: FAILED disk not durable, not formatted")
            ),
            Refused("disque sans écriture durable")
        );
        assert_eq!(
            VolumeCase::of(Probe::Silent, &journal("fs: FAILED volume not mounted")),
            Refused("illisible")
        );
        // Une ligne d'un autre service ne compte pas.
        assert_eq!(
            VolumeCase::of(Probe::Silent, &journal("ext4: FAILED no disk")),
            Silent
        );
        assert_eq!(VolumeCase::of(Probe::Silent, ""), Silent);
        let kept = Kept.note();
        assert!(kept.contains("restent"), "{kept}");
        for case in [Missing, Refused("trop petite"), Silent] {
            let note = case.note();
            assert!(note.contains("rien n'est gardé au redémarrage"), "{note}");
            assert!(
                case.band().is_some() == matches!(case, Refused(_)),
                "{note}"
            );
            assert!(!case.on_partition(), "{note}");
        }
        // Verrouillée, la partition reste celle du bureau : le dialogue de
        // déverrouillage le dit, aucun bandeau, rien en mémoire.
        assert!(Kept.on_partition() && Locked.on_partition());
        assert_eq!(Locked.band(), None);
        let locked = Locked.note();
        assert!(locked.contains("verrouillée"), "{locked}");
        assert!(locked.contains("phrase secrète"), "{locked}");
        assert!(!locked.contains("rien n'est gardé"), "{locked}");
        // L'état des clés illisible : jamais « ouverte » ; la partition
        // reste celle du bureau, un bandeau le dit dès le démarrage, sans
        // demander de phrase ; « Réglages › Sécurité » relit l'état (le
        // lanceur n'a pas d'entrée « Déverrouillage » : la 0.45.0 y
        // renvoyait à tort).
        assert_eq!(VolumeCase::of(Probe::KeysUnread, ""), KeysUnread);
        assert!(KeysUnread.on_partition());
        let band = KeysUnread.band().unwrap();
        assert!(band.contains("illisible"), "{band}");
        assert!(band.contains("Réglages › Sécurité"), "{band}");
        assert!(!band.contains("lanceur"), "{band}");
        assert!(!band.contains("phrase"), "{band}");
        let unread = KeysUnread.note();
        assert!(unread.contains("fermée"), "{unread}");
        assert!(unread.contains("Réglages › Sécurité"), "{unread}");
        assert!(!unread.contains("lanceur"), "{unread}");
        assert!(!unread.contains("restent"), "{unread}");
        assert!(Refused("trop petite").note().contains("trop petite"));
        assert!(Missing.note().contains("Pas de partition"));
        assert_ne!(Silent.note(), Missing.note());
    }

    fn file(content: &[u8]) -> Entry {
        Entry::File(content.to_vec())
    }

    /// Un volume en mémoire : `home` donné en écriture (ou en lecture
    /// seule), avec `Bienvenue.txt`, `Documents/Ardoise.txt` et `Images/`.
    fn world(write: bool) -> (ArdoiseFiles<Loop>, Rc<Cell<bool>>) {
        let (files, down, _) = counted(write);
        (files, down)
    }

    /// Le serveur d'un volume en mémoire : `home` et ce qu'il porte.
    fn volume_server(write: bool) -> Server<ArdoiseVolume<MemDevice>> {
        let mut documents = Dir::new();
        documents
            .entries
            .insert(b"Ardoise.txt".to_vec(), file(&[b'a'; 600]));
        let mut home = Dir::new();
        home.entries
            .insert(b"Bienvenue.txt".to_vec(), file(b"bonjour"));
        home.entries
            .insert(b"Documents".to_vec(), Entry::Dir(documents));
        home.entries
            .insert(b"Images".to_vec(), Entry::Dir(Dir::new()));
        let mut root = Dir::new();
        root.entries.insert(b"home".to_vec(), Entry::Dir(home));
        let mut device = MemDevice::new(1024);
        let options = BuildOptions {
            total_blocks: 1024,
            uuid: [7; 16],
            time: 1,
            reserved_blocks: None,
        };
        build(&mut device, &root, &options).unwrap();
        let writer = FsWriter::mount(device, WriteOptions::default()).unwrap();
        let mut server = Server::new(ArdoiseVolume::new(writer));
        server.grant_others(b"home", write).unwrap();
        server
    }

    /// [`world`], et le compte des validations demandées au service.
    fn counted(write: bool) -> (ArdoiseFiles<Loop>, Rc<Cell<bool>>, Rc<Cell<u32>>) {
        link_to(volume_server(write))
    }

    /// Le client ordinaire (étiquette 1) d'un serveur.
    fn link_to(
        server: Server<ArdoiseVolume<MemDevice>>,
    ) -> (ArdoiseFiles<Loop>, Rc<Cell<bool>>, Rc<Cell<u32>>) {
        let down = Rc::new(Cell::new(false));
        let syncs = Rc::new(Cell::new(0));
        let link = Loop {
            server: Rc::new(RefCell::new(server)),
            down: Rc::clone(&down),
            syncs: Rc::clone(&syncs),
            caller: 1,
        };
        (ArdoiseFiles::new(link), down, syncs)
    }

    fn names(files: &mut impl Files, dir: &str) -> Vec<(String, FileKind, u64)> {
        let mut out = Vec::new();
        files
            .list(dir, &mut |name, meta| {
                out.push((String::from(name), meta.kind, meta.size));
                true
            })
            .unwrap();
        out
    }

    #[test]
    fn a_directory_is_listed_with_kinds_and_sizes() {
        let (mut files, _) = world(true);
        let listed = names(&mut files, "");
        let kinds: Vec<(&str, FileKind)> = listed.iter().map(|e| (e.0.as_str(), e.1)).collect();
        assert_eq!(
            kinds,
            [
                ("Bienvenue.txt", FileKind::File),
                ("Documents", FileKind::Dir),
                ("Images", FileKind::Dir),
            ]
        );
        assert_eq!(listed[0].2, 7);
        assert_eq!(
            names(&mut files, "Documents"),
            [(String::from("Ardoise.txt"), FileKind::File, 600)]
        );
        assert_eq!(names(&mut files, "Images"), []);
    }

    #[test]
    fn a_listing_stops_when_asked_and_refuses_what_is_not_a_directory() {
        let (mut files, _) = world(true);
        let mut seen = 0;
        files
            .list("", &mut |_, _| {
                seen += 1;
                false
            })
            .unwrap();
        assert_eq!(seen, 1);
        let mut none = |_: &str, _: Meta| true;
        assert_eq!(files.list("absent", &mut none), Err(FilesError::NotFound));
        assert_eq!(
            files.list("Bienvenue.txt", &mut none),
            Err(FilesError::NotDir)
        );
        assert_eq!(files.list("../home", &mut none), Err(FilesError::BadName));
    }

    #[test]
    fn metadata_and_content_are_read_past_one_message() {
        let (mut files, _) = world(true);
        assert_eq!(
            files.stat("Documents/Ardoise.txt"),
            Ok(Meta {
                kind: FileKind::File,
                size: 600
            })
        );
        assert_eq!(files.stat("Documents").map(|m| m.kind), Ok(FileKind::Dir));
        assert_eq!(files.stat("absent"), Err(FilesError::NotFound));
        let mut out = [0u8; 1024];
        assert_eq!(files.read("Documents/Ardoise.txt", 0, &mut out), Ok(600));
        assert!(out[..600].iter().all(|b| *b == b'a'));
        assert_eq!(files.read("Documents/Ardoise.txt", 590, &mut out), Ok(10));
        assert_eq!(files.read("Documents/Ardoise.txt", 600, &mut out), Ok(0));
        assert_eq!(files.read("Bienvenue.txt", 3, &mut out[..2]), Ok(2));
        assert_eq!(&out[..2], b"jo");
        assert_eq!(files.read("Documents", 0, &mut out), Err(FilesError::IsDir));
        assert_eq!(files.read("absent", 0, &mut out), Err(FilesError::NotFound));
    }

    #[test]
    fn files_and_directories_are_created_renamed_and_removed() {
        let (mut files, _) = world(true);
        assert_eq!(files.create_dir("Essai"), Ok(()));
        assert_eq!(files.create_dir("Essai"), Err(FilesError::Exists));
        assert_eq!(files.create_file("Essai/note.txt"), Ok(()));
        assert_eq!(files.create_file("Essai/note.txt"), Err(FilesError::Exists));
        assert_eq!(
            names(&mut files, "Essai"),
            [(String::from("note.txt"), FileKind::File, 0)]
        );
        assert_eq!(files.remove("Essai"), Err(FilesError::NotEmpty));
        // Renommer ne remplace jamais.
        assert_eq!(
            files.rename("Essai/note.txt", "Bienvenue.txt"),
            Err(FilesError::Exists)
        );
        assert_eq!(files.rename("Essai/note.txt", "Essai/autre.txt"), Ok(()));
        assert_eq!(files.remove("Essai/autre.txt"), Ok(()));
        assert_eq!(files.remove("Essai"), Ok(()));
        assert_eq!(files.remove("Essai"), Err(FilesError::NotFound));
        assert_eq!(files.create_dir("a/../b"), Err(FilesError::BadName));
        // Aucune poignée ne reste prise : bien plus d'appels que le service
        // n'en tient ouvertes.
        for _ in 0..64 {
            names(&mut files, "");
            let _ = files.read("Bienvenue.txt", 0, &mut [0u8; 4]);
        }
        assert_eq!(names(&mut files, "").len(), 3);
    }

    fn content(files: &mut impl Files, path: &str) -> Vec<u8> {
        let mut out = std::vec![0u8; 4096];
        let read = files.read(path, 0, &mut out).unwrap();
        out.truncate(read);
        out
    }

    #[test]
    fn a_whole_content_is_written_created_replaced_and_shortened() {
        let (mut files, _) = world(true);
        // Fichier absent : créé.
        assert_eq!(files.write("note.txt", b"premier jet"), Ok(()));
        assert_eq!(content(&mut files, "note.txt"), b"premier jet");
        // Contenu de plus d'un message, dans un sous-dossier.
        let long: Vec<u8> = (0..1000u32).map(|i| b'a' + (i % 26) as u8).collect();
        assert_eq!(files.write("Documents/long.txt", &long), Ok(()));
        assert_eq!(content(&mut files, "Documents/long.txt"), long);
        // Un contenu plus court remplace tout : rien ne reste de l'ancien.
        assert_eq!(files.write("Documents/long.txt", b"court"), Ok(()));
        assert_eq!(content(&mut files, "Documents/long.txt"), b"court");
        assert_eq!(files.stat("Documents/long.txt").map(|m| m.size), Ok(5));
        // Un fichier existant est remplacé, un contenu vide le vide.
        assert_eq!(files.write("Bienvenue.txt", b""), Ok(()));
        assert_eq!(files.stat("Bienvenue.txt").map(|m| m.size), Ok(0));
        // Aucune poignée ne reste prise.
        for _ in 0..64 {
            assert_eq!(files.write("note.txt", b"encore"), Ok(()));
        }
        assert_eq!(content(&mut files, "note.txt"), b"encore");
    }

    #[test]
    fn a_write_is_refused_by_name_for_what_cannot_take_it() {
        let (mut files, down) = world(true);
        assert_eq!(files.write("Documents", b"x"), Err(FilesError::IsDir));
        assert_eq!(
            files.write("absent/note.txt", b"x"),
            Err(FilesError::NotFound)
        );
        assert_eq!(files.write("a/../b", b"x"), Err(FilesError::BadName));
        // Plus que le volume ne porte : plein, et la suite marche encore.
        let huge = std::vec![b'z'; 8 << 20];
        assert_eq!(files.write("gros.bin", &huge), Err(FilesError::Full));
        // Rien ne reste de l'écriture refusée, ni fichier ni brouillon : le
        // volume n'est pas plein.
        assert_eq!(files.stat("gros.bin"), Err(FilesError::NotFound));
        assert_eq!(names(&mut files, "").len(), 3);
        // Un chemin trop long pour qu'un brouillon tienne à côté.
        let long = "x".repeat(200);
        assert_eq!(files.write(&long, b"x"), Err(FilesError::BadName));
        assert_eq!(files.write("petit.txt", b"ok"), Ok(()));
        assert_eq!(content(&mut files, "petit.txt"), b"ok");
        down.set(true);
        assert_eq!(files.write("petit.txt", b"x"), Err(FilesError::Unavailable));
        down.set(false);
        assert_eq!(content(&mut files, "petit.txt"), b"ok");

        let (mut files, _) = world(false);
        assert_eq!(files.write("Bienvenue.txt", b"x"), Err(FilesError::Denied));
        assert_eq!(files.write("neuf.txt", b"x"), Err(FilesError::Denied));
        assert_eq!(content(&mut files, "Bienvenue.txt"), b"bonjour");
    }

    #[test]
    fn a_write_refused_on_the_way_leaves_the_old_content() {
        let (mut files, down) = world(true);
        assert_eq!(files.write("note.txt", b"ancien texte"), Ok(()));
        // Le volume est rempli à la demande de l'essai, par le nom convenu.
        let mut files = FillOnDemand::new(files);
        assert_eq!(files.create_dir("Images/autre"), Ok(()));
        assert_eq!(files.write("note.txt", b"encore de la place"), Ok(()));
        assert_eq!(files.write("note.txt", b"ancien texte"), Ok(()));
        assert_eq!(files.create_dir(FILL_TRIGGER), Err(FilesError::Full));
        // Même un texte court ne passe plus, et l'ancien est intact.
        assert_eq!(
            files.write("note.txt", b"nouveau texte, deux lignes\nau moins"),
            Err(FilesError::Full)
        );
        assert_eq!(content(&mut files, "note.txt"), b"ancien texte");
        assert_eq!(files.write("neuf.txt", b"x"), Err(FilesError::Full));
        assert_eq!(files.stat("neuf.txt"), Err(FilesError::NotFound));
        // Aucun brouillon ne traîne à côté du fichier.
        let listed = names(&mut files, "");
        assert!(listed.iter().all(|e| !e.0.ends_with("sfs")), "{listed:?}");
        // Un service mort en route : l'ancien contenu est encore là au retour.
        down.set(true);
        assert_eq!(files.write("note.txt", b"x"), Err(FilesError::Unavailable));
        down.set(false);
        assert_eq!(content(&mut files, "note.txt"), b"ancien texte");
    }

    #[test]
    fn a_read_only_volume_denies_and_a_dead_service_is_unavailable_then_found_again() {
        let (mut files, _) = world(false);
        assert_eq!(files.create_dir("Essai"), Err(FilesError::Denied));
        assert_eq!(files.create_file("x"), Err(FilesError::Denied));
        assert_eq!(files.remove("Bienvenue.txt"), Err(FilesError::Denied));
        assert_eq!(names(&mut files, "").len(), 3);

        let (mut files, down) = world(true);
        down.set(true);
        let mut none = |_: &str, _: Meta| true;
        assert_eq!(files.list("", &mut none), Err(FilesError::Unavailable));
        assert_eq!(files.stat("Bienvenue.txt"), Err(FilesError::Unavailable));
        assert_eq!(files.create_dir("Essai"), Err(FilesError::Unavailable));
        down.set(false);
        assert_eq!(names(&mut files, "").len(), 3);
    }

    /// Chaque refus du service a sa phrase pour l'explorateur : le quota
    /// épuisé et le volume en lecture seule ne se confondent ni avec le
    /// volume plein ni avec l'accès refusé (Jaspe 0.68.0).
    #[test]
    fn each_refusal_of_the_service_reaches_the_desktop_with_its_own_meaning() {
        let heard = |status| refusal::<()>(Error::Refused(status));
        assert_eq!(heard(Status::NoSpace), FilesError::Full);
        assert_eq!(heard(Status::QuotaExceeded), FilesError::QuotaExceeded);
        assert_eq!(heard(Status::ReadOnly), FilesError::ReadOnly);
        assert_eq!(heard(Status::Denied), FilesError::Denied);
        let texts = [
            FilesError::Full,
            FilesError::QuotaExceeded,
            FilesError::ReadOnly,
            FilesError::Denied,
        ]
        .map(FilesError::text);
        for (at, text) in texts.iter().enumerate() {
            assert!(!texts[..at].contains(text), "{text}");
        }
    }

    /// Chaque `Status` d'Ardoise 0.21.0 a son sens pour l'explorateur
    /// (Jaspe 0.69.0) : un fichier au-delà des limites du format ne tient
    /// pas sur le volume, un déplacement interdit ou une phrase fausse sont
    /// des refus ; le volume verrouillé est dit tel (Jaspe 0.70.0), abîmé
    /// ou sans aléa il ne sert pas. Le pont n'a plus de bras par
    /// défaut : un `Status` neuf ne compile pas sans son sens.
    #[test]
    fn every_status_of_ardoise_0_21_has_an_explicit_meaning() {
        let heard = |status| refusal::<()>(Error::Refused(status));
        for (status, meaning) in [
            (Status::NotFound, FilesError::NotFound),
            (Status::Exists, FilesError::Exists),
            (Status::NotADirectory, FilesError::NotDir),
            (Status::NotAFile, FilesError::IsDir),
            (Status::NotEmpty, FilesError::NotEmpty),
            (Status::InvalidName, FilesError::BadName),
            (Status::NoSpace, FilesError::Full),
            (Status::TooLarge, FilesError::Full),
            (Status::QuotaExceeded, FilesError::QuotaExceeded),
            (Status::ReadOnly, FilesError::ReadOnly),
            (Status::Denied, FilesError::Denied),
            (Status::InvalidMove, FilesError::Denied),
            (Status::BadSecret, FilesError::Denied),
            (Status::Locked, FilesError::Locked),
            (Status::Integrity, FilesError::Unavailable),
            (Status::Corrupted, FilesError::Unavailable),
            (Status::Io, FilesError::Unavailable),
            (Status::NoEntropy, FilesError::NoEntropy),
            (Status::Unsupported, FilesError::Unavailable),
            (Status::Limit, FilesError::Unavailable),
            (Status::TooManyHandles, FilesError::Unavailable),
            (Status::BadHandle, FilesError::Unavailable),
            (Status::BadRequest, FilesError::Unavailable),
            (Status::NotALink, FilesError::Unavailable),
        ] {
            assert_eq!(heard(status), meaning, "{status:?}");
        }
    }

    /// Image d'essai : un dossier « essai-quota » épuise la part du
    /// client ; ce qui crée ou écrit est ensuite refusé par le quota, ce
    /// qui lit, défait ou renomme passe encore.
    #[test]
    fn the_quota_trigger_spends_the_share_without_touching_the_rest() {
        let (files, _) = world(true);
        let mut files = FillOnDemand::new(files);
        assert_eq!(files.create_file("avant.txt"), Ok(()));
        assert_eq!(files.create_dir(QUOTA_TRIGGER), Ok(()));
        for refused in [
            files.create_file("apres.txt"),
            files.create_dir("Autre"),
            files.write("avant.txt", b"x"),
        ] {
            assert_eq!(refused, Err(FilesError::QuotaExceeded));
        }
        assert_eq!(files.stat("apres.txt"), Err(FilesError::NotFound));
        assert_eq!(files.rename("avant.txt", "renomme.txt"), Ok(()));
        assert_eq!(files.remove("renomme.txt"), Ok(()));
        assert_eq!(names(&mut files, "").len(), 4);
    }

    /// Le quota du vrai service : un client dont la part est épuisée reçoit
    /// `QuotaExceeded` d'Ardoise, et l'explorateur en tire sa phrase, qui
    /// n'est ni celle du volume plein ni celle de l'accès refusé.
    #[test]
    fn a_real_quota_refusal_reaches_the_desktop_as_its_own_sentence() {
        use ardoise_serve::{Admission, Quota, Space};
        let mut server = volume_server(true);
        let table = [Admission {
            caller: 1,
            name: b"bureau",
            space: Space::Shared,
            quota: Quota {
                bytes: 64 * 1024,
                objects: 12,
            },
            adopt: Vec::new(),
            keys: false,
        }];
        server.admit(&table[0], 2).unwrap();
        assert_eq!(server.account(&table, 2).len(), 1);
        server.commit().unwrap();
        let (mut files, _, _) = link_to(server);
        let mut last = Ok(());
        for rank in 0..64 {
            last = files.create_file(&std::format!("copie-{rank}.txt"));
            if last.is_err() {
                break;
            }
        }
        assert_eq!(last, Err(FilesError::QuotaExceeded));
        assert_eq!(
            FilesError::QuotaExceeded.text(),
            "Votre part de place est épuisée : supprimez des fichiers, puis recommencez."
        );
        // Une part épuisée ne coupe pas le service : on lit encore.
        assert_eq!(content(&mut files, "Bienvenue.txt"), b"bonjour");
    }

    /// Sur la partition d'essai, ce qu'un client a fait n'est gardé à
    /// l'arrêt que validé : chaque changement l'est avant d'être rendu, un
    /// refus ne demande rien, une lecture non plus.
    #[test]
    fn every_change_is_committed_before_it_is_acknowledged() {
        let (mut files, _, syncs) = counted(true);
        assert_eq!(files.create_dir("Essai"), Ok(()));
        assert_eq!(syncs.get(), 1);
        assert_eq!(files.create_file("Essai/note.txt"), Ok(()));
        assert_eq!(syncs.get(), 2);
        assert_eq!(files.rename("Essai/note.txt", "Essai/autre.txt"), Ok(()));
        assert_eq!(syncs.get(), 3);
        assert_eq!(files.write("Essai/autre.txt", b"bonjour"), Ok(()));
        assert_eq!(syncs.get(), 4);
        assert_eq!(files.remove("Essai/autre.txt"), Ok(()));
        assert_eq!(syncs.get(), 5);
        assert_eq!(files.create_dir("Essai"), Err(FilesError::Exists));
        assert_eq!(files.create_file("Bienvenue.txt"), Err(FilesError::Exists));
        assert_eq!(files.rename("absent", "x"), Err(FilesError::NotFound));
        assert_eq!(files.remove("absent"), Err(FilesError::NotFound));
        names(&mut files, "");
        let _ = files.read("Bienvenue.txt", 0, &mut [0u8; 4]);
        assert_eq!(syncs.get(), 5);
    }

    #[test]
    fn a_sync_gives_the_generation_and_the_service_is_probed() {
        let (mut files, down, syncs) = counted(true);
        assert!(files.answers());
        assert_eq!(syncs.get(), 0, "sonder ne valide rien");
        let before = files.sync().unwrap();
        assert_eq!(files.create_dir("Essai"), Ok(()));
        assert!(files.sync().unwrap() > before);
        down.set(true);
        assert!(!files.answers());
        assert_eq!(files.sync(), Err(FilesError::Unavailable));
    }

    /// Un volume d'avant Ardoise 0.17.0 (`home/.reseau`) servi avec la table
    /// de l'assemblage : le fichier passe dans `prive/reseau`, et le bureau,
    /// client `partage`, ne l'atteint par aucun des chemins de la sonde ;
    /// `reseau` le lit à sa racine.
    #[test]
    fn the_desktop_never_reaches_the_network_private_folder() {
        let mut home = Dir::new();
        home.entries.insert(
            b".reseau".to_vec(),
            file(b"ssid=Maison\npsk=cle-de-maison\n"),
        );
        home.entries
            .insert(b"Bienvenue.txt".to_vec(), file(b"bonjour"));
        let mut root = Dir::new();
        root.entries.insert(b"home".to_vec(), Entry::Dir(home));
        let mut device = MemDevice::new(1024);
        let options = BuildOptions {
            total_blocks: 1024,
            uuid: [7; 16],
            time: 1,
            reserved_blocks: None,
        };
        build(&mut device, &root, &options).unwrap();
        let writer = FsWriter::mount(device, WriteOptions::default()).unwrap();
        let mut server = Server::new(ArdoiseVolume::new(writer));
        let table = ardoise_serve::parse_table(
            b"1:bureau:partage:2G/200000;2:reseau:prive:256K/32:.reseau",
        )
        .unwrap();
        for client in &table {
            server.admit(client, 1_000).unwrap();
            for name in &client.adopt {
                server.adopt(client.caller, name, 1_000).unwrap();
            }
        }
        // Comme `ardoised` : les comptes vérifiés (Ardoise 0.21.4 répond
        // `Denied` à un client sans compte vérifié).
        for accounted in server.account(&table, 1_000) {
            accounted.result.unwrap();
        }
        server.commit().unwrap();
        let server = Rc::new(RefCell::new(server));
        let link = |caller| Loop {
            server: Rc::clone(&server),
            down: Rc::new(Cell::new(false)),
            syncs: Rc::new(Cell::new(0)),
            caller,
        };
        let mut desk = ArdoiseFiles::new(link(1));
        let lines = private_probe(&mut desk);
        assert_eq!(lines.len(), PRIVATE_PROBES.len() + 1);
        for line in &lines {
            assert!(!line.starts_with("FAILED"), "{line}");
        }
        let mut network = ArdoiseFiles::new(link(2));
        assert_eq!(
            content(&mut network, ".reseau"),
            b"ssid=Maison\npsk=cle-de-maison\n"
        );
        // Sans table, le même bureau verrait le fichier : la sonde le dit.
        let (mut shared, _) = world(true);
        shared.write(".reseau", b"x").unwrap();
        assert!(
            private_probe(&mut shared)
                .iter()
                .any(|l| l.starts_with("FAILED"))
        );
    }
}
