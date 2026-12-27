//! Le retour d'une image d'essai lancée sans personne au clavier : le
//! journal du noyau gardé dans un fichier de la partition d'essai, puis la
//! machine redémarrée après un délai fixe (processus `retourd`, jamais dans
//! l'image livrée ni sur la clé).
//!
//! Le fichier est réécrit dès que le journal a grandi : une machine arrêtée
//! au bouton avant la fin garde ce qui était écrit. Chaque démarrage prend le
//! numéro suivant ; les [`FILES_MAX`] derniers restent, le plus ancien part.
//!
//! Une partition vierge est lue en entier par le service de fichiers avant
//! d'être formatée, et une coupure recommence tout : le redémarrage attend la
//! fin de cette préparation ([`Schedule`]), sans dépasser [`PREPARING_MAX_NS`].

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
/// Durée totale, au plus, quand le volume se prépare (ns) : trois heures.
pub const PREPARING_MAX_NS: u64 = 10_800_000_000_000;
/// Fichiers gardés : ceux des derniers démarrages.
pub const FILES_MAX: u32 = 8;
/// Dossier privé de `retourd` sur le volume, vu de l'hôte.
pub const FOLDER: &str = "prive/retour";

/// Le nom du `n`-ième fichier dans le dossier privé.
#[must_use]
pub fn file_name(n: u32) -> String {
    format!("journal-{n}.txt")
}

/// Le numéro d'un fichier de [`file_name`] ; `None` pour tout autre nom.
#[must_use]
pub fn file_number(name: &str) -> Option<u32> {
    let n = name
        .strip_prefix("journal-")?
        .strip_suffix(".txt")?
        .parse()
        .ok()?;
    (file_name(n) == name).then_some(n)
}

/// Le service de fichiers a-t-il reçu la partition sans avoir rien dit de son
/// volume depuis ? Il la lit alors en entier, avant de la formater. Montée,
/// formatée, refusée ou le service fini : une ligne le dit aussitôt.
#[must_use]
pub fn preparing(journal: &[u8]) -> bool {
    journal
        .split(|b| *b == b'\n')
        .rfind(|line| line.starts_with(b"fs: ") || line.starts_with(b"init: fs "))
        .is_some_and(|line| {
            line.starts_with(b"fs: partition of ") && line.ends_with(b" granted for writing")
        })
}

/// Quand la machine redémarre.
#[derive(Clone, Copy, Debug)]
pub struct Schedule {
    end: u64,
    limit: u64,
    told: bool,
}

impl Schedule {
    /// L'essai commence maintenant.
    #[must_use]
    pub const fn starting(now: u64) -> Self {
        Self {
            end: now.saturating_add(REBOOT_AFTER_NS),
            limit: now.saturating_add(PREPARING_MAX_NS),
            told: false,
        }
    }

    /// La fin de l'essai.
    #[must_use]
    pub const fn end(&self) -> u64 {
        self.end
    }

    /// Tant que le volume se prépare, l'essai recommence : il dure sa durée
    /// entière après. Rend vrai quand c'est à dire, une fois, à la moitié de
    /// la première durée : un volume déjà fait est monté bien avant.
    pub fn preparing(&mut self, now: u64) -> bool {
        let late = now >= self.end.saturating_sub(REBOOT_AFTER_NS / 2) || self.told;
        if !late {
            return false;
        }
        self.end = self
            .end
            .max(now.saturating_add(REBOOT_AFTER_NS))
            .min(self.limit);
        !core::mem::replace(&mut self.told, true)
    }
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
    /// Le journal lu dit-il que le volume se prépare ([`preparing`]) ?
    #[must_use]
    pub fn volume_preparing(&self) -> bool {
        preparing(&self.kept)
    }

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
        let mut numbers = Vec::new();
        files.list("", &mut |name, _| {
            numbers.extend(file_number(name));
            true
        })?;
        numbers.sort_unstable();
        let next = numbers.last().map_or(1, |n| n.saturating_add(1));
        let name = file_name(next);
        let made = files.create_with(&name, &self.kept);
        // Sans réponse, le fichier peut être là : il est à nous, et
        // l'enregistrement suivant le réécrit.
        if matches!(made, Ok(()) | Err(FilesError::Unconfirmed)) {
            self.name = Some(name);
        }
        made?;
        // Les plus anciens partent ; l'un d'eux qui resterait ne perd rien.
        let kept = usize::try_from(FILES_MAX).unwrap_or(usize::MAX);
        let extra = (numbers.len() + 1).saturating_sub(kept);
        for n in numbers.iter().take(extra) {
            let _ = files.remove(&file_name(*n));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    extern crate std;

    use std::collections::BTreeMap;
    use std::string::ToString;
    use std::vec;

    use jaspe_bureau::{FileKind, Meta};

    use super::*;

    const META: Meta = Meta {
        kind: FileKind::File,
        size: 0,
    };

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
            entry: &mut dyn FnMut(&str, Meta) -> bool,
        ) -> Result<(), FilesError> {
            for name in self.files.keys() {
                entry(name, META);
            }
            Ok(())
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
        fn remove(&mut self, path: &str) -> Result<(), FilesError> {
            self.files.remove(path);
            Ok(())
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

    /// Un démarrage ne remplace pas le journal du précédent : les derniers
    /// restent, le plus ancien part ; les autres fichiers ne sont pas touchés.
    #[test]
    fn the_last_starts_are_kept_and_the_oldest_leaves() {
        let mut folder = Folder::default();
        folder.files.insert("notes".to_string(), b"n".to_vec());
        for n in 1..=FILES_MAX + 3 {
            let mut recorder = Recorder::default();
            recorder.read(&mut Text(vec![b'0'; n as usize]));
            assert!(recorder.save(Access::Open, &mut folder).is_some());
        }
        assert_eq!(folder.files.len(), FILES_MAX as usize + 1);
        let mut numbers: Vec<u32> = folder.files.keys().filter_map(|n| file_number(n)).collect();
        numbers.sort_unstable();
        assert_eq!(numbers, (4..=FILES_MAX + 3).collect::<Vec<_>>());
        assert_eq!(folder.files["journal-11.txt"].len(), 11);
        for other in ["journal-01.txt", "journal-.txt", "journal-1.txt~", "x"] {
            assert_eq!(file_number(other), None, "{other}");
        }
    }

    /// Les lignes d'Ardoise et d'`init` telles que le journal les porte.
    #[test]
    fn a_volume_is_preparing_from_its_grant_to_the_next_word_about_it() {
        let grant = "fs: partition of 65536 KiB granted for writing\n";
        assert!(!preparing(b""));
        assert!(!preparing(
            b"partition: 32768 blocks, granted for writing\n"
        ));
        assert!(preparing(grant.as_bytes()));
        assert!(preparing(
            format!("{grant}bureau: first frame\n").as_bytes()
        ));
        for word in [
            "fs: blank partition formatted, generation 1",
            "fs: Ardoise volume mounted, generation 9",
            "fs: partition holds ext2, ext3 ou ext4",
            "fs: FAILED foreign partition refused, nothing written",
            "init: fs exited (3), not restarted",
        ] {
            assert!(!preparing(format!("{grant}{word}\n").as_bytes()), "{word}");
        }
        // Relancé, il recommence.
        let again = format!("{grant}init: fs crashed, restarting\n{grant}");
        assert!(preparing(again.as_bytes()));
    }

    #[test]
    fn the_restart_waits_for_the_volume_but_not_forever() {
        const S: u64 = 1_000_000_000;
        let mut schedule = Schedule::starting(0);
        assert_eq!(schedule.end(), 120 * S);
        // Un montage ordinaire ne décale rien.
        assert!(!schedule.preparing(5 * S));
        assert_eq!(schedule.end(), 120 * S);
        assert!(schedule.preparing(60 * S));
        assert_eq!(schedule.end(), 180 * S);
        // Dit une fois ; chaque passage repousse la fin.
        assert!(!schedule.preparing(65 * S));
        assert_eq!(schedule.end(), 185 * S);
        assert!(!schedule.preparing(PREPARING_MAX_NS - S));
        assert_eq!(schedule.end(), PREPARING_MAX_NS);
        assert!(!schedule.preparing(PREPARING_MAX_NS + S));
        assert_eq!(schedule.end(), PREPARING_MAX_NS);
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
