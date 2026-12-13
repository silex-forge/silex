//! Épinglage des dépôts frères (`systeme/epinglage.toml`) : les révisions
//! contre lesquelles l'assemblage a été éprouvé, comparées aux têtes
//! présentes.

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

/// Avertissements : un par dépôt frère (dans `siblings`) dont la tête n'est
/// pas la révision épinglée.
pub fn warnings(siblings: &Path) -> Vec<String> {
    parse(PINS)
        .into_iter()
        .filter_map(|(name, rev)| match head(&siblings.join(name)) {
            Some(found) if found == rev => None,
            Some(found) => Some(format!(
                "attention : {name} est à {found}, l'assemblage est épinglé à {rev}"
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
    fn the_four_siblings_are_pinned_to_full_revisions() {
        let pins = parse(PINS);
        let names: Vec<&str> = pins.iter().map(|p| p.0).collect();
        assert_eq!(names, ["basalte", "galet", "jaspe", "quartz"]);
        for (name, rev) in pins {
            assert!(
                rev.len() == 40 && rev.bytes().all(|b| b.is_ascii_hexdigit()),
                "{name} : {rev}"
            );
        }
    }

    #[test]
    fn a_missing_sibling_is_reported() {
        let warnings = warnings(Path::new("/nulle/part"));
        assert_eq!(warnings.len(), 4);
        assert!(warnings[0].contains("basalte"), "{}", warnings[0]);
    }
}
