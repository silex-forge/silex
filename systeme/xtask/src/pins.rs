//! Épinglage des dépôts frères (`systeme/epinglage.toml`) : les révisions
//! que l'assemblage compile (copies de `freres/`, posées par
//! `outils/freres.sh`), comparées aux têtes des dépôts frères.

use std::fs;
use std::io::Read;
use std::path::Path;
use std::process::Command;

/// Le fichier d'épinglage.
pub const PINS: &str = include_str!("../../epinglage.toml");

/// Les couples (dépôt, révision) de `text` : lignes `nom = "révision"`,
/// commentaires `#` ignorés.
pub fn parse(text: &str) -> Vec<(&str, &str)> {
    text.lines()
        .filter_map(|line| {
            let line = line.split('#').next()?.trim();
            let (name, rev) = line.split_once('=')?;
            let rev = rev.trim().strip_prefix('"')?.strip_suffix('"')?;
            Some((name.trim(), rev))
        })
        .collect()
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
    fn pins_are_read_without_their_comments() {
        let pins = parse("# titre\nbasalte = \"abc\" # 0.1\n\ngalet=\"def\"\nfaux = 3\n");
        assert_eq!(pins, [("basalte", "abc"), ("galet", "def")]);
    }

    #[test]
    fn the_seven_siblings_are_pinned_to_full_revisions() {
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
        assert_eq!(stale(&dir).len(), 7);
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

    #[test]
    fn a_missing_sibling_is_reported() {
        let warnings = warnings(Path::new("/nulle/part"));
        assert_eq!(warnings.len(), 7);
        assert!(warnings[0].contains("ardoise"), "{}", warnings[0]);
    }
}
