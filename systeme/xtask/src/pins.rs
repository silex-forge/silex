//! Épinglage des dépôts frères (`dependances.toml`, format de Grès 0.5.0,
//! vérifié par `gres-dependances verifier`) : les révisions que
//! l'assemblage compile (copies de `freres/`, posées par
//! `outils/freres.sh`), comparées aux têtes des dépôts frères.

use std::fs;
use std::io::{self, Read};
use std::path::Path;
use std::process::Command;

/// Le manifeste des dépendances.
pub const PINS: &str = include_str!("../../../dependances.toml");

/// Ce que dit une table `[[dependance]]`.
#[derive(Default)]
struct Entry<'a> {
    name: Option<&'a str>,
    sha: Option<&'a str>,
    version: Option<&'a str>,
    /// La ligne `# publication : …`.
    published: Option<&'a str>,
    /// Copié dans `freres/` par `outils/freres.sh`.
    copied: bool,
}

/// La valeur de la ligne `key = "valeur"`, s'il s'agit de celle-là.
fn value<'a>(line: &'a str, key: &str) -> Option<&'a str> {
    let rest = line.strip_prefix(key)?.trim_start().strip_prefix('=')?;
    rest.trim().strip_prefix('"')?.strip_suffix('"')
}

/// Les tables `[[dependance]]` de `text`, dans l'ordre.
fn entries(text: &str) -> Vec<Entry<'_>> {
    let mut all: Vec<Entry<'_>> = Vec::new();
    for line in text.lines().map(str::trim) {
        if line == "[[dependance]]" {
            all.push(Entry::default());
            continue;
        }
        let Some(entry) = all.last_mut() else {
            continue;
        };
        if let Some(published) = line.strip_prefix("# publication : ") {
            entry.published = Some(published.trim());
            continue;
        }
        if line.starts_with('#') {
            continue;
        }
        if let Some(name) = value(line, "nom") {
            entry.name = Some(name);
        } else if let Some(sha) = value(line, "sha") {
            entry.sha = Some(sha);
        } else if let Some(version) = value(line, "version") {
            entry.version = Some(version);
        } else if let Some(paths) = line.strip_prefix("chemins") {
            entry.copied = paths.contains("\"outils/freres.sh\"");
        }
    }
    all
}

/// Les couples (dépôt, révision) des frères copiés dans `freres/` (ceux
/// dont les `chemins` nomment `outils/freres.sh`) ; Grès, que Cargo prend
/// lui-même, n'en est pas.
pub fn parse(text: &str) -> Vec<(&str, &str)> {
    entries(text)
        .into_iter()
        .filter(|e| e.copied)
        .filter_map(|e| Some((e.name?, e.sha?)))
        .collect()
}

/// L'empreinte SHA-256 du shell publié (`# empreinte : …`, table `nacre`),
/// celle que vérifie aussi `outils/shell.sh`.
///
/// # Errors
/// Pas une seule ligne, ou pas 64 chiffres hexadécimaux.
pub fn shell_sum(text: &str) -> Result<&str, String> {
    one_sum(text, "# empreinte : ")
}

/// De même, celle des licences des crates que le shell lie
/// (`# empreinte des licences : …`).
///
/// # Errors
/// Comme [`shell_sum`].
pub fn shell_licences_sum(text: &str) -> Result<&str, String> {
    one_sum(text, "# empreinte des licences : ")
}

fn one_sum<'a>(text: &'a str, mark: &str) -> Result<&'a str, String> {
    let mut sums = text.lines().filter_map(|line| line.strip_prefix(mark));
    match (sums.next(), sums.next()) {
        (Some(sum), None) if sum.len() == 64 && sum.bytes().all(|b| b.is_ascii_hexdigit()) => {
            Ok(sum)
        }
        _ => Err(format!(
            "manifeste : une ligne « {} » de 64 chiffres attendue",
            mark.trim_end()
        )),
    }
}

/// La table des révisions assemblées, en Markdown, tirée de `text` (le
/// manifeste) : la date de la ligne `# publication vérifiée le
/// AAAA-MM-JJ`, puis pour chaque frère copié son nom, sa version, sa
/// révision courte et sa ligne `# publication : …`.
///
/// # Errors
/// Une table sans nom, révision, version ou publication, ou pas de date.
pub fn table(text: &str) -> Result<String, String> {
    const DATED: &str = "# publication vérifiée le ";
    let date = text
        .lines()
        .find_map(|line| line.trim().strip_prefix(DATED))
        .ok_or("manifeste : ligne « publication vérifiée le » absente")?;
    let mut out = format!(
        "Publication vérifiée le {}.\n\n| Projet | Version | Révision | Publication |\n|---|---|---|---|\n",
        date.trim()
    );
    for entry in entries(text).into_iter().filter(|e| e.copied) {
        let name = entry.name.ok_or("manifeste : une table sans nom")?;
        let (Some(rev), Some(version), Some(published)) =
            (entry.sha, entry.version, entry.published)
        else {
            return Err(format!(
                "manifeste : {name} sans sha, version ou « # publication : »"
            ));
        };
        let mut letters = name.chars();
        let title: String = letters
            .next()
            .map(|c| c.to_uppercase().chain(letters).collect())
            .unwrap_or_default();
        let short = rev.get(..7).unwrap_or(rev);
        out.push_str(&format!(
            "| {title} | {version} | `{short}` | {published} |\n"
        ));
    }
    Ok(out)
}

/// Tête du dépôt `dir`, ou `None` si `git` ne la donne pas.
fn head(dir: &Path) -> Option<String> {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(["rev-parse", "HEAD"])
        .output()
        .ok()?;
    out.status
        .success()
        .then(|| String::from_utf8_lossy(&out.stdout).trim().to_string())
}

/// Révision notée dans la copie `dir` (fichier `.revision`, borné).
fn copied(dir: &Path) -> Option<String> {
    let mut text = String::new();
    fs::File::open(dir.join(".revision"))
        .ok()?
        .take(64)
        .read_to_string(&mut text)
        .ok()?;
    Some(text.trim().to_string())
}

/// Refus : un par dépôt frère dont la copie (dans `copies`) n'est pas à la
/// révision épinglée.
pub fn stale(copies: &Path) -> Vec<String> {
    parse(PINS)
        .into_iter()
        .filter_map(|(name, rev)| match copied(&copies.join(name)) {
            Some(found) if found == rev => None,
            Some(found) => Some(format!(
                "la copie de {name} est à {found}, l'épinglage dit {rev} : relancer outils/freres.sh"
            )),
            None => Some(format!(
                "copie de {name} absente de freres/ : lancer outils/freres.sh"
            )),
        })
        .collect()
}

/// La copie `copy` diffère-t-elle des objets Git de `rev` dans le dépôt
/// `source` ? Chaque fichier suivi est comparé, contenu et mode, par `git`
/// lui-même, dans un index à part (`index`) : ni l'index ni l'arbre du
/// dépôt frère ne sont touchés, aucun objet n'y est écrit. Ce que la
/// révision ne suit pas (`.revision`, `target/`) n'est pas compté.
///
/// # Errors
/// `git` absent, ou la révision absente du dépôt.
pub fn differs(source: &Path, copy: &Path, rev: &str, index: &Path) -> io::Result<bool> {
    if let Some(parent) = index.parent() {
        fs::create_dir_all(parent)?;
    }
    let _ = fs::remove_file(index);
    let git = |args: &[&str]| {
        Command::new("git")
            .arg("-C")
            .arg(source)
            .arg("--work-tree")
            .arg(copy)
            .env("GIT_INDEX_FILE", index)
            .env("GIT_OPTIONAL_LOCKS", "0")
            .args(args)
            .output()
    };
    let read = git(&["read-tree", &format!("{rev}^{{tree}}")])?;
    if !read.status.success() {
        return Err(io::Error::other(format!(
            "{} : révision {rev} illisible",
            source.display()
        )));
    }
    // Rafraîchir relit chaque fichier et sa somme ; son code dit seulement
    // qu'il en reste à mettre à jour, ce que `diff-files` juge ensuite.
    git(&["update-index", "-q", "--refresh"])?;
    let diff = git(&["diff-files", "--quiet"])?;
    let _ = fs::remove_file(index);
    match diff.status.code() {
        Some(0) => Ok(false),
        Some(1) => Ok(true),
        _ => Err(io::Error::other(format!(
            "{} : comparaison impossible",
            copy.display()
        ))),
    }
}

/// Refus : un par copie (dans `copies`) dont un fichier suivi diffère des
/// objets Git de sa révision épinglée, lus dans le dépôt frère (dans
/// `siblings`). `work` garde les index de la comparaison.
pub fn altered(copies: &Path, siblings: &Path, work: &Path) -> Vec<String> {
    parse(PINS)
        .into_iter()
        .filter_map(|(name, rev)| {
            let index = work.join(format!("{name}.index"));
            match differs(&siblings.join(name), &copies.join(name), rev, &index) {
                Ok(false) => None,
                Ok(true) => Some(format!(
                    "la copie de {name} diffère de sa révision {rev} : effacer freres/{name} et relancer outils/freres.sh"
                )),
                Err(e) => Some(format!("copie de {name} non comparée : {e}")),
            }
        })
        .collect()
}

/// Le protocole des blocs dans la copie de quartz-wire sous `quartz` :
/// `block.rs` entier, et dans `lib.rs` le texte de `pub type Words`
/// jusqu'à la fin de `impl Call` (l'appel et ses mots, que `block.rs`
/// prend par `crate::`).
fn block_wire(quartz: &Path) -> io::Result<(String, String)> {
    let src = quartz.join("crates/quartz-wire/src");
    let block = fs::read_to_string(src.join("block.rs"))?;
    let lib = fs::read_to_string(src.join("lib.rs"))?;
    let start = lib.find("pub type Words");
    let end = lib
        .find("impl Call {")
        .and_then(|at| lib[at..].find("\n}\n").map(|close| at + close + 3));
    match (start, end) {
        (Some(start), Some(end)) if start < end => Ok((block, lib[start..end].to_string())),
        _ => Err(io::Error::other("Words ou Call introuvable dans lib.rs")),
    }
}

/// Refus : le protocole des blocs du Quartz qu'Ardoise épingle
/// (`ardoise/target/quartz`, posé par `freres.sh`) n'est pas celui du
/// Quartz de l'assemblage (`quartz`), sous `copies`.
pub fn block_protocol(copies: &Path) -> Vec<String> {
    let ours = block_wire(&copies.join("quartz"));
    let theirs = block_wire(&copies.join("ardoise/target/quartz"));
    match (ours, theirs) {
        (Ok(ours), Ok(theirs)) => {
            let mut refused = Vec::new();
            if ours.0 != theirs.0 {
                refused.push(
                    "protocole des blocs : quartz-wire/src/block.rs diffère entre le Quartz de l'assemblage et celui d'Ardoise".into(),
                );
            }
            if ours.1 != theirs.1 {
                refused.push(
                    "protocole des blocs : Words ou Call (quartz-wire/src/lib.rs) diffère entre le Quartz de l'assemblage et celui d'Ardoise".into(),
                );
            }
            refused
        }
        (Err(e), _) | (_, Err(e)) => vec![format!("protocole des blocs illisible : {e}")],
    }
}

/// Avertissements : un par dépôt frère (dans `siblings`) dont la tête n'est
/// pas la révision épinglée.
pub fn warnings(siblings: &Path) -> Vec<String> {
    parse(PINS)
        .into_iter()
        .filter_map(|(name, rev)| match head(&siblings.join(name)) {
            Some(found) if found == rev => None,
            Some(found) => Some(format!(
                "note : {name} est à {found}, l'assemblage compile sa copie épinglée à {rev}"
            )),
            None => Some(format!("attention : tête de {name} illisible")),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_copied_siblings_are_read_from_the_manifest() {
        let text = "# titre\nformat = 1\n\n[[dependance]]\nnom = \"basalte\"\nsha = \"abc\"\n# sha = \"faux\"\nchemins = [\"outils/freres.sh\"]\n\n[[dependance]]\nnom = \"gres\"\nsha = \"def\"\nchemins = [\"systeme/xtask/Cargo.toml\"]\n\n[[dependance]]\nnom = \"galet\"\nsha = \"012\"\nchemins = [\"x\", \"outils/freres.sh\"]\n";
        // Grès n'est pas copié dans freres/ : Cargo le prend.
        assert_eq!(parse(text), [("basalte", "abc"), ("galet", "012")]);
    }

    /// L'empreinte du shell est celle du manifeste, une seule et entière.
    #[test]
    fn the_shell_sum_is_one_whole_sha256() {
        let sum = "ab".repeat(32);
        let line = format!("# empreinte : {sum}\n");
        assert_eq!(shell_sum(&line), Ok(sum.as_str()));
        assert!(shell_sum("").is_err());
        assert!(shell_sum("# empreinte : abcd\n").is_err());
        assert!(shell_sum(&format!("{line}{line}")).is_err());
        assert!(shell_sum(&line.replace("ab", "zz")).is_err());
        assert!(shell_sum(PINS).is_ok());
        assert!(shell_licences_sum(&line).is_err());
        assert_ne!(shell_licences_sum(PINS).unwrap(), shell_sum(PINS).unwrap());
    }

    #[test]
    fn the_eight_siblings_are_pinned_to_full_revisions() {
        let pins = parse(PINS);
        let names: Vec<&str> = pins.iter().map(|p| p.0).collect();
        assert_eq!(
            names,
            [
                "ardoise",
                "basalte",
                "galet",
                "jaspe",
                "onyx",
                "opale",
                "quartz",
                "tourmaline"
            ]
        );
        for (name, rev) in pins {
            assert!(
                rev.len() == 40 && rev.bytes().all(|b| b.is_ascii_hexdigit()),
                "{name} : {rev}"
            );
        }
    }

    #[test]
    fn a_copy_is_accepted_only_at_its_pinned_revision() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/silex/test-pins");
        let _ = fs::remove_dir_all(&dir);
        assert_eq!(stale(&dir).len(), 8);
        for (name, rev) in parse(PINS) {
            fs::create_dir_all(dir.join(name)).unwrap();
            fs::write(dir.join(name).join(".revision"), rev).unwrap();
        }
        assert_eq!(stale(&dir), Vec::<String>::new());
        fs::write(dir.join("galet/.revision"), "0000").unwrap();
        let refused = stale(&dir);
        assert_eq!(refused.len(), 1);
        assert!(refused[0].contains("galet") && refused[0].contains("freres.sh"));
        fs::remove_dir_all(&dir).unwrap();
    }

    /// Un dépôt d'essai d'un commit, et sa révision.
    fn repository(dir: &Path) -> String {
        let git = |args: &[&str]| {
            let out = Command::new("git")
                .arg("-C")
                .arg(dir)
                .args(["-c", "user.name=essai", "-c", "user.email=essai@invalid"])
                .args(args)
                .output()
                .unwrap();
            assert!(out.status.success(), "{args:?}");
            String::from_utf8(out.stdout).unwrap().trim().to_string()
        };
        fs::create_dir_all(dir.join("src")).unwrap();
        fs::write(dir.join("Cargo.toml"), "[package]\n").unwrap();
        fs::write(dir.join("src/lib.rs"), "// vide\n").unwrap();
        git(&["init", "-q"]);
        git(&["add", "Cargo.toml", "src/lib.rs"]);
        git(&["commit", "-q", "-m", "essai"]);
        git(&["rev-parse", "HEAD"])
    }

    /// La marque `.revision` ne suffit plus : la copie est comparée,
    /// fichier par fichier, aux objets Git de sa révision. Ce qui n'est pas
    /// suivi (la marque, `target/`) n'est pas compté.
    #[test]
    fn a_copy_is_compared_to_the_git_objects_of_its_revision() {
        let dir =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/silex/test-pins-contenu");
        let _ = fs::remove_dir_all(&dir);
        let (source, copy) = (dir.join("source"), dir.join("copie"));
        let rev = repository(&source);
        fs::create_dir_all(copy.join("src")).unwrap();
        fs::write(copy.join("Cargo.toml"), "[package]\n").unwrap();
        fs::write(copy.join("src/lib.rs"), "// vide\n").unwrap();
        fs::write(copy.join(".revision"), &rev).unwrap();
        fs::create_dir_all(copy.join("target")).unwrap();
        fs::write(copy.join("target/x"), "construit").unwrap();
        let index = dir.join("index");
        assert!(!differs(&source, &copy, &rev, &index).unwrap());
        fs::write(copy.join("src/lib.rs"), "// changé\n").unwrap();
        assert!(differs(&source, &copy, &rev, &index).unwrap());
        fs::write(copy.join("src/lib.rs"), "// vide\n").unwrap();
        assert!(!differs(&source, &copy, &rev, &index).unwrap());
        fs::remove_file(copy.join("Cargo.toml")).unwrap();
        assert!(differs(&source, &copy, &rev, &index).unwrap());
        assert!(
            differs(
                &source,
                &copy,
                "0000000000000000000000000000000000000000",
                &index
            )
            .is_err()
        );
        // Le dépôt source n'a rien reçu : ni index touché, ni fichier.
        let status = Command::new("git")
            .arg("-C")
            .arg(&source)
            .args(["status", "--porcelain"])
            .output()
            .unwrap();
        assert!(
            status.stdout.is_empty(),
            "{}",
            String::from_utf8_lossy(&status.stdout)
        );
        fs::remove_dir_all(&dir).unwrap();
    }

    /// Une copie de quartz-wire réduite : `block.rs` et l'appel commun.
    fn wire(dir: &Path, block: &str, words: &str) {
        fs::create_dir_all(dir.join("crates/quartz-wire/src")).unwrap();
        fs::write(dir.join("crates/quartz-wire/src/block.rs"), block).unwrap();
        fs::write(
            dir.join("crates/quartz-wire/src/lib.rs"),
            format!("//! doc\npub mod block;\n{words}\npub struct Call {{\n    pub info: u64,\n}}\n\nimpl Call {{\n    fn f() {{}}\n}}\n\npub mod autre;\n"),
        )
        .unwrap();
    }

    /// Ardoise parle aux pilotes de blocs avec le quartz-wire du Quartz
    /// qu'elle épingle, l'assemblage les lance avec le sien : le protocole
    /// des blocs (`block.rs`, l'appel et ses mots de `lib.rs`) doit être le
    /// même ; le reste de `lib.rs` peut différer.
    #[test]
    fn the_block_protocol_of_both_quartz_copies_is_compared() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/silex/test-blocs");
        let _ = fs::remove_dir_all(&dir);
        let (ours, theirs) = (dir.join("quartz"), dir.join("ardoise/target/quartz"));
        wire(&ours, "bloc 1", "pub type Words = [u64; 4];");
        wire(&theirs, "bloc 1", "pub type Words = [u64; 4];");
        assert_eq!(block_protocol(&dir), Vec::<String>::new());
        fs::write(
            ours.join("crates/quartz-wire/src/lib.rs"),
            fs::read_to_string(ours.join("crates/quartz-wire/src/lib.rs"))
                .unwrap()
                .replace("pub mod autre;", "pub mod wifi;"),
        )
        .unwrap();
        assert_eq!(
            block_protocol(&dir),
            Vec::<String>::new(),
            "hors du protocole"
        );
        wire(&theirs, "bloc 2", "pub type Words = [u64; 4];");
        assert!(block_protocol(&dir)[0].contains("block.rs"));
        wire(&theirs, "bloc 1", "pub type Words = [u64; 5];");
        assert!(block_protocol(&dir)[0].contains("Call"));
        fs::remove_dir_all(dir.join("ardoise")).unwrap();
        assert!(block_protocol(&dir)[0].contains("illisible"));
        fs::remove_dir_all(&dir).unwrap();
    }

    /// Les copies épinglées d'aujourd'hui s'accordent.
    #[test]
    fn the_pinned_ardoise_and_quartz_speak_the_same_block_protocol() {
        let copies = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../freres");
        assert_eq!(block_protocol(&copies), Vec::<String>::new());
    }

    /// Une table `[[dependance]]` d'un frère copié.
    fn entry(name: &str, sha: &str, version: &str, published: &str) -> String {
        format!(
            "\n[[dependance]]\nnom = \"{name}\"\nsha = \"{sha}\"\nversion = \"{version}\"\n{published}chemins = [\"outils/freres.sh\"]\n"
        )
    }

    /// La table des révisions est tirée du manifeste : version de chaque
    /// table, sa ligne `# publication : …`, date de la vérification en tête.
    #[test]
    fn the_revision_table_is_drawn_from_the_pins() {
        let (a, b) = (
            "0123456789abcdef0123456789abcdef01234567",
            "fedcba9876543210fedcba9876543210fedcba98",
        );
        let dated = "# x\n# publication vérifiée le 2026-01-02\nformat = 1\n";
        let text = format!(
            "{dated}{}{}",
            entry(
                "basalte",
                a,
                "1.2.3",
                "# publication : étiquette `v1.2.3`\n"
            ),
            entry(
                "quartz",
                b,
                "0.1.0",
                "# publication : branche `main`, sans étiquette\n"
            ),
        );
        assert_eq!(
            table(&text).unwrap(),
            "Publication vérifiée le 2026-01-02.\n\n| Projet | Version | Révision | Publication |\n|---|---|---|---|\n| Basalte | 1.2.3 | `0123456` | étiquette `v1.2.3` |\n| Quartz | 0.1.0 | `fedcba9` | branche `main`, sans étiquette |\n"
        );
        assert!(
            table(&format!("{dated}{}", entry("basalte", a, "1.2.3", ""))).is_err(),
            "sans publication"
        );
        let unversioned = format!(
            "{dated}\n[[dependance]]\nnom = \"basalte\"\nsha = \"{a}\"\n# publication : x\nchemins = [\"outils/freres.sh\"]\n"
        );
        assert!(table(&unversioned).is_err(), "sans version");
        assert!(
            table(&entry("basalte", a, "1.2.3", "# publication : x\n")).is_err(),
            "sans date"
        );
    }

    /// Le README montre la table de l'épinglage, entre ses deux marques.
    #[test]
    fn the_readme_shows_the_revision_table_of_the_pins() {
        let readme = include_str!("../../../README.md");
        let start = "<!-- révisions : tirées de dependances.toml par xtask (pins::table) -->\n";
        let end = "<!-- fin des révisions -->";
        let shown = readme
            .split_once(start)
            .and_then(|(_, rest)| rest.split_once(end))
            .map(|(table, _)| table)
            .expect("marques de la table absentes du README");
        let expected = table(PINS).unwrap();
        assert_eq!(shown, expected, "table attendue :\n{expected}");
    }

    #[test]
    fn a_missing_sibling_is_reported() {
        let warnings = warnings(Path::new("/nulle/part"));
        assert_eq!(warnings.len(), 8);
        assert!(warnings[0].contains("ardoise"), "{}", warnings[0]);
    }

    const BRICKS: [&str; 8] = [
        "ardoise",
        "basalte",
        "galet",
        "jaspe",
        "onyx",
        "opale",
        "quartz",
        "tourmaline",
    ];

    /// Un faux arbre de Silex avec les vrais outils, et un faux dépôt par
    /// brique à côté : `(dossier, arbre)`.
    fn fake_checkout(name: &str) -> (std::path::PathBuf, std::path::PathBuf) {
        let dir = crate::build::work_dir().join(name);
        let _ = std::fs::remove_dir_all(&dir);
        let tree = dir.join("arbre");
        std::fs::create_dir_all(tree.join("outils")).unwrap();
        for tool in ["lier-briques.sh", "cle-recente.sh", "cle-arbre-propre.sh"] {
            let from = crate::build::root().join("outils").join(tool);
            std::fs::copy(from, tree.join("outils").join(tool)).unwrap();
        }
        for name in BRICKS {
            std::fs::create_dir_all(dir.join(name).join(".git")).unwrap();
        }
        assert!(sh(&dir, "git", &["init", "-q", "arbre"]).0);
        (dir, tree)
    }

    /// Lance `program` dans `dir`, d'où git ne remonte pas : réussi, et ce que
    /// dit son erreur.
    fn sh(dir: &std::path::Path, program: &str, args: &[&str]) -> (bool, String) {
        let out = std::process::Command::new(program)
            .args(args)
            .current_dir(dir)
            .env("GIT_CEILING_DIRECTORIES", dir)
            .output()
            .unwrap();
        let said = String::from_utf8_lossy(&out.stderr).into_owned();
        (out.status.success(), said)
    }

    /// `outils/lier-briques.sh` pose les liens absents et laisse ceux qui sont
    /// bons. Tout le reste est refusé par son nom, sans rien toucher ni poser :
    /// fichier, dossier, lien vers ailleurs ou cassé, brique sans dépôt.
    #[test]
    fn only_a_missing_brick_link_is_made() {
        use std::os::unix::fs::symlink;
        let link = |dir: &std::path::Path| {
            let mut args = vec!["arbre/outils/lier-briques.sh", ".", "travail"];
            args.extend(BRICKS);
            sh(dir, "bash", &args)
        };
        let (dir, _) = fake_checkout("test-liens");
        let work = dir.join("travail");
        std::fs::create_dir(&work).unwrap();
        // Bon, écrit autrement : laissé tel quel.
        symlink("../onyx", work.join("onyx")).unwrap();
        for _ in 0..2 {
            assert_eq!(link(&dir), (true, String::new()));
        }
        assert_eq!(
            std::fs::read_link(work.join("onyx")).unwrap(),
            std::path::Path::new("../onyx")
        );
        for name in BRICKS {
            let target = work.join(name).canonicalize().unwrap();
            assert_eq!(target, dir.join(name).canonicalize().unwrap());
        }
        for name in ["ardoise", "opale", "tourmaline"] {
            for kind in ["fichier", "dossier", "ailleurs", "cassé"] {
                std::fs::remove_dir_all(&work).unwrap();
                std::fs::create_dir(&work).unwrap();
                let there = work.join(name);
                match kind {
                    "fichier" => std::fs::write(&there, b"x").unwrap(),
                    "dossier" => std::fs::create_dir_all(there.join("src")).unwrap(),
                    "ailleurs" => symlink("../galet", &there).unwrap(),
                    _ => symlink("/nulle/part", &there).unwrap(),
                }
                let before = std::fs::read_link(&there).ok();
                let (good, said) = link(&dir);
                assert!(!good, "{name}, {kind} : accepté");
                assert!(said.starts_with(&format!("{name} : ")), "{said}");
                assert_eq!(std::fs::read_dir(&work).unwrap().count(), 1, "{kind}");
                assert_eq!(std::fs::read_link(&there).ok(), before, "{kind}");
                assert!(!there.join(name).exists(), "{name} : lien posé dedans");
            }
        }
        std::fs::remove_dir_all(&work).unwrap();
        std::fs::create_dir(&work).unwrap();
        std::fs::remove_dir_all(dir.join("tourmaline")).unwrap();
        let (good, said) = link(&dir);
        assert!(
            !good && said.starts_with("tourmaline : dépôt absent"),
            "{said}"
        );
        assert_eq!(std::fs::read_dir(&work).unwrap().count(), 0);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// Les deux outils contrôlent tout avant de rien effacer : un vrai dossier à
    /// la place d'une brique, ou un `silex` qui n'est pas leur arbre détaché, les
    /// arrête, et le fichier témoin survit.
    #[test]
    fn the_key_tools_erase_nothing_before_every_check() {
        for (tool, at) in [
            ("cle-arbre-propre.sh", "cle-propre"),
            ("cle-recente.sh", "cle-recente"),
        ] {
            for (kind, blamed) in [
                ("brique", "opale : "),
                ("fichier", "silex : "),
                ("dossier", "silex : "),
                ("dépôt", "silex : "),
            ] {
                let (dir, tree) = fake_checkout("test-temoin");
                let work = tree.join("target").join(at);
                let silex = work.join("silex");
                std::fs::create_dir_all(&work).unwrap();
                let witness = if matches!(kind, "brique" | "fichier") {
                    silex.clone()
                } else {
                    std::fs::create_dir(&silex).unwrap();
                    silex.join("temoin")
                };
                std::fs::write(&witness, b"garde-moi").unwrap();
                match kind {
                    "brique" => std::fs::create_dir(work.join("opale")).unwrap(),
                    "dépôt" => assert!(sh(&silex, "git", &["init", "-q"]).0),
                    _ => {}
                }
                let script = format!("outils/{tool}");
                let mut args = vec![script.as_str()];
                if tool == "cle-recente.sh" {
                    args.extend(["--local", "--sans-essai"]);
                }
                let (good, said) = sh(&tree, "bash", &args);
                let left = std::fs::read(&witness).ok();
                assert_eq!(left.as_deref(), Some(&b"garde-moi"[..]), "{tool}, {kind}");
                assert!(!good && said.starts_with(blamed), "{tool}, {kind} : {said}");
                std::fs::remove_dir_all(&dir).unwrap();
            }
        }
    }

    /// Les deux outils qui travaillent dans un arbre détaché passent par là, et
    /// aucun lien n'est posé de force.
    #[test]
    fn no_tool_links_a_brick_by_itself() {
        for tool in ["outils/cle-recente.sh", "outils/cle-arbre-propre.sh"] {
            let text = std::fs::read_to_string(crate::build::root().join(tool)).unwrap();
            assert!(text.contains("outils/lier-briques.sh"), "{tool}");
            assert!(!text.contains("ln -s"), "{tool} pose un lien lui-même");
        }
    }
}
