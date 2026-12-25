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

use ardoise_proto::{Client, Error, Kind, Link, Metadata, NAME_MAX, OpenFlags, Status};
use jaspe_bureau::{FileKind, Files, FilesError, Meta};

/// L'explorateur de Jaspe servi par un service de fichiers d'Ardoise.
#[derive(Debug)]
pub struct ArdoiseFiles<L> {
    client: Client<L>,
}

impl<L: Link> ArdoiseFiles<L> {
    /// Sur ce lien vers le service.
    #[must_use]
    pub const fn new(link: L) -> Self {
        Self {
            client: Client::new(link),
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

    /// Le service sert-il son volume, même verrouillé ? Faux : personne ne
    /// répond ; `None` : il répond autre chose. Rien n'est ouvert : une
    /// réponse perdue à l'échéance ne laisse pas de poignée au service.
    pub fn serves(&mut self) -> Option<bool> {
        match self.client.stat_path(b"") {
            Ok(_) | Err(Error::Refused(Status::Locked)) => Some(true),
            Err(Error::Link(_)) => Some(false),
            Err(_) => None,
        }
    }

    /// Demande au volume de valider ce qu'il a reçu ; rend la génération
    /// validée.
    ///
    /// # Errors
    /// Le refus du service, ou [`FilesError::Unavailable`] s'il ne répond
    /// pas.
    pub fn sync(&mut self) -> Result<u64, FilesError> {
        self.client.sync().map_err(refusal)
    }

    /// Valide un changement qui vient de réussir.
    fn commit(&mut self) -> Result<(), FilesError> {
        self.sync().map(|_| ())
    }
}

/// Ce que le bureau dit au journal de la dernière validation avant l'arrêt
/// (relecture de Silex 0.45.0, m6) : validée, refusée parce que le volume
/// est fermé (rien n'a pu y être écrit), refusée d'une autre raison, ou
/// service parti.
#[must_use]
pub fn power_off_said(outcome: Result<u64, FilesError>) -> alloc::string::String {
    match outcome {
        Ok(generation) => {
            alloc::format!("files committed before power off, generation {generation}")
        }
        Err(FilesError::Locked) => alloc::string::String::from(
            "files not committed before power off: volume locked, nothing written to it",
        ),
        Err(FilesError::Unavailable) => {
            alloc::string::String::from("files not committed before power off: service gone")
        }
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
        // Lien coupé ou réponse hors protocole : le service n'est pas là.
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

impl<L: Link> Files for ArdoiseFiles<L> {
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

    /// Le contenu est remplacé d'un coup (`Client::replace` : un brouillon
    /// à côté, renommé par-dessus) : après un refus en route, le nom désigne
    /// encore l'ancien contenu, ou rien s'il n'y en avait pas. Le volume est
    /// ensuite prié de garder ce qu'il a reçu ; un dossier est refusé par
    /// son nom avant toute écriture.
    fn write(&mut self, path: &str, data: &[u8]) -> Result<(), FilesError> {
        if let Ok(meta) = self.client.stat_path(path.as_bytes())
            && meta.kind == Kind::Directory
        {
            return Err(FilesError::IsDir);
        }
        self.client
            .replace(path.as_bytes(), data)
            .map_err(refusal)?;
        self.commit()
    }

    fn create_file(&mut self, path: &str) -> Result<(), FilesError> {
        let flags = OpenFlags::CREATE
            .union(OpenFlags::EXCLUSIVE)
            .union(OpenFlags::WRITE);
        let opened = self.client.open(path.as_bytes(), flags).map_err(refusal)?;
        let _ = self.client.close(opened.handle);
        self.commit()
    }

    fn create_dir(&mut self, path: &str) -> Result<(), FilesError> {
        self.client.make_dir(path.as_bytes()).map_err(refusal)?;
        self.commit()
    }

    fn rename(&mut self, from: &str, to: &str) -> Result<(), FilesError> {
        self.client
            .rename(from.as_bytes(), to.as_bytes(), false)
            .map_err(refusal)?;
        self.commit()
    }

    fn remove(&mut self, path: &str) -> Result<(), FilesError> {
        self.client.remove(path.as_bytes()).map_err(refusal)?;
        self.commit()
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
    use ardoise_proto::{DATA_MAX, Reply, Request, Words};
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

    /// Demander si le service sert n'y prend rien, même quand la réponse se
    /// perd ; un refus n'est pas une absence.
    #[test]
    fn asking_whether_the_service_serves_leaves_nothing_open() {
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
            assert_eq!(late.serves(), Some(false));
        }
        let mut files = ArdoiseFiles::new(link());
        assert_eq!(files.serves(), Some(true));
        assert_eq!(files.probe(), Probe::Answers, "table des poignées pleine");
        let refusing = |status| ArdoiseFiles::new(Refusing(status)).serves();
        assert_eq!(refusing(Status::Locked), Some(true));
        assert_eq!(refusing(Status::Io), None);
        assert_eq!(refusing(Status::TooManyHandles), None);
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
        assert_eq!(
            power_off_said(Err(FilesError::Unavailable)),
            "files not committed before power off: service gone"
        );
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
