//! Outil d'assemblage de Silex.
//!
//! - `cargo xtask build` : construit tout et pose l'ESP (`target/silex/esp`) ;
//! - `cargo xtask run` : la même chose, puis QEMU dans une fenêtre ;
//! - `cargo xtask capture [fichier.png]` : démarre sans fenêtre, attend le
//!   bureau, écrit une capture d'écran ;
//! - `cargo xtask test [scénario…]` : joue les scénarios (tous par défaut) ;
//! - `cargo xtask cle --out <dossier>` : pose dans le dossier la clé
//!   d'essai (fichiers de l'ESP, sommes SHA-256, mode d'emploi), préparée
//!   à part puis posée en gardant la version d'avant ; `reprendre` finit
//!   une mise à jour interrompue.
//! - `cargo xtask revisions` : la table des révisions du README, tirée de
//!   `dependances.toml`.
//!
//! Options de la machine d'essai : voir [`USAGE`].

mod build;
mod cle;
mod disque;
mod echo;
mod https;
mod image;
mod picture;
mod pins;
mod qemu;
mod relais;
mod scenario;
mod secrets;
mod vnc;

use std::env;
use std::fs;
use std::io;
use std::path::PathBuf;
use std::process::ExitCode;

use qemu::Rig;

const USAGE: &str = "usage : cargo xtask <build | essai | run | capture [fichier.png] | test [scénario…] | cle --out <dossier> [reprendre] | revisions>
  essai            ESP de l'image d'essai (sondes, pilote Wi-Fi qui s'éteint au bout de 40 s), sans la lancer
options de run, capture et test :
  --mode <L>x<H>   mode d'écran, le plus grand de sa mémoire vidéo (répétable pour test ; « tous » : 832x624, 1360x768, 1920x1080, 2560x1600)
  --tcg            sans KVM
  --memoire <Mio>  mémoire de la machine (512 par défaut)
  --sans-ps2       machine sans contrôleur i8042";

/// Modes d'écran éprouvés par `--mode tous` : chacun est le plus grand
/// mode que le micrologiciel offre pour une taille de mémoire vidéo (2, 4,
/// 8 et 16 Mio), donc celui que le chargeur prend.
const MODES: [(u32, u32); 4] = [(832, 624), (1360, 768), (1920, 1080), (2560, 1600)];

/// Ce que la ligne de commande demande après le nom de la commande.
#[derive(Debug, PartialEq, Eq)]
struct Options {
    /// Une machine par mode demandé (la machine ordinaire sinon).
    rigs: Vec<Rig>,
    /// Arguments restants : scénarios ou fichier.
    rest: Vec<String>,
    /// Dossier de la clé d'essai (`--out`).
    out: Option<PathBuf>,
}

fn parse_mode(text: &str) -> Option<(u32, u32)> {
    let (w, h) = text.split_once('x')?;
    Some((w.parse().ok()?, h.parse().ok()?))
}

fn options(args: &[String]) -> io::Result<Options> {
    let mut base = Rig::DEFAULT;
    let mut modes = Vec::new();
    let mut rest = Vec::new();
    let mut out = None;
    let mut args = args.iter();
    let missing = |what: &str| io::Error::other(format!("{what} : valeur absente ou refusée"));
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--mode" => match args.next().map(String::as_str) {
                Some("tous") => modes.extend(MODES),
                Some(text) => modes.push(parse_mode(text).ok_or_else(|| missing("--mode"))?),
                None => return Err(missing("--mode")),
            },
            "--out" => out = Some(PathBuf::from(args.next().ok_or_else(|| missing("--out"))?)),
            "--tcg" => base.kvm = false,
            "--sans-ps2" => base.i8042 = false,
            "--memoire" => {
                base.memory_mib = args
                    .next()
                    .and_then(|m| m.parse().ok())
                    .ok_or_else(|| missing("--memoire"))?;
            }
            other if other.starts_with("--") => {
                return Err(io::Error::other(format!(
                    "option inconnue : {other}\n{USAGE}"
                )));
            }
            _ => rest.push(arg.clone()),
        }
    }
    if modes.is_empty() {
        modes.push((base.width, base.height));
    }
    let rigs = modes
        .into_iter()
        .map(|(width, height)| Rig {
            width,
            height,
            ..base
        })
        .collect();
    Ok(Options { rigs, rest, out })
}

/// Construit tout, depuis les copies épinglées des dépôts frères ; avec
/// `death`, le pilote PS/2 qui meurt sur commande (scénario de relance) ;
/// avec `cut`, l'`ardoised` qui s'arrête à une étape de l'activation.
fn parts(death: bool, cut: Option<build::Cut>, crl: build::TestCrl) -> io::Result<build::Parts> {
    let stale = pins::stale(&build::copies());
    if !stale.is_empty() {
        return Err(io::Error::other(stale.join("\n")));
    }
    if let Some(siblings) = build::root().parent() {
        let altered = pins::altered(&build::copies(), siblings, &build::work_dir().join("pins"));
        if !altered.is_empty() {
            return Err(io::Error::other(altered.join("\n")));
        }
        let blocks = pins::block_protocol(&build::copies());
        if !blocks.is_empty() {
            return Err(io::Error::other(blocks.join("\n")));
        }
        for warning in pins::warnings(siblings) {
            eprintln!("{warning}");
        }
    }
    build::build_all(death, cut, crl)
}

/// Construit tout et pose l'ESP ; rend son dossier. Avec `death`, l'ESP
/// d'essai du scénario de relance, dans un autre dossier ; avec `cut`, celle
/// d'un scénario de coupure de l'activation.
fn esp(death: bool, cut: Option<build::Cut>) -> io::Result<PathBuf> {
    esp_with(death, cut, build::TestCrl::Revoking)
}

/// Comme [`esp`], l'image d'essai portant la liste de révocation `crl`
/// (scénarios de révocation), dans un dossier à part.
fn esp_with(death: bool, cut: Option<build::Cut>, crl: build::TestCrl) -> io::Result<PathBuf> {
    let parts = parts(death, cut, crl)?;
    if cut.is_none() && build::carries_cut(&parts.boot_image) {
        return Err(io::Error::other(
            "l'image de démarrage porte l'ardoised coupé de l'activation : refusée",
        ));
    }
    let name = match (death, cut) {
        (_, Some(c)) => c.esp,
        (true, None) => "esp-mort",
        (false, None) => "esp",
    };
    let suffix = if death { crl.suffix() } else { "" };
    let dir = build::work_dir().join(format!("{name}{suffix}"));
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

fn capture(options: &Options) -> io::Result<()> {
    let esp = esp(false, None)?;
    let rig = options.rigs[0];
    let dir = build::work_dir().join("capture");
    let out = options
        .rest
        .first()
        .map_or_else(|| dir.join("bureau.png"), PathBuf::from);
    let mut machine = qemu::Machine::start(&esp, &dir, &rig)?;
    let picture = scenario::desktop_shown(&mut machine, &rig)?;
    if let Some(parent) = out.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(&out, picture.to_png())?;
    println!("capture : {}", out.display());
    Ok(())
}

/// Construit tout et pose la clé d'essai dans le dossier de `--out` ;
/// avec `reprendre`, finit d'abord une mise à jour interrompue de la clé.
fn key(options: &Options) -> io::Result<()> {
    let Some(out) = &options.out else {
        return Err(io::Error::other(format!(
            "cle : --out <dossier> attendu\n{USAGE}"
        )));
    };
    if options.rest.first().map(String::as_str) == Some("reprendre") {
        cle::resume(out, &build::work_dir())?;
        println!("clé d'essai reprise : {}", out.display());
        return Ok(());
    }
    let parts = parts(false, None, build::TestCrl::Revoking)?;
    if build::carries_cut(&parts.boot_image) {
        return Err(io::Error::other(
            "l'image de démarrage porte l'ardoised coupé de l'activation : pas de clé",
        ));
    }
    cle::write(out, &parts, env!("CARGO_PKG_VERSION"), &build::work_dir())?;
    println!("clé d'essai : {}", out.display());
    Ok(())
}

fn run(args: &[String]) -> io::Result<()> {
    let Some((command, rest)) = args.split_first() else {
        return Err(io::Error::other(USAGE));
    };
    // Lancé par l'émulateur, pour une connexion : ni options ni sortie.
    if command == relais::COMMAND {
        return relais::run(rest);
    }
    let options = options(rest)?;
    match command.as_str() {
        "build" => esp(false, None).map(|_| ()),
        "essai" => esp(true, None).map(|_| ()),
        "run" => qemu::run_window(
            &esp(false, None)?,
            &build::work_dir().join("run"),
            &options.rigs[0],
        ),
        "capture" => capture(&options),
        "test" => scenario::run(&esp_with, &options.rigs, &options.rest),
        "cle" => key(&options),
        // La table des révisions du README, tirée de l'épinglage.
        "revisions" => {
            print!("{}", pins::table(pins::PINS).map_err(io::Error::other)?);
            Ok(())
        }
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

#[cfg(test)]
mod tests {
    use super::*;

    fn parsed(args: &[&str]) -> io::Result<Options> {
        let args: Vec<String> = args.iter().map(ToString::to_string).collect();
        options(&args)
    }

    #[test]
    fn without_options_the_ordinary_machine_plays_what_is_named() {
        let o = parsed(&["clavier"]).unwrap();
        assert_eq!(o.rigs, [Rig::DEFAULT]);
        assert_eq!(o.rest, ["clavier"]);
        assert_eq!(o.out, None);
        let o = parsed(&["--out", "dossier"]).unwrap();
        assert_eq!(o.out, Some(PathBuf::from("dossier")));
    }

    #[test]
    fn each_mode_gives_a_machine_with_the_other_options() {
        let o = parsed(&[
            "--tcg",
            "--mode",
            "800x600",
            "--mode",
            "1024x768",
            "--memoire",
            "256",
        ])
        .unwrap();
        assert_eq!(o.rigs.len(), 2);
        assert_eq!(o.rigs[0].label(), "800x600-tcg-256M");
        assert_eq!(o.rigs[1].label(), "1024x768-tcg-256M");
        assert_eq!(parsed(&["--mode", "tous"]).unwrap().rigs.len(), MODES.len());
        assert_eq!(
            parsed(&["--sans-ps2"]).unwrap().rigs[0].label(),
            "1360x768-sans-ps2"
        );
    }

    #[test]
    fn a_wrong_option_is_refused() {
        for bad in [
            &["--mode"][..],
            &["--out"],
            &["--mode", "800"],
            &["--mode", "axb"],
            &["--memoire", "beaucoup"],
            &["--vite"],
        ] {
            assert!(parsed(bad).is_err(), "{bad:?}");
        }
    }
}
