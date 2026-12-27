//! Le retour d'une image d'essai lancée sans personne au clavier : le
//! journal du noyau gardé dans un fichier de la partition d'essai, puis la
//! machine redémarrée après un délai fixe (processus `retourd`, jamais dans
//! l'image livrée ni sur la clé).
//!
//! Le fichier est réécrit dès que le journal a grandi : une machine arrêtée
//! au bouton avant la fin garde ce qui était écrit. Chaque démarrage prend un
//! nom neuf, rien n'est remplacé ; au-delà de [`FILES_MAX`], plus rien n'est
//! gardé et c'est dit.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use jaspe_bureau::terminal::Journal;
use jaspe_bureau::{Files, FilesError};

use crate::files::Access;

/// Durée de l'essai, du départ du service au redémarrage (ns).
pub const REBOOT_AFTER_NS: u64 = 120_000_000_000;
/// Entre deux lectures du journal (ns).
pub const PERIOD_NS: u64 = 5_000_000_000;
/// Octets du journal gardés, au plus.
pub const KEPT_MAX: usize = 128 << 10;
/// Fichiers gardés, au plus : un par démarrage.
pub const FILES_MAX: u32 = 8;
/// Dossier privé de `retourd` sur le volume, vu de l'hôte.
pub const FOLDER: &str = "prive/retour";

/// Le nom du `n`-ième fichier dans le dossier privé.
#[must_use]
pub fn file_name(n: u32) -> String {
    format!("journal-{n}.txt")
}

/// Le temps qu'un appel peut attendre : `patience`, sans dépasser la fin de
/// l'essai.
#[must_use]
pub fn within(patience: u64, now: u64, end: u64) -> u64 {
    patience.min(end.saturating_sub(now))
}

/// Le journal gardé, et le fichier où il va.
#[derive(Debug, Default)]
pub struct Recorder {
    kept: Vec<u8>,
    /// Le nom pris, une fois le premier enregistrement parti.
    name: Option<String>,
    /// Octets de `kept` que le fichier porte.
    saved: usize,
    /// La dernière ligne dite : la même n'est pas répétée.
    told: String,
}

impl Recorder {
    /// Lit la suite du journal, au plus [`KEPT_MAX`] octets en tout.
    pub fn read(&mut self, journal: &mut dyn Journal) {
        let mut chunk = [0u8; 1024];
        while self.kept.len() < KEPT_MAX {
            let room = chunk.len().min(KEPT_MAX - self.kept.len());
            let len = journal.read(chunk.get_mut(..room).unwrap_or_default());
            if len == 0 {
                return;
            }
            self.kept
                .extend_from_slice(chunk.get(..len).unwrap_or_default());
        }
    }

    /// Met dans le fichier ce qui n'y est pas encore ; rend la ligne à dire
    /// quand l'issue change.
    pub fn save(&mut self, access: Access, files: &mut dyn Files) -> Option<String> {
        let line = match access {
            Access::Locked => String::from("journal not kept: the volume is locked"),
            Access::Unknown => String::from("journal not kept: no volume answers"),
            Access::Open if self.saved == self.kept.len() => return None,
            Access::Open => match self.write(files) {
                Ok(()) => {
                    self.saved = self.kept.len();
                    format!(
                        "journal kept in {FOLDER}/{}",
                        self.name.as_deref().unwrap_or_default()
                    )
                }
                Err(FilesError::Exists) => format!("journal not kept: {FILES_MAX} files already"),
                Err(error) => format!("journal not kept: {error:?}"),
            },
        };
        if line == self.told {
            return None;
        }
        self.told.clone_from(&line);
        Some(line)
    }

    fn write(&mut self, files: &mut dyn Files) -> Result<(), FilesError> {
        if let Some(name) = &self.name {
            return files.write(name, &self.kept);
        }
        for n in 1..=FILES_MAX {
            let name = file_name(n);
            match files.create_with(&name, &self.kept) {
                Err(FilesError::Exists) => {}
                // Sans réponse, le fichier peut être là : il est à nous, et
                // l'enregistrement suivant le réécrit.
                made @ (Ok(()) | Err(FilesError::Unconfirmed)) => {
                    self.name = Some(name);
                    return made;
                }
                refused => return refused,
            }
        }
        Err(FilesError::Exists)
    }
}

#[cfg(test)]
mod tests {
    extern crate std;

    use std::collections::BTreeMap;
    use std::string::ToString;
    use std::vec;

    use jaspe_bureau::Meta;

    use super::*;

    /// Un journal qui rend `0` d'octets en octets, puis rien.
    struct Text(Vec<u8>);

    impl Journal for Text {
        fn read(&mut self, out: &mut [u8]) -> usize {
            let len = out.len().min(self.0.len());
            out[..len].copy_from_slice(&self.0[..len]);
            self.0.drain(..len);
            len
        }
    }

    /// Un dossier : ses fichiers, et le refus des écritures à venir.
    #[derive(Default)]
    struct Folder {
        files: BTreeMap<String, Vec<u8>>,
        refusal: Option<FilesError>,
        writes: usize,
    }

    impl Files for Folder {
        fn list(
            &mut self,
            _: &str,
            _: &mut dyn FnMut(&str, Meta) -> bool,
        ) -> Result<(), FilesError> {
            Err(FilesError::Unavailable)
        }
        fn stat(&mut self, _: &str) -> Result<Meta, FilesError> {
            Err(FilesError::Unavailable)
        }
        fn read(&mut self, _: &str, _: u64, _: &mut [u8]) -> Result<usize, FilesError> {
            Err(FilesError::Unavailable)
        }
        fn write(&mut self, path: &str, data: &[u8]) -> Result<(), FilesError> {
            if let Some(error) = self.refusal {
                return Err(error);
            }
            self.writes += 1;
            self.files.insert(path.to_string(), data.to_vec());
            Ok(())
        }
        fn create_with(&mut self, path: &str, data: &[u8]) -> Result<(), FilesError> {
            if self.files.contains_key(path) {
                return Err(FilesError::Exists);
            }
            self.write(path, data)
        }
        fn create_file(&mut self, _: &str) -> Result<(), FilesError> {
            Err(FilesError::Unavailable)
        }
        fn create_dir(&mut self, _: &str) -> Result<(), FilesError> {
            Err(FilesError::Unavailable)
        }
        fn rename(&mut self, _: &str, _: &str) -> Result<(), FilesError> {
            Err(FilesError::Unavailable)
        }
        fn remove(&mut self, _: &str) -> Result<(), FilesError> {
            Err(FilesError::Unavailable)
        }
    }

    #[test]
    fn the_file_follows_the_journal_and_is_said_once() {
        let (mut recorder, mut folder) = (Recorder::default(), Folder::default());
        recorder.read(&mut Text(b"un\n".to_vec()));
        assert_eq!(
            recorder.save(Access::Open, &mut folder).unwrap(),
            "journal kept in prive/retour/journal-1.txt"
        );
        // Rien de neuf : rien n'est écrit.
        assert_eq!(recorder.save(Access::Open, &mut folder), None);
        assert_eq!(folder.writes, 1);
        recorder.read(&mut Text(b"deux\n".to_vec()));
        assert_eq!(recorder.save(Access::Open, &mut folder), None);
        assert_eq!(folder.files["journal-1.txt"], b"un\ndeux\n");
        assert_eq!(folder.files.len(), 1);
    }

    /// Un démarrage ne remplace jamais le journal d'un autre.
    #[test]
    fn each_start_takes_a_new_name_until_there_are_too_many() {
        let mut folder = Folder::default();
        for n in 1..=FILES_MAX {
            let mut recorder = Recorder::default();
            recorder.read(&mut Text(vec![b'0'; n as usize]));
            assert!(recorder.save(Access::Open, &mut folder).is_some());
        }
        let before = folder.files.clone();
        assert_eq!(before.len(), FILES_MAX as usize);
        let mut recorder = Recorder::default();
        recorder.read(&mut Text(b"de trop".to_vec()));
        assert_eq!(
            recorder.save(Access::Open, &mut folder).unwrap(),
            "journal not kept: 8 files already"
        );
        assert_eq!(folder.files, before);
    }

    /// Fermé, muet ou plein, le volume est redemandé à chaque passage ; ce
    /// qui a été lu attend.
    #[test]
    fn what_the_volume_refuses_is_kept_for_the_next_time() {
        let (mut recorder, mut folder) = (Recorder::default(), Folder::default());
        recorder.read(&mut Text(b"a\n".to_vec()));
        let said = recorder.save(Access::Unknown, &mut folder).unwrap();
        assert_eq!(said, "journal not kept: no volume answers");
        assert_eq!(recorder.save(Access::Unknown, &mut folder), None);
        let said = recorder.save(Access::Locked, &mut folder).unwrap();
        assert_eq!(said, "journal not kept: the volume is locked");
        folder.refusal = Some(FilesError::Full);
        let said = recorder.save(Access::Open, &mut folder).unwrap();
        assert_eq!(said, "journal not kept: Full");
        assert!(folder.files.is_empty());
        folder.refusal = None;
        assert!(recorder.save(Access::Open, &mut folder).is_some());
        assert_eq!(folder.files["journal-1.txt"], b"a\n");
    }

    /// Une création sans réponse a pu se faire : le nom reste le sien.
    #[test]
    fn an_unconfirmed_file_is_written_again_under_the_same_name() {
        let (mut recorder, mut folder) = (Recorder::default(), Folder::default());
        recorder.read(&mut Text(b"a\n".to_vec()));
        folder.refusal = Some(FilesError::Unconfirmed);
        assert!(recorder.save(Access::Open, &mut folder).is_some());
        folder.refusal = None;
        folder.files.insert(file_name(1), b"a".to_vec());
        assert!(recorder.save(Access::Open, &mut folder).is_some());
        assert_eq!(folder.files.len(), 1);
        assert_eq!(folder.files["journal-1.txt"], b"a\n");
    }

    #[test]
    fn the_journal_kept_is_bounded_and_no_call_outlives_the_trial() {
        let mut recorder = Recorder::default();
        recorder.read(&mut Text(vec![b'0'; KEPT_MAX + 5000]));
        assert_eq!(recorder.kept.len(), KEPT_MAX);
        assert_eq!(within(10, 95, 100), 5);
        assert_eq!(within(10, 50, 100), 10);
        assert_eq!(within(10, 101, 100), 0);
    }
}
