//! Outil d'assemblage de Silex.
//!
//! - `cargo xtask build` : construit tout et pose l'ESP (`target/silex/esp`) ;
//! - `cargo xtask run` : la même chose, puis QEMU dans une fenêtre ;
//! - `cargo xtask capture [fichier.png]` : démarre sans fenêtre, attend le
//!   bureau, écrit une capture d'écran ;
//! - `cargo xtask test [scénario…]` : joue les scénarios (tous par défaut).

mod build;
mod image;
mod picture;
mod pins;
mod qemu;
mod scenario;

use std::env;
use std::fs;
use std::io;
use std::path::PathBuf;
use std::process::ExitCode;

const USAGE: &str = "usage : cargo xtask <build | run | capture [fichier.png] | test [scénario…]>";

/// Construit tout et pose l'ESP ; rend son dossier.
fn esp() -> io::Result<PathBuf> {
    if let Some(siblings) = build::root().parent() {
        for warning in pins::warnings(siblings) {
            eprintln!("{warning}");
        }
    }
    let parts = build::build_all()?;
    let dir = build::work_dir().join("esp");
    build::write_esp(&dir, &parts)?;
    eprintln!(
        "ESP : {} (chargeur {} octets, noyau {}, image de démarrage {})",
        dir.display(),
        parts.loader.len(),
        parts.kernel.len(),
        parts.boot_image.len()
    );
    Ok(dir)
}

fn capture(out: Option<&String>) -> io::Result<()> {
    let esp = esp()?;
    let dir = build::work_dir().join("capture");
    let out = out.map_or_else(|| dir.join("bureau.png"), PathBuf::from);
    let mut machine = qemu::Machine::start(&esp, &dir)?;
    let picture = scenario::desktop_shown(&mut machine)?;
    if let Some(parent) = out.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(&out, picture.to_png())?;
    println!("capture : {}", out.display());
    Ok(())
}

fn run(args: &[String]) -> io::Result<()> {
    match args.first().map(String::as_str) {
        Some("build") => esp().map(|_| ()),
        Some("run") => qemu::run_window(&esp()?, &build::work_dir().join("run")),
        Some("capture") => capture(args.get(1)),
        Some("test") => scenario::run(&esp()?, &args[1..]),
        _ => Err(io::Error::other(USAGE)),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("xtask : {e}");
            ExitCode::FAILURE
        }
    }
}
