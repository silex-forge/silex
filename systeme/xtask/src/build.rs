//! Construction de Silex : Galet, le noyau et l'`init` de Basalte depuis
//! les copies épinglées des dépôts frères (`freres/`, posées par
//! `outils/freres.sh` ; tout se compile dans `target/` de ce dépôt), le
//! bureau depuis cet espace de travail, puis l'ESP.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use basalte_boot_info::{BOOT_IMAGE_PATH, KERNEL_PATH};

use crate::image;

/// Cible nue du noyau et des programmes.
const BARE_TARGET: &str = "x86_64-unknown-none";
/// Cible du chargeur.
const UEFI_TARGET: &str = "x86_64-unknown-uefi";
/// Chemin du chargeur que le micrologiciel lance sans configuration.
const LOADER_PATH: &str = "EFI/BOOT/BOOTX64.EFI";
/// Séparateur de `CARGO_ENCODED_RUSTFLAGS`.
const SEPARATOR: &str = "\x1f";
/// Drapeaux du noyau : lié à une adresse fixe.
const KERNEL_FLAGS: [&str; 2] = ["-C", "relocation-model=static"];
/// Drapeaux des programmes : exécutables indépendants de la position,
/// chaque segment au début d'une page (ce qu'exige `basalte_elf::pie`).
const USER_FLAGS: [&str; 4] = [
    "-C",
    "relocation-model=pie",
    "-C",
    "link-arg=-zseparate-loadable-segments",
];

/// Racine de ce dépôt.
pub fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .expect("xtask est dans systeme/xtask")
        .to_path_buf()
}

/// Dossier de travail de l'assemblage (`target/silex`).
pub fn work_dir() -> PathBuf {
    root().join("target").join("silex")
}

/// Dossier des copies épinglées des dépôts frères.
pub fn copies() -> PathBuf {
    root().join("freres")
}

/// Copie épinglée du dépôt frère `name`.
fn sibling(name: &str) -> io::Result<PathBuf> {
    let dir = copies().join(name);
    if dir.join("Cargo.toml").is_file() {
        Ok(dir)
    } else {
        Err(io::Error::other(format!(
            "copie de `{name}` absente de freres/ : lancer outils/freres.sh"
        )))
    }
}

/// Arguments de `cargo` pour compiler `package` en version livrée pour
/// `target` dans `target_dir`, sans jamais récrire un `Cargo.lock`.
fn cargo_args(package: &str, target: &str, features: &[&str], target_dir: &Path) -> Vec<String> {
    let mut args: Vec<String> = [
        "build",
        "--release",
        "--locked",
        "--offline",
        "--target-dir",
    ]
    .map(String::from)
    .to_vec();
    args.push(target_dir.display().to_string());
    args.extend(["-p", package, "--target", target].map(String::from));
    if !features.is_empty() {
        args.push("--features".to_string());
        args.push(features.join(","));
    }
    args
}

/// Une construction : où, quoi, comment.
struct Job<'a> {
    /// Dossier de l'espace de travail Cargo.
    workspace: &'a Path,
    package: &'a str,
    artifact: &'a str,
    target: &'a str,
    features: &'a [&'a str],
    flags: &'a [&'a str],
    /// Sous-dossier de `target/` de ce dépôt.
    target_name: &'a str,
}

/// Compile et rend l'artefact. La sortie de cargo n'est montrée qu'en cas
/// d'échec.
fn build(job: &Job<'_>) -> io::Result<Vec<u8>> {
    let target_dir = root().join("target").join(job.target_name);
    let mut cmd = Command::new("cargo");
    cmd.current_dir(job.workspace)
        .args(cargo_args(
            job.package,
            job.target,
            job.features,
            &target_dir,
        ))
        .env_remove("RUSTFLAGS")
        .env_remove("CARGO_TARGET_DIR")
        .stdin(Stdio::null());
    if job.flags.is_empty() {
        cmd.env_remove("CARGO_ENCODED_RUSTFLAGS");
    } else {
        cmd.env("CARGO_ENCODED_RUSTFLAGS", job.flags.join(SEPARATOR));
    }
    eprintln!("construction : {}", job.package);
    let out = cmd.output()?;
    if !out.status.success() {
        return Err(io::Error::other(format!(
            "la compilation de {} a échoué\n--- sortie de cargo ---\n{}--- fin ---",
            job.package,
            String::from_utf8_lossy(&out.stderr)
        )));
    }
    fs::read(
        target_dir
            .join(job.target)
            .join("release")
            .join(job.artifact),
    )
}

/// Ce que contient l'ESP.
pub struct Parts {
    pub loader: Vec<u8>,
    pub kernel: Vec<u8>,
    pub boot_image: Vec<u8>,
}

/// Construit tout. Le noyau est celui de développement (`debug-syscalls`) :
/// les lignes d'état du bureau passent par `debug_write`.
pub fn build_all() -> io::Result<Parts> {
    let (basalte, galet) = (sibling("basalte")?, sibling("galet")?);
    let root = root();
    let loader = build(&Job {
        workspace: &galet,
        package: "galet",
        artifact: "galet.efi",
        target: UEFI_TARGET,
        features: &[],
        flags: &[],
        target_name: "galet",
    })?;
    let kernel = build(&Job {
        workspace: &basalte,
        package: "basalte-kernel",
        artifact: "basalte-kernel",
        target: BARE_TARGET,
        features: &["debug-syscalls"],
        flags: &KERNEL_FLAGS,
        target_name: "basalte",
    })?;
    let init = build(&Job {
        workspace: &basalte,
        package: "basalte-init",
        artifact: "init",
        target: BARE_TARGET,
        features: &[],
        flags: &USER_FLAGS,
        target_name: "basalte-user",
    })?;
    let bureau = build(&Job {
        workspace: &root,
        package: "silex-bureau",
        artifact: "bureau",
        target: BARE_TARGET,
        features: &[],
        flags: &USER_FLAGS,
        target_name: "user",
    })?;
    let programs = [("init", init), ("bureau", bureau)];
    let boot_image =
        image::boot_image(&programs, image::BUREAU_MANIFEST).map_err(io::Error::other)?;
    Ok(Parts {
        loader,
        kernel,
        boot_image,
    })
}

/// Chemin relatif (séparateur `/`) d'un chemin UEFI absolu.
fn esp_path(uefi_path: &str) -> String {
    uefi_path.trim_start_matches('\\').replace('\\', "/")
}

/// Les fichiers de l'ESP : (chemin relatif, contenu) du chargeur, du noyau
/// et de l'image de démarrage.
pub fn esp_files(parts: &Parts) -> Vec<(String, &[u8])> {
    vec![
        (LOADER_PATH.to_string(), parts.loader.as_slice()),
        (esp_path(KERNEL_PATH), parts.kernel.as_slice()),
        (esp_path(BOOT_IMAGE_PATH), parts.boot_image.as_slice()),
    ]
}

/// Vide `dir` puis y pose l'ESP : chargeur, noyau, image de démarrage.
pub fn write_esp(dir: &Path, parts: &Parts) -> io::Result<()> {
    if dir.exists() {
        fs::remove_dir_all(dir)?;
    }
    for (path, content) in esp_files(parts) {
        let path = dir.join(path);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(path, content)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cargo_never_rewrites_a_lock_file_nor_reaches_the_network() {
        let args = cargo_args("p", "t", &[], Path::new("/x")).join(" ");
        assert_eq!(
            args,
            "build --release --locked --offline --target-dir /x -p p --target t"
        );
        let args = cargo_args("p", "t", &["a", "b"], Path::new("/x")).join(" ");
        assert!(args.ends_with("--features a,b"), "{args}");
    }

    #[test]
    fn uefi_paths_become_relative_paths() {
        assert_eq!(esp_path("\\silex\\kernel.elf"), "silex/kernel.elf");
    }

    #[test]
    fn the_esp_holds_the_loader_the_kernel_and_the_boot_image() {
        let dir = work_dir().join("test-esp");
        let parts = Parts {
            loader: vec![1],
            kernel: vec![2],
            boot_image: vec![3],
        };
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("stale"), b"x").unwrap();
        write_esp(&dir, &parts).unwrap();
        assert!(!dir.join("stale").exists());
        assert_eq!(fs::read(dir.join("EFI/BOOT/BOOTX64.EFI")).unwrap(), [1]);
        assert_eq!(fs::read(dir.join("silex/kernel.elf")).unwrap(), [2]);
        assert_eq!(fs::read(dir.join("silex/boot.img")).unwrap(), [3]);
        fs::remove_dir_all(&dir).unwrap();
    }
}
