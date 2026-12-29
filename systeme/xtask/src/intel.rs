//! L'essai de la carte graphique Intel sur une vraie machine : ses deux
//! images, et la relecture du journal qu'elles gardent.
//!
//! L'image `a` est l'image livrée avec `retourd` (`systeme/retour`), qui garde
//! le journal sur la partition d'essai et redémarre la machine, et le noyau
//! d'essai de Basalte, qui ne dessine rien et a une échéance de redémarrage de
//! 240 s après la mise en route de sa minuterie, pour le cas où `retourd` ne
//! l'aurait pas fait ; elle ne peut rien si la machine se fige avant, ou si tous
//! ses cœurs se figent. L'image `lecture` est la même avec `quartz-igdd`,
//! qui examine la carte puis joue la reprise de l'écran à blanc : la carte n'est
//! que lue, et ce qui s'y écrirait va dans la mémoire de `quartz-devmgr`,
//! construit pour cela. Ni micrologiciel, ni réseau enregistré, ni droit sur
//! une carte Wi-Fi.
//! `cle` et `build` refusent l'une et l'autre.

use std::fs::{self, File};
use std::io::{self, Seek as _, SeekFrom, Write as _};
use std::os::unix::fs::FileExt as _;
use std::path::Path;

use ardoise_core::{BlockDevice, Budget, Error, Filesystem, IoError, MAX_LIST};
use ardoise_format::{BLOCK_SIZE_U64, Block};
use silex_pilotes::retour::{FOLDER, KEPT_MAX, file_name, file_number};

use crate::build::{self, Parts, Twist};
use crate::{cle, image};

/// Les deux images et leur dossier.
const IMAGES: [(&str, Twist); 2] = [("a", Twist::IntelWithout), ("lecture", Twist::IntelReading)];

/// Le texte posé dans chaque dossier d'image. Il marque aussi le dossier comme
/// refaisable : sans lui, [`write`] n'efface rien.
const NOTICE_FILE: &str = "IMAGE-D-ESSAI.txt";

const NOTICE: &str = "IMAGE D'ESSAI DE SILEX, À NE PAS PUBLIER

Ce n'est pas une clé Silex. Cette image prépare l'essai d'une carte graphique
Intel : elle garde le journal du noyau, qui décrit la machine, sur la partition
d'essai, puis REDÉMARRE LA MACHINE D'ELLE-MÊME, sans rien demander, au bout de
deux minutes. Son noyau a de plus une échéance de redémarrage de 240 s
après la mise en route de la minuterie. Le retour n'est pas garanti si la
machine se fige avant cette mise en route, ou si tous ses cœurs se figent.
Ne pas s'en servir pour préparer une partition vierge : le faire avant, avec
l'image ordinaire.

";

/// Ce qui suit [`NOTICE`] : ce que fait cette image, et les marques d'essai de
/// Quartz lues dans son image de démarrage.
fn notice(name: &str, twist: Twist, boot_image: &[u8]) -> String {
    let does = if twist == Twist::IntelReading {
        "Elle examine la carte, puis joue la reprise de l'écran à blanc : la carte
n'est que lue, l'écran ne doit pas changer. Seule la carte 8086:7d55 y est
admise, toute autre est refusée ; aucune vraie carte n'a encore servi à valider
cette répétition."
    } else {
        "Rien de Quartz n'y touche à la carte graphique."
    };
    let marks = image::quartz_marks(boot_image);
    let marks = if marks.is_empty() {
        "aucune".to_string()
    } else {
        marks.join(", ")
    };
    let why = if twist == Twist::IntelReading {
        "\nLa répétition entraîne essai-reprise (dépendance de fonctionnalités chez
Quartz), le code d'écriture dans la carte étant exclu par
cfg(not(feature = \"essai-repetition\")). Vérifié dans cette image : la ligne de
journal « OPENED FOR WRITING », propre à ce code, n'y est pas.\n"
    } else {
        ""
    };
    format!("{NOTICE}Image « {name} ». {does}\nFonctionnalités d'essai de Quartz : {marks}.\n{why}")
}

/// Un dossier de sortie s'efface s'il est absent, vide, ou une image d'essai.
fn replaceable(dir: &Path) -> io::Result<()> {
    if !dir.exists() || dir.join(NOTICE_FILE).is_file() || fs::read_dir(dir)?.next().is_none() {
        return Ok(());
    }
    Err(io::Error::other(format!(
        "{} existe et n'est pas une image d'essai : rien n'est effacé",
        dir.display()
    )))
}

/// Construit les deux images par `parts` et pose leurs fichiers dans
/// `<out>/a` et `<out>/lecture`, avec leurs sommes. Refuse deux images qui
/// différeraient par autre chose que la répétition.
pub fn write(out: &Path, parts: &dyn Fn(Twist) -> io::Result<Parts>) -> io::Result<()> {
    for (name, _) in IMAGES {
        replaceable(&out.join(name))?;
    }
    let [a, b] = IMAGES.map(|(_, twist)| parts(twist));
    let built = [a?, b?];
    if built[0].kernel != built[1].kernel || built[0].loader != built[1].loader {
        return Err(io::Error::other(
            "les images a et lecture n'ont pas le même noyau ou chargeur",
        ));
    }
    let kernel = [("silex/kernel.elf".to_string(), &built[0].kernel)];
    let Err(refused) = build::refuse_test_builds(&kernel) else {
        return Err(io::Error::other(
            "le noyau n'est pas celui d'essai : ni échéance, ni écran laissé au micrologiciel",
        ));
    };
    println!("jamais une clé ni une image livrée : {refused}");
    image::differ_by_the_rehearsal_alone(&built[0].boot_image, &built[1].boot_image)
        .map_err(io::Error::other)?;
    for ((name, twist), parts) in IMAGES.iter().zip(&built) {
        if image::trial_traces(&parts.boot_image).is_ok() {
            return Err(io::Error::other(format!(
                "l'image {name} n'est pas marquée"
            )));
        }
        let dir = out.join(name);
        build::write_esp(&dir, parts)?;
        let mut files = build::esp_files(parts);
        let notice = notice(name, *twist, &parts.boot_image);
        files.push((NOTICE_FILE.to_string(), notice.as_bytes()));
        fs::write(dir.join(NOTICE_FILE), &notice)?;
        fs::write(dir.join(cle::SUMS), cle::sums(&files))?;
        println!("image d'essai {name} : {}", dir.display());
    }
    Ok(())
}

/// Un volume lu sur l'hôte : un fichier, ou une partition. Ouvert en lecture
/// seule.
struct Volume {
    file: File,
    blocks: u64,
}

impl Volume {
    fn open(path: &Path) -> io::Result<Self> {
        let mut file = File::open(path)?;
        // Une partition n'a pas de taille dans ses métadonnées : sa fin la dit.
        let blocks = file.seek(SeekFrom::End(0))? / BLOCK_SIZE_U64;
        Ok(Self { file, blocks })
    }
}

impl BlockDevice for Volume {
    fn block_count(&self) -> u64 {
        self.blocks
    }

    fn read_block(&self, index: u64, buf: &mut Block) -> Result<(), IoError> {
        if index >= self.blocks {
            return Err(IoError);
        }
        self.file
            .read_exact_at(buf, index.saturating_mul(BLOCK_SIZE_U64))
            .map_err(|_| IoError)
    }
}

/// Les journaux gardés sur le volume `path` : (numéro, contenu), du plus
/// ancien au dernier.
pub fn journals(path: &Path) -> io::Result<Vec<(u32, Vec<u8>)>> {
    let fail = |what: &str, e: Error| match e {
        Error::Locked => io::Error::other(
            "volume verrouillé : le journal n'a pas pu y être gardé, le lire par la garde",
        ),
        e => io::Error::other(format!("{what} : {e:?}")),
    };
    let fs = Filesystem::mount(Volume::open(path)?).map_err(|e| fail("volume illisible", e))?;
    let mut found = Vec::new();
    let mut budget = Budget::new(1 << 16);
    let folder = match fs.resolve(FOLDER.as_bytes(), &mut budget) {
        Ok((id, _)) => id,
        Err(Error::NotFound) => return Ok(found),
        Err(e) => return Err(fail(FOLDER, e)),
    };
    // Le quota de `retourd` y tient en une page de noms.
    let entries = fs
        .list(folder, None, MAX_LIST, &mut budget)
        .map_err(|e| fail(FOLDER, e))?;
    let mut numbers: Vec<u32> = entries
        .iter()
        .filter_map(|e| file_number(std::str::from_utf8(&e.name).ok()?))
        .collect();
    numbers.sort_unstable();
    for n in numbers {
        let name = format!("{FOLDER}/{}", file_name(n));
        let mut budget = Budget::new(1 << 16);
        let (id, _) = fs
            .resolve(name.as_bytes(), &mut budget)
            .map_err(|e| fail(&name, e))?;
        let size = fs.stat(id, &mut budget).map_err(|e| fail(&name, e))?.size;
        let size = usize::try_from(size)
            .ok()
            .filter(|s| *s <= KEPT_MAX)
            .ok_or_else(|| io::Error::other(format!("{name} : trop grand")))?;
        let mut content = vec![0; size];
        let read = fs
            .read_at(id, 0, &mut content, &mut budget)
            .map_err(|e| fail(&name, e))?;
        content.truncate(read);
        found.push((n, content));
    }
    Ok(found)
}

/// Le texte d'un journal, ses caractères de contrôle remplacés : rien n'y
/// commande le terminal qui le montre.
fn plain(content: &[u8]) -> String {
    String::from_utf8_lossy(content)
        .chars()
        .filter(|c| *c != '\r')
        .map(|c| if c.is_control() && c != '\n' { '.' } else { c })
        .collect()
}

/// `journal <volume> [n]` : écrit le journal `n`, ou le dernier, sur la
/// sortie ; la liste de ceux qui sont là, sur la sortie d'erreur.
pub fn journal(args: &[String]) -> io::Result<()> {
    let (path, wanted) = match args {
        [path] => (path, None),
        [path, n] => {
            let n: u32 = n
                .parse()
                .map_err(|_| io::Error::other(format!("journal : numéro refusé : {n}")))?;
            (path, Some(n))
        }
        _ => return Err(io::Error::other("journal : <volume> [n] attendu")),
    };
    let found = journals(Path::new(path))?;
    for (n, content) in &found {
        eprintln!("journal {n} : {} octets", content.len());
    }
    let chosen = match wanted {
        Some(n) => found.iter().find(|(m, _)| *m == n),
        None => found.last(),
    };
    let (n, content) =
        chosen.ok_or_else(|| io::Error::other("volume prêt, aucun journal gardé"))?;
    eprintln!("écrit : le {n}");
    io::stdout().lock().write_all(plain(content).as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_journal_shown_does_not_drive_the_terminal() {
        assert_eq!(plain(b"a\r\n\x1b[2Jb\tc\n"), "a\n.[2Jb.c\n");
    }

    #[test]
    fn the_command_wants_a_volume_and_maybe_a_number() {
        let args = |a: &[&str]| a.iter().map(ToString::to_string).collect::<Vec<_>>();
        assert!(journal(&args(&[])).is_err());
        let error = journal(&args(&["v", "deux"])).unwrap_err().to_string();
        assert!(error.contains("numéro refusé"), "{error}");
    }

    /// Un volume sans rien de `retourd` : aucun journal, sans erreur de
    /// lecture ; un fichier quelconque est refusé.
    #[test]
    fn a_volume_without_journal_says_so() {
        let dir = build::work_dir().join("test-journal");
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("rien");
        fs::write(&path, vec![0u8; 1 << 20]).unwrap();
        assert!(journals(&path).is_err());
        fs::remove_dir_all(&dir).unwrap();
    }

    /// Un dossier `a` ou `lecture` qui n'est pas à cet outil n'est jamais effacé.
    #[test]
    fn a_folder_of_someone_else_is_not_replaced() {
        let dir = build::work_dir().join("test-intel-dossier");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("lecture")).unwrap();
        fs::write(dir.join("lecture/photo"), "x").unwrap();
        let error = write(&dir, &|_| panic!("construit avant le contrôle")).unwrap_err();
        assert!(error.to_string().contains("rien n'est effacé"), "{error}");
        assert!(dir.join("lecture/photo").is_file());
        fs::write(dir.join("lecture").join(NOTICE_FILE), NOTICE).unwrap();
        assert!(replaceable(&dir.join("lecture")).is_ok());
        assert!(replaceable(&dir.join("a")).is_ok());
        fs::remove_dir_all(&dir).unwrap();
    }

    /// Un noyau sans la marque d'essai n'a ni échéance ni écran muet : pas
    /// d'image, et rien d'écrit.
    #[test]
    fn images_with_the_shipped_kernel_are_refused() {
        let dir = build::work_dir().join("test-intel-noyau");
        let _ = fs::remove_dir_all(&dir);
        let parts = |_| {
            Ok(Parts {
                loader: b"chargeur".to_vec(),
                kernel: b"noyau".to_vec(),
                boot_image: b"image".to_vec(),
                files: Vec::new(),
            })
        };
        let error = write(&dir, &parts).unwrap_err().to_string();
        assert!(error.contains("noyau n'est pas celui d'essai"), "{error}");
        assert!(!dir.exists());
    }

    /// Le texte posé dit ce que l'image de démarrage porte, et non ce qu'elle
    /// devrait porter.
    #[test]
    fn the_notice_tells_the_marks_found() {
        let without = notice("a", Twist::IntelWithout, b"rien");
        assert!(
            without.ends_with("d'essai de Quartz : aucune.\n"),
            "{without}"
        );
        let with = notice(
            "lecture",
            Twist::IntelReading,
            b"..QUARTZ-TEST-BUILD: igd x\n",
        );
        assert!(with.starts_with(NOTICE), "{with}");
        assert!(with.contains("d'essai de Quartz : igd x.\n"), "{with}");
        // L'échéance du noyau n'est pas un retour garanti ; une seule puce.
        assert!(NOTICE.contains("après la mise en route de la minuterie"));
        assert!(!NOTICE.contains("au plus tard"));
        assert!(
            with.contains("8086:7d55") && !without.contains("8086"),
            "{with}"
        );
        let why = "cfg(not(feature = \"essai-repetition\"))";
        assert!(with.contains(why) && !without.contains(why), "{with}");
    }

    #[test]
    fn the_two_images_are_the_two_twists() {
        assert!(IMAGES.iter().all(|(_, twist)| twist.intel()));
        assert_ne!(IMAGES[0].1.suffix(), IMAGES[1].1.suffix());
    }
}
