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
//! - `cargo xtask intel --out <dossier>` : les deux images d'essai de la carte
//!   graphique Intel (voir [`intel`]), jamais livrées ;
//! - `cargo xtask journal <volume> [n]` : relit le journal que ces images ont
//!   gardé sur la partition d'essai, sans rien y écrire ;
//! - `cargo xtask revisions` : la table des révisions du README, tirée de
//!   `dependances.toml`.
//!
//! Options de la machine d'essai : voir [`USAGE`].

mod build;
mod cle;
mod discret;
mod disque;
mod echo;
mod https;
mod image;
mod intel;
mod picture;
mod pins;
mod qemu;
mod qmp;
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

const USAGE: &str = "usage : cargo xtask <build | essai | run | capture [fichier.png] | test [scénario…] | cle --out <dossier> [reprendre] | intel --out <dossier> | journal <volume> [n] | revisions>
  essai            ESP de l'image d'essai (sondes, pilote Wi-Fi qui s'éteint au bout de 40 s), sans la lancer
  intel            deux images d'ESSAI de la carte graphique Intel, dans <dossier>/a et <dossier>/lecture ; jamais sur une clé
  journal          journal gardé par ces images : <volume> est la partition d'essai (ou sa copie), ouverte en lecture seule
options de run, capture et test :
  --mode <L>x<H>   mode d'écran, le plus grand de sa mémoire vidéo (répétable pour test ; « tous » : 832x624, 1360x768, 1920x1080, 2560x1600)
  --tcg            sans KVM
  --sauts-admis    test : un scénario que l'hôte ne peut pas jouer est dit, sans faire échouer le tout
  --sauf <nom>     test : la suite entière moins ce scénario (répétable)
  --memoire <Mio>  mémoire de la machine (768 par défaut)
  --sans-ps2       machine sans contrôleur i8042
option de run et capture :
  --carte          carte graphique qui sait dessiner (virtio-gpu avec Venus, 672 Mio au moins), pour l'ombre des fenêtres
options de build, run, capture et cle (image livrée seulement ; refusées par essai, test, intel, journal et revisions) :
  --micrologiciel-realtek  micrologiciel Realtek (SILEX_WIFI_FW, sinon celui de linux-firmware installé) et sa licence
                           (SILEX_WIFI_LICENCE, sinon LICENCE.rtlwifi_firmware.txt installé), jointe à l'ESP et à la clé
  --micrologiciel-intel    micrologiciel et PNVM d'Intel (SILEX_IWL_UCODE et SILEX_IWL_PNVM) ; refusée par cle";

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
    /// Micrologiciels demandés (`--micrologiciel-intel`,
    /// `--micrologiciel-realtek`).
    wanted: build::Wanted,
    /// Scénarios retirés de la suite entière (`--sauf`).
    except: Vec<String>,
    /// Un scénario que l'hôte ne peut pas jouer n'est pas un échec
    /// (`--sauts-admis`).
    skips: bool,
}

/// Ce que `cargo xtask cle` écrit après avoir vérifié qu'aucun
/// micrologiciel n'est dans l'image : la CI le cherche.
const KEY_WITHOUT_FIRMWARE: &str =
    "clé : aucune entrée iwl_ucode, iwl_pnvm ni rtw8851b_fw dans l'image";

/// L'option qui donne à la machine la carte graphique des scénarios `opale`.
const CARD_OPTION: &str = "--carte";
/// Mémoire sous laquelle le service `rendu` ne démarre pas (mesuré).
const CARD_MEMORY_MIB: u32 = 672;

/// Refuse une machine dont la carte dessine si l'hôte n'a pas ce qu'il faut :
/// `missing`, dit par [`qemu::venus_missing`].
fn drawable(rig: &Rig, missing: Option<&str>) -> io::Result<()> {
    match missing {
        Some(missing) if rig.gpu == qemu::Gpu::Venus => Err(io::Error::other(format!(
            "{CARD_OPTION} : il manque {missing} (Venus : QEMU avec virtio-gpu-gl et virglrenderer)"
        ))),
        _ => Ok(()),
    }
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
    let mut wanted = build::Wanted::default();
    let mut except = Vec::new();
    let mut skips = false;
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
            "--sauf" => except.push(args.next().ok_or_else(|| missing("--sauf"))?.clone()),
            "--sauts-admis" => skips = true,
            build::INTEL_OPTION => wanted.intel = true,
            build::REALTEK_OPTION => wanted.realtek = true,
            "--sans-ps2" => base.i8042 = false,
            CARD_OPTION => base.gpu = qemu::Gpu::Venus,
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
    if base.gpu == qemu::Gpu::Venus && base.memory_mib < CARD_MEMORY_MIB {
        return Err(io::Error::other(format!(
            "{CARD_OPTION} : {CARD_MEMORY_MIB} Mio de mémoire au moins, sans quoi le moteur de rendu ne démarre pas"
        )));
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
    Ok(Options {
        rigs,
        rest,
        out,
        wanted,
        except,
        skips,
    })
}

/// Construit tout, depuis les copies épinglées des dépôts frères ; avec
/// `death`, le pilote PS/2 qui meurt sur commande (scénario de relance) ;
/// avec `cut`, l'`ardoised` qui s'arrête à une étape de l'activation.
fn parts(
    death: bool,
    cut: Option<build::Cut>,
    crl: build::TestCrl,
    intel: bool,
    wanted: build::Wanted,
) -> io::Result<build::Parts> {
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
    build::build_all(death, cut, crl, intel, wanted)
}

/// Construit tout et pose l'ESP ; rend son dossier. Avec `death`, l'ESP
/// d'essai du scénario de relance, dans un autre dossier ; avec `cut`, celle
/// d'un scénario de coupure de l'activation.
/// Les micrologiciels que la ligne de commande demande (`wanted`) n'entrent
/// que dans l'image livrée.
fn esp(death: bool, cut: Option<build::Cut>, wanted: build::Wanted) -> io::Result<PathBuf> {
    esp_built(death, cut, build::TestCrl::Revoking, false, wanted)
}

/// Comme [`esp`], l'image d'essai portant la liste de révocation `crl`
/// (scénarios de révocation) et, avec `intel`, les fichiers Intel d'essai
/// de Quartz (scénario `wifi-intel-essai`), ou l'image livrée au bureau qui
/// ou au moteur d'essai (`twist`), dans un dossier à part. Aucun
/// micrologiciel n'y entre : les scénarios n'en demandent jamais.
fn esp_with(
    death: bool,
    cut: Option<build::Cut>,
    crl: build::TestCrl,
    intel: bool,
    twist: build::Twist,
) -> io::Result<PathBuf> {
    let wanted = build::Wanted {
        twist,
        ..build::Wanted::default()
    };
    esp_built(death, cut, crl, intel, wanted)
}

fn esp_built(
    death: bool,
    cut: Option<build::Cut>,
    crl: build::TestCrl,
    intel: bool,
    wanted: build::Wanted,
) -> io::Result<PathBuf> {
    let parts = parts(death, cut, crl, intel, wanted)?;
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
    let suffix = if death {
        crl.suffix()
    } else {
        wanted.twist.suffix()
    };
    let intel = if death && intel { "-iwl-essai" } else { "" };
    let dir = build::work_dir().join(format!("{name}{suffix}{intel}"));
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
    let esp = esp(false, None, options.wanted)?;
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
/// avec `reprendre`, reconstruit de même et finit une mise à jour interrompue
/// de la clé, si elle est identique.
fn key(options: &Options) -> io::Result<()> {
    let Some(out) = &options.out else {
        return Err(io::Error::other(format!(
            "cle : --out <dossier> attendu\n{USAGE}"
        )));
    };
    // La clé publiée ne porte jamais le micrologiciel d'Intel.
    if options.wanted.intel {
        return Err(io::Error::other(format!(
            "cle : {} refusée, la clé publiée ne porte jamais le micrologiciel Intel (construire avec cargo xtask build {})",
            build::INTEL_OPTION,
            build::INTEL_OPTION
        )));
    }
    let version = env!("CARGO_PKG_VERSION");
    let parts = || parts(false, None, build::TestCrl::Revoking, false, options.wanted);
    if options.rest.first().map(String::as_str) == Some("reprendre") {
        let rebuilt = || Ok(cle::lot(&parts()?, version));
        cle::resume(out, &build::work_dir(), options.wanted.realtek, rebuilt)?;
        println!("clé d'essai reprise : {}", out.display());
        return Ok(());
    }
    let parts = parts()?;
    if build::fit_for_key(&parts.boot_image, &parts.files, options.wanted.realtek)? {
        println!(
            "clé : micrologiciel Realtek {} et sa licence {} sur la clé (voir {}) ; aucune entrée iwl_ucode ni iwl_pnvm",
            build::FIRMWARE_ENTRY,
            build::LICENCE_FILE,
            build::FIRMWARE_NOTE_FILE
        );
    } else {
        println!("{KEY_WITHOUT_FIRMWARE}");
    }
    cle::write(out, &parts, version, &build::work_dir())?;
    println!("clé d'essai : {}", out.display());
    Ok(())
}

/// Refuse `--sauf` ailleurs que dans `test`, où elle serait sans effet.
fn only_for_test(command: &str, options: &Options) -> io::Result<()> {
    if command == "test" || options.except.is_empty() {
        return Ok(());
    }
    Err(io::Error::other(format!(
        "{command} : --sauf ne sert qu'à test : refusée"
    )))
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
    only_for_test(command, &options)?;
    // Là où l'image est celle d'essai (ou sans image), une option de
    // micrologiciel serait sans effet : refusée, pas ignorée en silence.
    if matches!(
        command.as_str(),
        "essai" | "test" | "intel" | "journal" | "revisions"
    ) && options.wanted != build::Wanted::default()
    {
        let option = if options.wanted.intel {
            build::INTEL_OPTION
        } else {
            build::REALTEK_OPTION
        };
        return Err(io::Error::other(format!(
            "{command} : {option} sans effet ici (image d'essai, jamais de micrologiciel) : refusée"
        )));
    }
    let watched = matches!(command.as_str(), "run" | "capture");
    if options.rigs[0].gpu == qemu::Gpu::Venus {
        if !watched {
            return Err(io::Error::other(format!(
                "{command} : {CARD_OPTION} sans effet ici (run et capture seulement) : refusée"
            )));
        }
        let window = || (command == "run").then(qemu::window_missing).flatten();
        drawable(&options.rigs[0], qemu::venus_missing().or_else(window))?;
    }
    match command.as_str() {
        "build" => esp(false, None, options.wanted).map(|_| ()),
        "essai" => esp(true, None, build::Wanted::default()).map(|_| ()),
        "run" => qemu::run_window(
            &esp(false, None, options.wanted)?,
            &build::work_dir().join("run"),
            &options.rigs[0],
        ),
        "capture" => capture(&options),
        "test" => scenario::run(
            &esp_with,
            &options.rigs,
            &options.rest,
            &options.except,
            options.skips,
        ),
        "cle" => key(&options),
        "intel" => {
            let out = options.out.as_ref().ok_or_else(|| {
                io::Error::other(format!("intel : --out <dossier> attendu\n{USAGE}"))
            })?;
            intel::write(out, &|twist| {
                let wanted = build::Wanted {
                    twist,
                    ..build::Wanted::default()
                };
                parts(false, None, build::TestCrl::Revoking, false, wanted)
            })
        }
        "journal" => intel::journal(&options.rest),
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
        assert_eq!(o.wanted, build::Wanted::default());
    }

    /// Les micrologiciels n'entrent que par leur option ; la clé publiée
    /// refuse celle d'Intel avant toute construction.
    #[test]
    fn firmwares_come_by_their_option_and_the_key_refuses_intel() {
        let o = parsed(&["--micrologiciel-intel", "--micrologiciel-realtek"]).unwrap();
        assert!(o.wanted.intel && o.wanted.realtek);
        let o = parsed(&["--out", "k", "--micrologiciel-intel"]).unwrap();
        let error = key(&o).unwrap_err().to_string();
        assert!(
            error.starts_with("cle : --micrologiciel-intel refusée"),
            "{error}"
        );
    }

    /// `--sauf` hors de `test` est une erreur dite, avant toute construction.
    #[test]
    fn leaving_a_scenario_out_is_refused_outside_test() {
        let o = parsed(&["--sauf", "bureau"]).unwrap();
        assert!(only_for_test("test", &o).is_ok());
        assert!(only_for_test("run", &parsed(&[]).unwrap()).is_ok());
        for command in [
            "build",
            "essai",
            "run",
            "capture",
            "cle",
            "intel",
            "journal",
            "revisions",
        ] {
            let error = only_for_test(command, &o).unwrap_err().to_string();
            assert!(
                error.starts_with(&format!("{command} : --sauf ")),
                "{error}"
            );
        }
    }

    /// Une option de micrologiciel là où elle est sans effet (l'image
    /// d'essai, les scénarios, la table des révisions) est une erreur dite,
    /// avant toute construction.
    #[test]
    fn firmware_options_are_refused_where_they_do_nothing() {
        for command in ["essai", "test", "intel", "journal", "revisions"] {
            for option in [build::INTEL_OPTION, build::REALTEK_OPTION] {
                let args = [command.to_string(), option.to_string()];
                let error = run(&args).unwrap_err().to_string();
                assert!(
                    error.starts_with(&format!("{command} : {option} sans effet ici")),
                    "{error}"
                );
            }
        }
    }

    /// La ligne que la CI cherche dit l'absence de tout micrologiciel.
    #[test]
    fn the_key_line_names_every_firmware_entry() {
        for entry in [
            build::IWL_UCODE_ENTRY,
            build::IWL_PNVM_ENTRY,
            build::FIRMWARE_ENTRY,
        ] {
            assert!(KEY_WITHOUT_FIRMWARE.contains(entry));
        }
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

    /// `--carte` donne la carte Venus des scénarios, avec assez de mémoire pour
    /// que le moteur de rendu démarre.
    #[test]
    fn the_drawing_card_comes_by_its_option_with_enough_memory() {
        let o = parsed(&["--carte"]).unwrap();
        assert_eq!(o.rigs[0].gpu, qemu::Gpu::Venus);
        assert_eq!(o.rigs[0].label(), "1360x768-venus");
        assert!(o.rigs[0].memory_mib >= CARD_MEMORY_MIB);
        assert!(parsed(&["--carte", "--memoire", "672"]).is_ok());
        for short in [
            ["--carte", "--memoire", "671"],
            ["--memoire", "671", "--carte"],
        ] {
            let error = parsed(&short).unwrap_err().to_string();
            assert!(error.contains("672 Mio"), "{error}");
        }
    }

    /// Ailleurs que pour une machine qu'on regarde, elle serait sans effet.
    #[test]
    fn the_drawing_card_is_refused_where_it_does_nothing() {
        for command in ["build", "essai", "test", "cle", "revisions"] {
            let args = [command.to_string(), "--carte".to_string()];
            let error = run(&args).unwrap_err().to_string();
            assert!(
                error.starts_with(&format!("{command} : --carte sans effet ici")),
                "{error}"
            );
        }
    }

    /// Ce qui manque à l'hôte est nommé, avant toute construction.
    #[test]
    fn a_host_without_the_drawing_card_is_told_what_it_lacks() {
        let rig = parsed(&["--carte"]).unwrap().rigs[0];
        let error = drawable(&rig, Some("virgl_render_server"))
            .unwrap_err()
            .to_string();
        assert!(error.contains("--carte : il manque virgl_render_server"));
        assert!(drawable(&rig, None).is_ok());
        assert!(drawable(&Rig::DEFAULT, Some("virgl_render_server")).is_ok());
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
