//! Image de démarrage de Silex : les programmes et le manifeste compilé,
//! au format de Basalte (`basalte-bootimg`, `basalte-manifest`).

use basalte_manifest::{MAX_BYTES, Manifest, text};

/// Nom de l'entrée du manifeste dans l'image de démarrage (celui que lit
/// l'`init` de Basalte).
pub const MANIFEST_ENTRY: &str = "manifest";

/// Manifeste du premier bureau.
pub const BUREAU_MANIFEST: &str = include_str!("../../manifestes/bureau.silex");

/// Pages qu'occupe en mémoire le programme `bytes` ; `None` s'il n'est pas
/// un exécutable indépendant de la position que Basalte accepte.
fn program_pages(bytes: &[u8]) -> Option<u64> {
    basalte_elf::pie::Pie::parse(bytes)
        .ok()
        .map(|pie| pie.span().div_ceil(4096))
}

/// Compile le manifeste `text` contre `programs` (nom, octets) : lu,
/// validé, écrit, puis relu comme `init` le fera.
pub fn compile_manifest(text: &str, programs: &[(&str, Vec<u8>)]) -> Result<Vec<u8>, String> {
    let pages = |source: &str| {
        programs
            .iter()
            .find(|(n, _)| *n == source)
            .and_then(|(_, b)| program_pages(b))
    };
    let named = |e: basalte_manifest::BuildError| format!("manifeste : {e}");
    let manifest = text::parse(text).map_err(named)?;
    manifest.validate(Some(&pages)).map_err(named)?;
    let mut out = vec![0u8; MAX_BYTES];
    let len = manifest
        .write(&mut out)
        .ok_or_else(|| "manifeste : trop long".to_string())?;
    out.truncate(len);
    if Manifest::read(&out).as_ref() != Ok(&manifest) {
        return Err("manifeste : relecture différente".to_string());
    }
    Ok(out)
}

/// Image de démarrage : `programs` (`init` d'abord) puis le manifeste
/// `text` compilé contre eux.
pub fn boot_image(programs: &[(&str, Vec<u8>)], text: &str) -> Result<Vec<u8>, String> {
    for (name, bytes) in programs {
        basalte_elf::pie::Pie::parse(bytes).map_err(|e| format!("{name} refusé : {e}"))?;
    }
    let table = compile_manifest(text, programs)?;
    let mut entries: Vec<(&str, &[u8])> =
        programs.iter().map(|(n, b)| (*n, b.as_slice())).collect();
    entries.push((MANIFEST_ENTRY, &table));
    let lens: Vec<usize> = entries.iter().map(|e| e.1.len()).collect();
    let mut image = vec![0u8; basalte_bootimg::image_len(&lens)];
    basalte_bootimg::write(&entries, &mut image)
        .map_err(|e| format!("image de démarrage : {e}"))?;
    Ok(image)
}

#[cfg(test)]
mod tests {
    use basalte_manifest::{Band, Cap};

    use super::*;

    #[test]
    fn the_desktop_manifest_gives_the_screen_the_i8042_and_its_two_lines_only() {
        let manifest = text::parse(BUREAU_MANIFEST).unwrap();
        let [bureau] = manifest.services() else {
            panic!("un seul service attendu");
        };
        assert_eq!(bureau.name(), "bureau");
        assert_eq!(bureau.source(), "bureau");
        // L'ordre fixe les poignées 2 à 6 du processus.
        assert_eq!(
            bureau.caps(),
            [
                Cap::Framebuffer,
                Cap::Ports(0x60, 1),
                Cap::Ports(0x64, 1),
                Cap::Irq(1),
                Cap::Irq(12),
            ]
        );
        assert_eq!(bureau.band, Band::Session);
    }

    #[test]
    fn a_manifest_naming_a_missing_program_is_refused() {
        let err = compile_manifest(BUREAU_MANIFEST, &[]).unwrap_err();
        assert!(err.starts_with("manifeste : "), "{err}");
    }

    #[test]
    fn a_program_that_is_not_a_position_independent_executable_is_refused() {
        let err = boot_image(&[("init", vec![0xAA; 64])], BUREAU_MANIFEST).unwrap_err();
        assert!(err.starts_with("init refusé : "), "{err}");
    }
}
