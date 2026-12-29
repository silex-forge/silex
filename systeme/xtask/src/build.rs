//! Construction de Silex : Galet, le noyau et l'`init` de Basalte, les
//! services de Quartz et d'Ardoise depuis les copies épinglées des dépôts
//! frères (`freres/`, posées par `outils/freres.sh` ; tout se compile dans
//! `target/` de ce dépôt), le bureau et `racine` depuis cet espace de
//! travail, puis l'ESP.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use basalte_image::{KERNEL_RUSTFLAGS, TARGET, USER_RUSTFLAGS};
use silex_pki_essai::{Authority, REVOKED_SERIAL, ROOT_FILE};
use silex_reseau::{NO_SAVED_NETWORK, SAVED_ENTRY, TEST_CRL_ENTRY, TEST_ROOT_ENTRY};

use crate::cle::sha256_hex;
use crate::{image, pins};

/// Cible du chargeur.
const UEFI_TARGET: &str = "x86_64-unknown-uefi";
/// Séparateur de `CARGO_ENCODED_RUSTFLAGS`.
const SEPARATOR: &str = "\x1f";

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
        "--message-format=json-render-diagnostics",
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

/// Les fonctionnalités des briques qui entrent dans ce qui est livré, par
/// paquet. Toute autre arrête la construction, connue ou non : une
/// fonctionnalité nouvelle s'ajoute ici après l'avoir jugée livrable, `default`
/// comprise : du code peut en dépendre.
const DELIVERED: &[(&str, &[&str])] = &[
    ("basalte-sys", &["alloc", "spawn", "start"]),
    ("jaspe-boot", &["atlas"]),
    ("jaspe-theme", &["system"]),
    ("jaspe-ui", &["atlas", "default", "engine"]),
    ("jaspe-widgets", &["atlas", "default", "engine"]),
    (
        "onyx-crypto",
        &[
            "aead", "default", "kdf", "legacy", "password", "random", "sign", "tls",
        ],
    ),
];

/// Refuse une construction où une brique (tout paquet hors du registre public)
/// a une fonctionnalité ni livrable ([`DELIVERED`]), ni demandée (`requested`)
/// pour `package`, le programme construit, ou pour une dépendance nommée
/// (`brique/fonctionnalité`). `said` est ce que cargo dit de tout
/// ce qu'il a construit (`--message-format=json`), dépendances comprises. Les
/// marques jugent les binaires ; ceci voit aussi ce qui n'en porte pas, dont
/// `test-hooks` de Basalte.
fn refuse_trial_features(said: &str, package: &str, requested: &[&str]) -> Result<(), String> {
    let field = |line: &str, start: &str, end: char| {
        let (_, rest) = line.split_once(start)?;
        rest.split_once(end).map(|(value, _)| value.to_string())
    };
    let silent = "cargo ne dit pas tout de ce qu'il a construit";
    let mut judged = 0;
    let mut refused = Vec::new();
    for line in said.lines().filter(|l| l.contains("\"compiler-artifact\"")) {
        let id = field(line, "\"package_id\":\"", '"').ok_or(silent)?;
        let features = field(line, "\"features\":[", ']').ok_or(silent)?;
        judged += 1;
        if id.starts_with("registry+") {
            continue;
        }
        // `…/dossier#nom@version`, ou `…/nom#version` quand ils sont égaux.
        let (path, end) = id.split_once('#').ok_or(silent)?;
        let name = end
            .split_once('@')
            .map_or_else(|| path.rsplit('/').next().unwrap_or(path), |(name, _)| name);
        let delivered = |feature: &str| {
            DELIVERED
                .iter()
                .any(|(brick, known)| *brick == name && known.contains(&feature))
        };
        refused.extend(
            features
                .split(',')
                .map(|feature| feature.trim().trim_matches('"'))
                .filter(|feature| !feature.is_empty() && !delivered(feature))
                .filter(|feature| name != package || !requested.contains(feature))
                .map(|feature| format!("{name}/{feature}"))
                .filter(|named| !requested.contains(&named.as_str())),
        );
    }
    if judged == 0 {
        return Err(silent.to_string());
    }
    refused.sort();
    refused.dedup();
    if refused.is_empty() {
        return Ok(());
    }
    Err(format!(
        "{package} construit avec {}, ni livrable ni demandé",
        refused.join(", ")
    ))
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
    /// Variables d'environnement de la construction (la table des clients
    /// d'`ardoised`).
    env: &'a [(&'a str, &'a str)],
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
        .env_remove(ARDOISE_CLIENTS)
        .env_remove(CUT_STEP)
        .envs(job.env.iter().copied())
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
    refuse_trial_features(
        &String::from_utf8_lossy(&out.stdout),
        job.package,
        job.features,
    )
    .map_err(io::Error::other)?;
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
    /// Fichiers posés à la racine de l'ESP et de la clé : licence d'un
    /// micrologiciel porté et texte qui le dit, licence du shell.
    pub files: Vec<(String, Vec<u8>)>,
}

/// Fonctionnalité du pilote PS/2 de Quartz qui le fait mourir une fois, à
/// la première touche F12 : pour le scénario de relance seulement.
const DEATH_FEATURE: &str = "essai-mort";

/// Fonctionnalité du pilote NVMe de Quartz qui met dans son binaire le
/// code qui écrit ; seul le relais d'écriture, borné à la partition
/// d'essai, en fait usage.
const WRITE_FEATURE: &str = "ecriture";

/// Fonctionnalité du service de fichiers d'Ardoise qui pose son volume sur
/// la partition d'essai, servie par le relais d'écriture de Quartz.
const PARTITION_FEATURE: &str = "partition";

/// Les étapes de l'activation d'Ardoise (0.21.2), dans l'ordre : l'aléa
/// tiré, les superblocs effacés, les blocs remis à zéro, le volume neuf
/// construit, l'activation validée. Un `ardoised` d'essai s'arrête après
/// l'une d'elles (scénarios `chiffre-coupure-<étape>`).
pub const CUT_STEPS: [&str; 5] = ["alea", "superblocs", "blocs", "construit", "active"];

/// Fonctionnalité d'`ardoised` qui l'arrête après l'étape nommée par
/// [`CUT_STEP`] à la construction ; jamais dans l'image de la clé (marque
/// `ARDOISE-TEST-BUILD`, que `cle` refuse).
const CUT_FEATURE: &str = "essai-coupure";

/// Variable de construction d'`ardoised` qui nomme l'étape de l'arrêt.
const CUT_STEP: &str = "ARDOISE_COUPE_ACTIVATION";

/// Ce qui distingue l'`ardoised` coupé à une étape : fonctionnalité,
/// variable de construction, dossier de construction, dossier de l'ESP.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cut {
    pub features: &'static [&'static str],
    pub step: (&'static str, &'static str),
    pub target: &'static str,
    pub esp: &'static str,
}

/// L'`ardoised` coupé après `step` ; `None` : étape inconnue.
#[must_use]
pub fn cut_of(step: &str) -> Option<Cut> {
    let (step, target, esp) = match step {
        "alea" => ("alea", "ardoise-coupe-alea", "esp-coupe-alea"),
        "superblocs" => (
            "superblocs",
            "ardoise-coupe-superblocs",
            "esp-coupe-superblocs",
        ),
        "blocs" => ("blocs", "ardoise-coupe-blocs", "esp-coupe-blocs"),
        "construit" => (
            "construit",
            "ardoise-coupe-construit",
            "esp-coupe-construit",
        ),
        "active" => ("active", "ardoise-coupe-active", "esp-coupe-active"),
        _ => return None,
    };
    Some(Cut {
        features: &[CUT_FEATURE, PARTITION_FEATURE],
        step: (CUT_STEP, step),
        target,
        esp,
    })
}

/// L'image porte-t-elle l'`ardoised` coupé (sa marque ou son message
/// d'arrêt) ? Comme `scripts/sans-coupure.sh` d'Ardoise : jamais dans
/// l'ESP de version ni sur la clé.
#[must_use]
pub fn carries_cut(image: &[u8]) -> bool {
    const SIGNS: [&[u8]; 2] = [
        b"ARDOISE-TEST-BUILD: ardoised essai-coupure",
        b"stopped after this activation step",
    ];
    SIGNS
        .iter()
        .any(|sign| image.windows(sign.len()).any(|w| w == *sign))
}

/// Fonctionnalité du bureau de l'image d'essai : volume de fichiers rempli
/// à la demande (scénario du volume plein), dossier privé de `reseau`
/// cherché au démarrage (scénario `prive`).
const FULL_FEATURE: &str = "essai-plein";

/// Fonctionnalité du bureau de l'image livrée, à ceci près qu'il fait compter à
/// Jaspe ce que les Terminal gardent (scénario `terminal-memoire`) ; jamais
/// dans l'image de la clé (marque `SILEX-TEST-BUILD`, que `cle` refuse).
const COUNT_FEATURE: &str = "essai-compte";

/// Fonctionnalité du bureau : le premier remplissage du moteur de rendu s'arrête,
/// Réglages à moitié copié.
const SLOW_FEATURE: &str = "essai-lent";
/// Fonctionnalité de `silex-bureau` : la mémoire d'une fenêtre partagée reprise
/// sous la peinture.
const TAKEN_FEATURE: &str = "essai-repris";
/// Fonctionnalité du bureau : entrées et images datées (scénarios `fluidite*`).
const TIMED_FEATURE: &str = "essai-fluidite";

/// Variable de construction d'`ardoised` qui porte sa table des clients :
/// `rang:nom:espace[:fichier,…]`, entrées séparées par `;`.
const ARDOISE_CLIENTS: &str = "ARDOISE_CLIENTS";

/// Fonctionnalité du service `reseau` qui en fait un service de Basalte.
const SERVICE_FEATURE: &str = "service";

/// Fonctionnalité du service `reseau` qui, l'adresse obtenue, résout un nom
/// et fait passer un écho TCP par le serveur d'essai de l'hôte : pour le
/// scénario du réseau seulement.
const PROBE_FEATURE: &str = "essai-sonde";

/// Fonctionnalité du pilote Wi-Fi qui, au bout de [`WIFI_TRIAL_SECONDS`],
/// arrête le DMA, éteint la carte et ne sert plus : image d'essai
/// seulement, pour que la carte prêtée à l'émulateur soit rendue éteinte.
const WIFI_TRIAL_FEATURE: &str = "essai-arret";

/// Drapeaux du gestionnaire de réseau : ceux de tout programme, plus les
/// moteurs logiciels qu'Onyx exige sur la cible nue (à temps constant,
/// sans instructions vectorielles ni détection du processeur) — SHA-1 et
/// AES pour WPA2 (`tourmaline-wpa`), Poly1305, ChaCha20, POLYVAL, SHA-2 et
/// Curve25519 pour TLS 1.3 (`tourmaline-tls`) ; les options de la cible
/// nue de Tourmaline 0.6.0.
const RESEAU_RUSTFLAGS: &[&str] = &[
    "-C",
    "relocation-model=pie",
    "-C",
    "link-arg=-zseparate-loadable-segments",
    "--cfg",
    "aes_backend=\"soft\"",
    "--cfg",
    "sha1_backend=\"soft\"",
    "--cfg",
    "poly1305_backend=\"soft\"",
    "--cfg",
    "chacha20_backend=\"soft\"",
    "--cfg",
    "polyval_backend=\"soft\"",
    "--cfg",
    "sha2_backend=\"soft\"",
    "--cfg",
    "curve25519_dalek_backend=\"serial\"",
];

/// Drapeaux des services d'Ardoise : ceux de tout programme, plus les
/// moteurs logiciels qu'Onyx exige sur la cible nue, que la configuration
/// d'Ardoise (`.cargo/config.toml`) pose et que `RUSTFLAGS` remplacerait :
/// Ardoise 0.21.0 chiffre au repos (Poly1305, ChaCha20, SHA-2).
const ARDOISE_RUSTFLAGS: &[&str] = &[
    "-C",
    "relocation-model=pie",
    "-C",
    "link-arg=-zseparate-loadable-segments",
    "--cfg",
    "poly1305_backend=\"soft\"",
    "--cfg",
    "chacha20_backend=\"soft\"",
    "--cfg",
    "sha2_backend=\"soft\"",
];

/// Entrée de l'image qui porte la table des droits par puce du
/// gestionnaire de périphériques (Quartz 0.35.0, [`image::CHIP_RIGHTS`]).
pub const CHIP_RIGHTS_ENTRY: &str = "chip_rights";
/// Entrée de l'image qui porte le micrologiciel de la carte Wi-Fi.
pub const FIRMWARE_ENTRY: &str = "rtw8851b_fw";
/// Variable qui désigne le micrologiciel Realtek (`.bin`, ou `.zst`
/// décompressé par `zstd`) ; à défaut, celui que Linux installe. Lue
/// seulement avec [`REALTEK_OPTION`].
pub const FIRMWARE_VAR: &str = "SILEX_WIFI_FW";
/// Micrologiciel installé par Linux (paquet `linux-firmware`).
const FIRMWARE_PATHS: [&str; 2] = [
    "/usr/lib/firmware/rtw89/rtw8851b_fw-1.bin",
    "/usr/lib/firmware/rtw89/rtw8851b_fw-1.bin.zst",
];
/// Variable qui désigne le texte de licence du micrologiciel Realtek
/// (`LICENCE.rtlwifi_firmware.txt` de `linux-firmware`) ; à défaut, celui
/// que le paquet installe. Exigé avec [`REALTEK_OPTION`].
pub const LICENCE_VAR: &str = "SILEX_WIFI_LICENCE";
/// Où les paquets de `linux-firmware` installent ce texte.
const LICENCE_PATHS: [&str; 3] = [
    "/usr/share/licenses/linux-firmware-realtek/LICENCE.rtlwifi_firmware.txt",
    "/usr/share/licenses/linux-firmware/LICENCE.rtlwifi_firmware.txt",
    "/usr/lib/firmware/LICENCE.rtlwifi_firmware.txt",
];
/// Nom du texte de licence posé à la racine de l'ESP et de la clé.
pub const LICENCE_FILE: &str = "LICENCE.rtlwifi_firmware.txt";
/// Texte posé à côté, qui dit que l'image porte ce micrologiciel.
pub const FIRMWARE_NOTE_FILE: &str = "MICROLOGICIELS.txt";
/// Taille au plus du texte de licence.
const LICENCE_MAX: u64 = 64 << 10;
/// Entrée de l'image qui porte le micrologiciel de la carte Intel AX211.
pub const IWL_UCODE_ENTRY: &str = "iwl_ucode";
/// Entrée de l'image qui porte le PNVM de la carte Intel AX211.
pub const IWL_PNVM_ENTRY: &str = "iwl_pnvm";
/// Variable qui désigne le micrologiciel Intel (`.ucode`, ou `.zst`),
/// lue seulement avec [`INTEL_OPTION`] ; jamais cherché ailleurs.
pub const IWL_UCODE_VAR: &str = "SILEX_IWL_UCODE";
/// Variable qui désigne le PNVM Intel (`.pnvm` ou `.zst`), lue seulement
/// avec [`INTEL_OPTION`].
pub const IWL_PNVM_VAR: &str = "SILEX_IWL_PNVM";
/// Option de `cargo xtask build` et `run` qui fait entrer dans l'image le
/// micrologiciel et le PNVM d'Intel ; `cle` (la clé publiée) la refuse.
pub const INTEL_OPTION: &str = "--micrologiciel-intel";
/// Option qui fait entrer dans l'image le micrologiciel Realtek.
pub const REALTEK_OPTION: &str = "--micrologiciel-realtek";
/// Taille au plus d'un micrologiciel, lu ou décompressé (le fichier 89
/// d'Intel fait environ 1,9 Mio, celui de Realtek environ 1,2 Mio).
pub const FIRMWARE_MAX: u64 = 8 << 20;
/// Taille au plus d'un PNVM (celui de l'AX211 fait 55 072 octets ; le
/// pilote n'en prend que 128 Kio par partie).
pub const PNVM_MAX: u64 = 1 << 20;
/// Variable qui désigne le fichier du réseau enregistré (`ssid=`,
/// `psk=`) ; sans elle, l'image n'en porte aucun.
pub const SAVED_VAR: &str = "SILEX_WIFI_RESEAU";

/// Entrée de l'image de démarrage qui porte le moteur de rendu d'Opale, que
/// `rendud` seul lit et lance.
pub const ENGINE_ENTRY: &str = "opaled";
/// Entrée de l'image de démarrage qui porte le shell, que `terminald` seul
/// lit.
pub const SHELL_ENTRY: &str = "nacre";
/// Taille au plus de cet exécutable (4,1 Mo en 0.2.0).
const SHELL_MAX: u64 = 16 << 20;
/// Nom de son texte de licence, posé à la racine de l'ESP et de la clé.
pub const SHELL_LICENCE_FILE: &str = "LICENCE.nacre.txt";
/// La licence de `nacre` et de `brush`, dont il est le port (MIT), telle que
/// son dépôt la porte, précédée d'où il vient.
const SHELL_LICENCE: &str = include_str!("../../licences/nacre.txt");

/// Les licences des crates que le shell lie, publiées avec lui : leur nom
/// dans `freres/nacre/`, sur l'ESP et sur la clé.
pub const SHELL_LICENCES_FILE: &str = "LICENCES-TIERCES.txt";
/// Taille au plus de ce texte (1,5 Mo en 0.2.0).
const SHELL_LICENCES_MAX: u64 = 8 << 20;

/// Ce que pose `outils/shell.sh`.
fn shell_file(name: &str) -> PathBuf {
    copies().join("nacre").join(name)
}

/// Le fichier `path` que pose `outils/shell.sh`, d'empreinte `pin`.
///
/// # Errors
/// Fichier absent, trop gros ou d'une autre empreinte, nommé `what`.
fn pinned(path: &Path, what: &str, max: u64, pin: &str) -> io::Result<Vec<u8>> {
    let bytes = read_firmware(path, what, max)?;
    let sum = sha256_hex(&bytes);
    if sum != pin {
        return Err(io::Error::other(format!(
            "{what}, {} : empreinte {sum}, {pin} attendue",
            path.display()
        )));
    }
    Ok(bytes)
}

/// Une image qui porte le shell part avec ses deux textes de licence.
///
/// # Errors
/// Image illisible, ou l'un des textes manque dans `files`.
pub fn shell_licensed(image: &[u8], files: &[(String, Vec<u8>)]) -> io::Result<()> {
    let parsed = basalte_bootimg::Image::parse(image)
        .map_err(|e| io::Error::other(format!("image de démarrage illisible : {e:?}")))?;
    if parsed.find(SHELL_ENTRY).is_none() {
        return Ok(());
    }
    for name in [SHELL_LICENCE_FILE, SHELL_LICENCES_FILE] {
        if !files.iter().any(|(n, text)| n == name && !text.is_empty()) {
            return Err(io::Error::other(format!(
                "l'image de démarrage porte {SHELL_ENTRY} sans {name} : pas de clé"
            )));
        }
    }
    Ok(())
}

/// Ce qui va sur la clé, contrôlé à la construction comme à la reprise :
/// pas d'`ardoised` coupé ; le shell et ses licences joints, aux empreintes
/// de `dependances.toml` ; aucun micrologiciel d'Intel ; celui de Realtek
/// seulement si `realtek` (l'option) et avec sa licence. Rend si l'image
/// porte ce dernier.
///
/// # Errors
/// Image illisible, ou la première règle qui n'est pas tenue.
pub fn fit_for_key(image: &[u8], files: &[(String, Vec<u8>)], realtek: bool) -> io::Result<bool> {
    let refused = |why: String| Err(io::Error::other(format!("{why} : pas de clé")));
    if carries_cut(image) {
        return refused("l'image de démarrage porte l'ardoised coupé de l'activation".into());
    }
    if let Err(why) = image::trial_traces(image) {
        return refused(why);
    }
    shell_licensed(image, files)?;
    let parsed = basalte_bootimg::Image::parse(image)
        .map_err(|e| io::Error::other(format!("image de démarrage illisible : {e:?}")))?;
    if let Some(entry) = parsed.find(SHELL_ENTRY) {
        let texts = files.iter().find(|(n, _)| n == SHELL_LICENCES_FILE);
        for (what, bytes, pin) in [
            (
                SHELL_ENTRY,
                parsed.bytes(&entry),
                pins::shell_sum(pins::PINS),
            ),
            (
                SHELL_LICENCES_FILE,
                texts.map_or(&[][..], |(_, text)| text),
                pins::shell_licences_sum(pins::PINS),
            ),
        ] {
            if sha256_hex(bytes) != pin.map_err(io::Error::other)? {
                return refused(format!("{what} n'a pas l'empreinte de dependances.toml"));
            }
        }
    }
    let entries = firmware_entries(image)?;
    if let Some(intel) = entries.iter().find(|e| **e != FIRMWARE_ENTRY) {
        return refused(format!("l'image de démarrage porte {intel}"));
    }
    let carried = entries.contains(&FIRMWARE_ENTRY);
    if carried && !(realtek && files.iter().any(|(n, _)| n == LICENCE_FILE)) {
        return refused(format!(
            "l'image de démarrage porte {FIRMWARE_ENTRY} sans {REALTEK_OPTION} ni sa licence"
        ));
    }
    Ok(carried)
}

/// L'exécutable du shell pour l'image livrée : le fichier `path`, s'il a
/// l'empreinte `pin`.
///
/// # Errors
/// Fichier absent, trop gros, d'une autre empreinte que `pin`, ou qui n'est
/// pas un exécutable de Silex.
fn shell_binary(path: &Path, pin: &str) -> io::Result<Vec<u8>> {
    const WHAT: &str = "shell nacre (outils/freres.sh le pose)";
    let bytes = pinned(path, WHAT, SHELL_MAX, pin)?;
    basalte_elf::pie::Pie::parse(&bytes).map_err(|e| {
        io::Error::other(format!(
            "{WHAT}, {} : pas un exécutable de Silex : {e:?}",
            path.display()
        ))
    })?;
    Ok(bytes)
}

/// Les micrologiciels demandés par la ligne de commande : sans l'option,
/// rien n'entre, quoi que dise l'environnement.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Wanted {
    /// [`REALTEK_OPTION`].
    pub realtek: bool,
    /// [`INTEL_OPTION`].
    pub intel: bool,
    /// Ce qu'un scénario change à l'image livrée, sans option de ligne de
    /// commande.
    pub twist: Twist,
}

/// L'image livrée, un seul programme remplacé par le sien d'essai (marqué,
/// refusé par `cle`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Twist {
    /// Rien : l'image livrée.
    #[default]
    None,
    /// Le bureau dit ce que ses Terminal gardent ([`COUNT_FEATURE`]).
    Counted,
    /// Le bureau arrête un moment le premier remplissage du moteur
    /// ([`SLOW_FEATURE`]).
    SlowFill,
    /// Une mémoire prêtée au bureau est reprise pendant qu'il y peint
    /// ([`TAKEN_FEATURE`]).
    MemoryTaken,
    /// Le bureau date ses entrées et ses images ([`TIMED_FEATURE`]).
    Timed,
    /// `rendud` tue le premier moteur en pleine séance.
    EngineDies,
    /// Un moteur qui dit oui à tout et ne dit jamais avoir oublié
    /// ([`LIAR_FEATURE`]).
    EngineLies,
    /// Un moteur qui cesse de lire à la place d'Opale ([`MUTE_FEATURE`]).
    EngineMute,
    /// L'image A de l'essai de la carte Intel : l'image livrée et `retourd`,
    /// qui garde le journal et redémarre la machine.
    IntelWithout,
    /// L'image `lecture` : la même, avec `quartz-igdd`, qui examine la carte puis
    /// joue la reprise de l'écran à blanc, et le gestionnaire qui s'y prête.
    IntelReading,
}

/// Le noyau de l'essai de la carte Intel (Basalte, constructions d'essai) : il
/// ne dessine pas un point à l'écran, et redémarre la machine 240 s après la
/// mise en route de sa minuterie, ou aussitôt après une panique.
const TRIAL_KERNEL: &[&str] = &["trial-quiet-screen", "trial-deadline", "test-build"];

/// La répétition à blanc de Quartz, pour `quartz-devmgr` et `quartz-igdd`, et
/// ce qu'elle entraîne, dit en entier : [`refuse_trial_features`] refuse le
/// reste, carte feinte comprise.
const REHEARSAL: &[&str] = &[
    "essai-repetition",
    "essai-reprise",
    "quartz-igd/essai-repetition",
];

impl Twist {
    /// Une des deux images de l'essai de la carte Intel.
    #[must_use]
    pub const fn intel(self) -> bool {
        matches!(self, Self::IntelWithout | Self::IntelReading)
    }

    /// Les fonctionnalités du noyau de cette image, et son dossier : noyau
    /// livré, sauf pour l'essai de la carte Intel.
    const fn kernel(self) -> (&'static [&'static str], &'static str) {
        if self.intel() {
            (TRIAL_KERNEL, "basalte-essai")
        } else {
            (&[], "basalte")
        }
    }

    /// Les fonctionnalités de `quartz-devmgr` et de `quartz-igdd` dans cette
    /// image, et leur dossier : aucune, sauf pour l'image `lecture`.
    const fn quartz(self) -> (&'static [&'static str], &'static str) {
        if matches!(self, Self::IntelReading) {
            (REHEARSAL, "quartz-repetition")
        } else {
            (&[], "quartz")
        }
    }

    /// Ce qui distingue le dossier de cette image.
    #[must_use]
    pub const fn suffix(self) -> &'static str {
        match self {
            Self::None => "",
            Self::Counted => "-compte",
            Self::SlowFill => "-lent",
            Self::MemoryTaken => "-repris",
            Self::Timed => "-fluidite",
            Self::EngineDies => "-moteur-mort",
            Self::EngineLies => "-moteur-menteur",
            Self::EngineMute => "-moteur-muet",
            Self::IntelWithout => "-intel-a",
            Self::IntelReading => "-intel-lecture",
        }
    }
}

/// Fonctionnalité de `silex-rendu` : le moteur menteur (binaire `menteur`).
const LIAR_FEATURE: &str = "essai-menteur";
/// Fonctionnalité de `silex-rendu` : le même, qui cesse de lire.
const MUTE_FEATURE: &str = "essai-muet";

/// Les micrologiciels d'une image, et ce qu'il faut en dire à qui la
/// construit.
#[derive(Debug, Default)]
pub struct Firmwares {
    /// Entrées de l'image (nom, octets).
    pub entries: Vec<(&'static str, Vec<u8>)>,
    /// Fichiers à poser à côté de l'image ([`Parts::files`]).
    pub files: Vec<(String, Vec<u8>)>,
    /// Lignes à écrire sur la sortie : variables ignorées, licence.
    pub notices: Vec<String>,
}

/// Ce que `linux-firmware` a installé sur la machine de construction : où
/// chercher le micrologiciel Realtek et sa licence sans variable.
pub struct Installed<'a> {
    pub firmware: &'a [PathBuf],
    pub licence: &'a [PathBuf],
}

#[cfg(test)]
impl Installed<'_> {
    /// Rien d'installé.
    pub const NONE: Installed<'static> = Installed {
        firmware: &[],
        licence: &[],
    };
}

/// Les micrologiciels de l'image : pour l'image d'essai (`test`), aucun,
/// l'environnement ignoré ; sinon ceux que `wanted` demande, désignés par
/// `env` (ou, pour Realtek, pris dans `installed`), lus bornés et vérifiés.
/// Le micrologiciel Realtek exige son texte de licence, joint à l'image
/// avec un texte qui dit qu'elle le porte. Une variable posée sans son
/// option est ignorée, et c'est dit.
///
/// # Errors
/// Option sans ses fichiers (licence comprise), fichier illisible, trop
/// gros ou mal formé : l'erreur nomme la variable et le fichier.
pub fn firmwares(
    test: bool,
    wanted: Wanted,
    env: &dyn Fn(&str) -> Option<std::ffi::OsString>,
    installed: &Installed,
) -> io::Result<Firmwares> {
    let mut out = Firmwares::default();
    let given = |name: &str| env(name).filter(|v| !v.is_empty()).map(PathBuf::from);
    let posed: Vec<&str> = [FIRMWARE_VAR, LICENCE_VAR, IWL_UCODE_VAR, IWL_PNVM_VAR]
        .into_iter()
        .filter(|name| env(name).is_some())
        .collect();
    if test {
        if !posed.is_empty() {
            out.notices.push(format!(
                "{} posée(s) mais ignorée(s) : l'image d'essai ne porte aucun micrologiciel",
                posed.join(", ")
            ));
        }
        return Ok(out);
    }
    let found = |var: &str, paths: &[PathBuf]| {
        given(var).or_else(|| paths.iter().find(|p| p.is_file()).cloned())
    };
    if wanted.realtek {
        let path = found(FIRMWARE_VAR, installed.firmware).ok_or_else(|| {
            io::Error::other(format!(
                "{REALTEK_OPTION} : ni {FIRMWARE_VAR} ni micrologiciel installé"
            ))
        })?;
        let licence = found(LICENCE_VAR, installed.licence).ok_or_else(|| {
            io::Error::other(format!(
                "{REALTEK_OPTION} : licence du micrologiciel introuvable, ni {LICENCE_VAR} ni {LICENCE_FILE} installé par linux-firmware : refusé"
            ))
        })?;
        let bytes = read_firmware(&path, FIRMWARE_VAR, FIRMWARE_MAX)?;
        check_realtek(&bytes, &path)?;
        let text = read_firmware(&licence, LICENCE_VAR, LICENCE_MAX)?;
        check_licence(&text, &licence)?;
        let name = path
            .file_name()
            .map_or_else(String::new, |n| n.to_string_lossy().into_owned());
        out.notices.push(format!(
            "image avec micrologiciel Realtek ({name}, {} octets dans l'image) : licence {LICENCE_FILE} jointe, ne pas publier sans elle",
            bytes.len()
        ));
        out.files.push((LICENCE_FILE.to_string(), text));
        out.files.push((
            FIRMWARE_NOTE_FILE.to_string(),
            firmware_note(&name, bytes.len()),
        ));
        out.entries.push((FIRMWARE_ENTRY, bytes));
    } else {
        let realtek: Vec<&str> = [FIRMWARE_VAR, LICENCE_VAR]
            .into_iter()
            .filter(|name| env(name).is_some())
            .collect();
        if !realtek.is_empty() {
            out.notices.push(format!(
                "{} posée(s) mais ignorée(s) sans {REALTEK_OPTION}",
                realtek.join(", ")
            ));
        }
    }
    if wanted.intel {
        let missing = |name: &str| {
            io::Error::other(format!(
                "{INTEL_OPTION} : {name} attendue (fichier non vide)"
            ))
        };
        let ucode = given(IWL_UCODE_VAR).ok_or_else(|| missing(IWL_UCODE_VAR))?;
        let pnvm = given(IWL_PNVM_VAR).ok_or_else(|| missing(IWL_PNVM_VAR))?;
        let ucode_bytes = read_firmware(&ucode, IWL_UCODE_VAR, FIRMWARE_MAX)?;
        check_ucode(&ucode_bytes, &ucode)?;
        let pnvm_bytes = read_firmware(&pnvm, IWL_PNVM_VAR, PNVM_MAX)?;
        check_pnvm(&pnvm_bytes, &pnvm)?;
        out.entries.push((IWL_UCODE_ENTRY, ucode_bytes));
        out.entries.push((IWL_PNVM_ENTRY, pnvm_bytes));
        out.notices.push(
            "image avec micrologiciel Intel : ne pas publier sans la licence LICENCE.iwlwifi_firmware de linux-firmware ; la clé publiée n'en porte jamais"
                .to_string(),
        );
    } else {
        let intel: Vec<&str> = [IWL_UCODE_VAR, IWL_PNVM_VAR]
            .into_iter()
            .filter(|name| env(name).is_some())
            .collect();
        if !intel.is_empty() {
            out.notices.push(format!(
                "{} posée(s) mais ignorée(s) sans {INTEL_OPTION}",
                intel.join(", ")
            ));
        }
    }
    Ok(out)
}

/// Les micrologiciels de l'image livrée que la ligne de commande demande,
/// l'environnement du processus lu ; les avis écrits sur la sortie
/// d'erreur.
///
/// # Errors
/// Celles de [`firmwares`].
fn shipped_firmwares(test: bool, wanted: Wanted) -> io::Result<Firmwares> {
    let firmware: Vec<PathBuf> = FIRMWARE_PATHS.iter().map(PathBuf::from).collect();
    let licence: Vec<PathBuf> = LICENCE_PATHS.iter().map(PathBuf::from).collect();
    let installed = Installed {
        firmware: &firmware,
        licence: &licence,
    };
    let found = firmwares(test, wanted, &|name| std::env::var_os(name), &installed)?;
    for notice in &found.notices {
        eprintln!("{notice}");
    }
    Ok(found)
}

/// Le micrologiciel Realtek est-il un fichier qu'accepte le pilote ?
/// Vérifié par l'analyse même de Quartz (`quartz_rtw89::firmware`) : une
/// entrée au moins, pour une version de puce quelconque, doit se lire
/// (la version de la puce n'est connue qu'à l'exécution).
fn check_realtek(bytes: &[u8], path: &Path) -> io::Result<()> {
    use quartz_rtw89::firmware::{Image, select};
    let mut last = None;
    for cv in 0..=u8::MAX {
        match select(bytes, cv).and_then(Image::parse) {
            Ok(_) => return Ok(()),
            Err(e) => last = Some(e),
        }
    }
    Err(io::Error::other(format!(
        "{FIRMWARE_VAR} ({}) : pas un micrologiciel rtw89 accepté ({last:?})",
        path.display()
    )))
}

/// Le texte de licence est-il celui de Realtek ? Un texte, qui nomme
/// Realtek ; rien de plus n'est vérifié.
fn check_licence(text: &[u8], path: &Path) -> io::Result<()> {
    match std::str::from_utf8(text) {
        Ok(t) if t.contains("Realtek") => Ok(()),
        _ => Err(io::Error::other(format!(
            "{LICENCE_VAR} ({}) : pas le texte de licence de Realtek ({LICENCE_FILE})",
            path.display()
        ))),
    }
}

/// Le texte qui dit, à côté de l'image, qu'elle porte le micrologiciel
/// Realtek et sous quelle licence.
fn firmware_note(name: &str, len: usize) -> Vec<u8> {
    format!(
        "Cette image porte le micrologiciel Realtek de la carte Wi-Fi RTL8851BE\n\
         (entrée {FIRMWARE_ENTRY} de silex/boot.img, tirée de {name}, {len} octets),\n\
         tel que linux-firmware le distribue, non modifié. Il est sous la licence\n\
         de Realtek jointe ({LICENCE_FILE}) : qui distribue cette image doit y\n\
         joindre ce texte. Elle ne porte aucun micrologiciel Intel.\n"
    )
    .into_bytes()
}

/// Le `.ucode` est-il un micrologiciel qu'accepte le pilote ? Vérifié par
/// l'analyse même de Quartz (`quartz_iwlwifi::ucode`).
fn check_ucode(bytes: &[u8], path: &Path) -> io::Result<()> {
    quartz_iwlwifi::ucode::Ucode::parse(bytes)
        .map(|_| ())
        .map_err(|e| {
            io::Error::other(format!(
                "{IWL_UCODE_VAR} ({}) : pas un micrologiciel iwlwifi accepté ({e:?})",
                path.display()
            ))
        })
}

/// Le PNVM est-il un fichier qu'accepte le pilote ? Vérifié en entier par
/// l'analyse de Quartz (`quartz_iwlwifi::pnvm::Pnvm::largest`).
fn check_pnvm(bytes: &[u8], path: &Path) -> io::Result<()> {
    quartz_iwlwifi::pnvm::Pnvm::largest(bytes, true)
        .map(|_| ())
        .map_err(|e| {
            io::Error::other(format!(
                "{IWL_PNVM_VAR} ({}) : pas un PNVM accepté ({e:?})",
                path.display()
            ))
        })
}

/// Les fichiers Intel d'essai : un `.ucode` et un PNVM faits par le script
/// de Quartz (`scripts/ucode-essai.py` de sa copie épinglée), octets
/// reconnaissables au format d'iwlwifi, rien d'Intel. Écrits sous
/// `target/silex/iwl-essai/`.
///
/// # Errors
/// Le script absent ou en échec.
fn test_intel() -> io::Result<Vec<(&'static str, Vec<u8>)>> {
    let (ucode, pnvm) = test_intel_files()?;
    Ok(vec![
        (IWL_UCODE_ENTRY, fs::read(ucode)?),
        (IWL_PNVM_ENTRY, fs::read(pnvm)?),
    ])
}

/// Les chemins des fichiers Intel d'essai, fabriqués s'il le faut.
fn test_intel_files() -> io::Result<(PathBuf, PathBuf)> {
    let script = sibling("quartz")?.join("scripts/ucode-essai.py");
    let dir = work_dir().join("iwl-essai");
    fs::create_dir_all(&dir)?;
    let (ucode, pnvm) = (dir.join("essai.ucode"), dir.join("essai.pnvm"));
    // Écrits à part puis renommés : deux essais en parallèle ne se lisent
    // jamais un fichier à demi écrit.
    let part = dir.join(format!("{:?}.partiel", std::thread::current().id()));
    for (out, flag) in [(&ucode, false), (&pnvm, true)] {
        let mut command = Command::new("python3");
        command.arg("-I").arg(&script);
        if flag {
            command.arg("--pnvm");
        }
        let status = command.arg(&part).stdin(Stdio::null()).status()?;
        if !status.success() {
            return Err(io::Error::other(format!(
                "{} : échec ({status})",
                script.display()
            )));
        }
        fs::rename(&part, out)?;
    }
    Ok((ucode, pnvm))
}

/// Un fichier de micrologiciel désigné par `var`, décompressé par `zstd`
/// s'il finit en `.zst`, refusé au-delà de `limit` octets (lu ou
/// décompressé, sans en garder plus). L'erreur nomme la variable et le
/// fichier.
fn read_firmware(path: &Path, var: &str, limit: u64) -> io::Result<Vec<u8>> {
    use std::io::Read;
    let named = |what: String| io::Error::other(format!("{var} ({}) : {what}", path.display()));
    let mut bytes = Vec::new();
    if path.extension().is_some_and(|ext| ext == "zst") {
        let mut child = Command::new("zstd")
            .args(["-dc", "--"])
            .arg(path)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .spawn()
            .map_err(|e| named(format!("zstd : {e}")))?;
        let stdout = child
            .stdout
            .take()
            .ok_or_else(|| named("zstd sans sortie".to_string()))?;
        let read = stdout.take(limit.saturating_add(1)).read_to_end(&mut bytes);
        let over = bytes.len() as u64 > limit;
        // Récolté sur tous les chemins : lecture en échec ou au-delà de la
        // borne, zstd est arrêté puis attendu.
        if over || read.is_err() {
            let _ = child.kill();
        }
        let status = child.wait().map_err(|e| named(e.to_string()))?;
        read.map_err(|e| named(e.to_string()))?;
        if over {
            return Err(named(format!(
                "plus de {limit} octets une fois décompressé"
            )));
        }
        if !status.success() {
            return Err(named("zstd a échoué".to_string()));
        }
        return Ok(bytes);
    }
    let file = fs::File::open(path).map_err(|e| named(e.to_string()))?;
    file.take(limit.saturating_add(1))
        .read_to_end(&mut bytes)
        .map_err(|e| named(e.to_string()))?;
    if bytes.len() as u64 > limit {
        return Err(named(format!("plus de {limit} octets")));
    }
    Ok(bytes)
}

/// Les entrées de micrologiciel (Intel et Realtek) que porte une image de
/// démarrage : la clé publiée par la CI n'en a aucune (contrôlé par
/// `cargo xtask cle`).
///
/// # Errors
/// Image illisible.
pub fn firmware_entries(image: &[u8]) -> io::Result<Vec<&'static str>> {
    let parsed = basalte_bootimg::Image::parse(image)
        .map_err(|e| io::Error::other(format!("image de démarrage illisible : {e:?}")))?;
    Ok([IWL_UCODE_ENTRY, IWL_PNVM_ENTRY, FIRMWARE_ENTRY]
        .into_iter()
        .filter(|name| parsed.find(name).is_some())
        .collect())
}

/// Dossier de l'autorité de certification d'essai : sa clé et sa racine,
/// tirées à la première construction d'une image d'essai, gardées sous
/// `target/` (jamais commitées), relues ensuite par la construction et
/// par les serveurs HTTPS du scénario du réseau.
pub fn tls_dir() -> PathBuf {
    work_dir().join("tls")
}

/// L'autorité d'essai de `tls_dir()`, tirée et gardée si elle n'y est pas.
pub fn test_authority() -> io::Result<Authority> {
    authority_in(&tls_dir())
}

/// L'autorité d'essai de `dir`, créée la première fois : faite dans un
/// dossier à part, puis renommée d'un coup ; si une autre l'a posée
/// avant, c'est la sienne qui est rendue (essais lancés ensemble sur un
/// arbre neuf).
fn authority_in(dir: &Path) -> io::Result<Authority> {
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT: AtomicU64 = AtomicU64::new(0);
    if dir.join(ROOT_FILE).is_file() {
        return Authority::load(dir);
    }
    let name = dir.file_name().and_then(|n| n.to_str()).unwrap_or("tls");
    let staging = dir.with_file_name(format!(
        ".{name}-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = fs::remove_dir_all(&staging);
    Authority::new().save(&staging)?;
    let renamed = fs::rename(&staging, dir);
    let _ = fs::remove_dir_all(&staging);
    match renamed {
        Ok(()) => Authority::load(dir),
        Err(_) if dir.join(ROOT_FILE).is_file() => Authority::load(dir),
        Err(e) => Err(e),
    }
}

/// La liste de révocation de l'image d'essai, selon le scénario.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TestCrl {
    /// Celle de l'autorité d'essai, qui révoque [`REVOKED_SERIAL`].
    #[default]
    Revoking,
    /// La même, coupée en son milieu : refusée à l'entrée.
    Truncated,
    /// Aucune entrée : le manifeste d'essai la demande à `reseau`, et
    /// `init` ne le lance pas sans elle (une entrée vide est refusée de
    /// même) ; sans `reseau`, aucun HTTPS.
    Absent,
    /// La même révocation, avec assez d'autres numéros pour approcher ce
    /// que `reseau` prend ([`silex_reseau::MAX_LISTS_BYTES`]).
    Large,
    /// Un peu plus que ce que `reseau` prend : refusée avant d'être lue.
    TooLarge,
    /// Bien formée, mais d'une autre autorité d'essai : aucune liste ne
    /// couvre l'émetteur des serveurs d'essai, la politique stricte refuse
    /// leurs certificats.
    Stranger,
}

impl TestCrl {
    /// Ce que les serveurs HTTPS de l'hôte doivent avoir vu.
    #[must_use]
    pub const fn judge(self) -> crate::https::Judge {
        match self {
            Self::Revoking | Self::Large => crate::https::Judge::Served,
            Self::Stranger => crate::https::Judge::Unknown,
            Self::Truncated | Self::TooLarge | Self::Absent => crate::https::Judge::Untouched,
        }
    }

    /// La ligne d'échec de la sonde que le scénario attend, seule tolérée
    /// au journal ; son début seulement pour [`TestCrl::TooLarge`], dont la
    /// taille varie d'un tirage de clé à l'autre.
    #[must_use]
    pub const fn failure(self) -> Option<&'static str> {
        match self {
            Self::Truncated => {
                Some("reseau: https probe FAILED: revocation list 0 refused (Malformed)")
            }
            Self::TooLarge => Some("reseau: https probe FAILED: revocation lists of "),
            Self::Revoking | Self::Large | Self::Stranger | Self::Absent => None,
        }
    }

    /// Le suffixe du dossier de son ESP.
    #[must_use]
    pub const fn suffix(self) -> &'static str {
        match self {
            Self::Revoking => "",
            Self::Truncated => "-crl-tronquee",
            Self::Absent => "-crl-absente",
            Self::Large => "-crl-grande",
            Self::TooLarge => "-crl-trop-grande",
            Self::Stranger => "-crl-etrangere",
        }
    }
}

/// La liste de l'image d'essai pour `crl` ; `None` : aucune entrée.
///
/// # Errors
/// Celles de l'autorité d'essai.
fn test_crl(crl: TestCrl) -> io::Result<Option<Vec<u8>>> {
    let authority = test_authority()?;
    Ok(match crl {
        TestCrl::Revoking => Some(authority.revocation_list(&[&REVOKED_SERIAL])),
        TestCrl::Truncated => {
            let mut list = authority.revocation_list(&[&REVOKED_SERIAL]);
            list.truncate(list.len() / 2);
            Some(list)
        }
        TestCrl::Absent => None,
        TestCrl::Large => Some(
            authority.revocation_list_of(&REVOKED_SERIAL, silex_reseau::MAX_LISTS_BYTES - 1024),
        ),
        TestCrl::TooLarge => Some(
            authority.revocation_list_of(&REVOKED_SERIAL, silex_reseau::MAX_LISTS_BYTES + 1024),
        ),
        TestCrl::Stranger => Some(
            silex_pki_essai::Authority::named(crate::https::STRANGER)
                .revocation_list(&[&REVOKED_SERIAL]),
        ),
    })
}

/// Les données de l'image : la table des droits par puce du gestionnaire
/// de périphériques, le micrologiciel de la carte Wi-Fi s'il est là, le
/// réseau enregistré si on l'a désigné ([`NO_SAVED_NETWORK`] sinon :
/// l'entrée que `reseau` reçoit est toujours là) ; pour l'image d'essai
/// seulement (`death`), la racine de l'autorité d'essai, que la sonde
/// HTTPS de `reseau` croit seule, et sa liste de révocation, qui révoque
/// [`REVOKED_SERIAL`]. Les micrologiciels : pour l'image livrée, ceux que
/// `wanted` demande ([`firmwares`]) ; pour l'image d'essai, aucun, mais,
/// avec `intel`, les fichiers Intel d'essai que fabrique Quartz
/// ([`test_intel`]).
type ImageData = (Vec<(&'static str, Vec<u8>)>, Vec<(String, Vec<u8>)>);

fn image_data(death: bool, crl: TestCrl, intel: bool, wanted: Wanted) -> io::Result<ImageData> {
    let rights = if wanted.twist.intel() {
        image::TRIAL_CHIP_RIGHTS
    } else {
        image::CHIP_RIGHTS
    };
    let mut data = vec![(CHIP_RIGHTS_ENTRY, rights.as_bytes().to_vec())];
    if death {
        let authority = test_authority()?;
        data.push((TEST_ROOT_ENTRY, authority.root().as_ref().to_vec()));
        if let Some(list) = test_crl(crl)? {
            data.push((TEST_CRL_ENTRY, list));
        }
        if intel {
            data.extend(test_intel()?);
        }
    }
    let firmwares = shipped_firmwares(death, wanted)?;
    data.extend(firmwares.entries);
    let mut files = firmwares.files;
    // L'image d'essai n'a pas de shell : elle éprouve ce que Terminal
    // montre sans lui.
    if !death {
        let pin = pins::shell_sum(pins::PINS).map_err(io::Error::other)?;
        data.push((SHELL_ENTRY, shell_binary(&shell_file("nacre"), pin)?));
        files.push((SHELL_LICENCE_FILE.to_string(), SHELL_LICENCE.into()));
        let pin = pins::shell_licences_sum(pins::PINS).map_err(io::Error::other)?;
        let licences = pinned(
            &shell_file(SHELL_LICENCES_FILE),
            "licences du shell nacre (outils/freres.sh les pose)",
            SHELL_LICENCES_MAX,
            pin,
        )?;
        files.push((SHELL_LICENCES_FILE.to_string(), licences));
    }
    // Les images de l'essai Intel ne portent aucun secret : la variable y est
    // ignorée.
    let saved = match std::env::var_os(SAVED_VAR).filter(|_| !wanted.twist.intel()) {
        Some(path) => fs::read(path)?,
        None => NO_SAVED_NETWORK.to_vec(),
    };
    data.push((SAVED_ENTRY, saved));
    Ok((data, files))
}

/// Construit tout. Le noyau est le noyau livré, sauf pour l'essai de la carte
/// Intel ([`TRIAL_KERNEL`]), et toujours sans appel de développement : les lignes d'état du bureau passent par sa capacité
/// `log`. Avec `death`,
/// le pilote PS/2 est celui qui meurt sur commande : image d'essai, jamais
/// celle de la clé. Avec `cut`, le service de fichiers de la partition est
/// l'`ardoised` d'essai qui s'arrête après cette étape de l'activation.
pub fn build_all(
    death: bool,
    cut: Option<Cut>,
    crl: TestCrl,
    intel: bool,
    wanted: Wanted,
) -> io::Result<Parts> {
    let (basalte, galet) = (sibling("basalte")?, sibling("galet")?);
    let services = sibling("quartz")?.join("services");
    let root = root();
    let loader = build(&Job {
        workspace: &galet,
        package: "galet",
        artifact: "galet.efi",
        target: UEFI_TARGET,
        features: &[],
        flags: &[],
        target_name: "galet",
        env: &[],
    })?;
    let kernel = build(&Job {
        workspace: &basalte,
        package: "basalte-kernel",
        artifact: "basalte-kernel",
        target: TARGET,
        features: wanted.twist.kernel().0,
        flags: KERNEL_RUSTFLAGS,
        target_name: wanted.twist.kernel().1,
        env: &[],
    })?;
    let init = build(&Job {
        workspace: &basalte,
        package: "basalte-init",
        artifact: "init",
        target: TARGET,
        features: &[],
        flags: USER_RUSTFLAGS,
        target_name: "basalte-user",
        env: &[],
    })?;
    let ps2 = build(&Job {
        workspace: &services,
        package: "quartz-ps2d",
        artifact: "quartz-ps2d",
        target: TARGET,
        features: if death { &[DEATH_FEATURE] } else { &[] },
        flags: USER_RUSTFLAGS,
        target_name: if death { "quartz-mort" } else { "quartz" },
        env: &[],
    })?;
    let usb = build(&Job {
        workspace: &services,
        package: "quartz-xhcid",
        artifact: "quartz-xhcid",
        target: TARGET,
        features: &[],
        flags: USER_RUSTFLAGS,
        target_name: "quartz",
        env: &[],
    })?;
    let devmgr = build(&Job {
        workspace: &services,
        package: "quartz-devmgr",
        artifact: "quartz-devmgr",
        target: TARGET,
        features: wanted.twist.quartz().0,
        flags: USER_RUSTFLAGS,
        target_name: wanted.twist.quartz().1,
        env: &[],
    })?;
    let inventory = build(&Job {
        workspace: &services,
        package: "quartz-inventory",
        artifact: "quartz-inventory",
        target: TARGET,
        features: &[],
        flags: USER_RUSTFLAGS,
        target_name: "quartz",
        env: &[],
    })?;
    // Le disque : le pilote NVMe construit avec `ecriture` (sans elle, le
    // code qui écrit n'entre pas dans son binaire), le relais de lecture
    // seule, qui n'envoie aucune écriture, et le relais d'écriture, borné à
    // la partition d'essai ; `ext4d` d'Ardoise et `racine`.
    let nvme = build(&Job {
        workspace: &services,
        package: "quartz-nvmed",
        artifact: "quartz-nvmed",
        target: TARGET,
        features: &[WRITE_FEATURE],
        flags: USER_RUSTFLAGS,
        target_name: "quartz-ecriture",
        env: &[],
    })?;
    let disk = build(&Job {
        workspace: &services,
        package: "quartz-diskd",
        artifact: "quartz-diskd",
        target: TARGET,
        features: &[],
        flags: USER_RUSTFLAGS,
        target_name: "quartz",
        env: &[],
    })?;
    let partition = build(&Job {
        workspace: &services,
        package: "quartz-partd",
        artifact: "quartz-partd",
        target: TARGET,
        features: &[],
        flags: USER_RUSTFLAGS,
        target_name: "quartz",
        env: &[],
    })?;
    let ext4 = build(&Job {
        workspace: &sibling("ardoise")?.join("services"),
        package: "ext4d",
        artifact: "ext4d",
        target: TARGET,
        features: &[],
        flags: ARDOISE_RUSTFLAGS,
        target_name: "ardoise",
        env: &[],
    })?;
    let racine = build(&Job {
        workspace: &root,
        package: "silex-racine",
        artifact: "racine",
        target: TARGET,
        features: &[],
        flags: USER_RUSTFLAGS,
        target_name: "user",
        env: &[],
    })?;
    // L'arrêt : la carte Wi-Fi éteinte, puis la machine.
    let arret = build(&Job {
        workspace: &root,
        package: "silex-arret",
        artifact: "arret",
        target: TARGET,
        features: &[],
        flags: USER_RUSTFLAGS,
        target_name: "user",
        env: &[],
    })?;
    // La table des clients d'`ardoised` (Ardoise 0.17.0), tirée des rangs
    // du manifeste : les deux constructions la reçoivent.
    // Les images de l'essai Intel ont un client de plus, qui a son dossier.
    let trial = wanted.twist.intel();
    let table = if trial {
        image::ardoise_clients(&image::trial_manifest(image::BUREAU_MANIFEST, false))
    } else {
        image::ardoise_clients(image::BUREAU_MANIFEST)
    }
    .map_err(io::Error::other)?;
    let clients = [(ARDOISE_CLIENTS, table.as_str())];
    let cut_env = cut.map(|c| [(ARDOISE_CLIENTS, table.as_str()), c.step]);
    // Le service de fichiers sur la partition d'essai, et le même en
    // mémoire, que le bureau prend si le premier ne répond pas. Dans
    // l'image de relance, celui en mémoire meurt aussi sur commande : à la
    // première demande des métadonnées de `essai-mort` (les scénarios de
    // cette image tournent sans disque).
    let files = build(&Job {
        workspace: &sibling("ardoise")?.join("services"),
        package: "ardoised",
        artifact: "ardoised",
        target: TARGET,
        features: cut.map_or(&[PARTITION_FEATURE], |c| c.features),
        flags: ARDOISE_RUSTFLAGS,
        target_name: cut.map_or(if trial { "ardoise-intel" } else { "ardoise" }, |c| {
            c.target
        }),
        env: cut_env.as_ref().map_or(&clients[..], |e| &e[..]),
    })?;
    let memory = build(&Job {
        workspace: &sibling("ardoise")?.join("services"),
        package: "ardoised",
        artifact: "ardoised",
        target: TARGET,
        features: if death { &[DEATH_FEATURE] } else { &[] },
        flags: ARDOISE_RUSTFLAGS,
        target_name: if death {
            "ardoise-mort"
        } else if trial {
            "ardoise-memoire-intel"
        } else {
            "ardoise-memoire"
        },
        env: &clients,
    })?;
    let bureau = build(&Job {
        workspace: &root,
        package: "silex-bureau",
        artifact: "bureau",
        target: TARGET,
        // Image d'essai : un dossier « essai-plein » créé dans l'explorateur
        // remplit le volume du service de fichiers.
        features: match (death, wanted.twist) {
            (true, _) => &[FULL_FEATURE],
            (false, Twist::Counted) => &[COUNT_FEATURE],
            (false, Twist::SlowFill) => &[SLOW_FEATURE],
            (false, Twist::MemoryTaken) => &[TAKEN_FEATURE],
            (false, Twist::Timed) => &[TIMED_FEATURE],
            (false, _) => &[],
        },
        flags: USER_RUSTFLAGS,
        target_name: match (death, wanted.twist) {
            (true, _) => "user-plein",
            (false, Twist::Counted) => "user-compte",
            (false, Twist::SlowFill) => "user-lent",
            (false, Twist::MemoryTaken) => "user-repris",
            (false, Twist::Timed) => "user-fluidite",
            (false, _) => "user",
        },
        env: &[],
    })?;
    // Le réseau : le pilote virtio-net de Quartz et le gestionnaire de
    // réseau, fait de Tourmaline.
    let net = build(&Job {
        workspace: &services,
        package: "quartz-netd",
        artifact: "quartz-netd",
        target: TARGET,
        features: &[],
        flags: USER_RUSTFLAGS,
        target_name: "quartz",
        env: &[],
    })?;
    // La carte graphique : dans l'image d'essai, le pilote meurt à sa
    // deuxième présentation, puis `init` le relance (scénario carte-mort).
    let gpu = build(&Job {
        workspace: &services,
        package: "quartz-gpud",
        artifact: "quartz-gpud",
        target: TARGET,
        features: if death { &[DEATH_FEATURE] } else { &[] },
        flags: USER_RUSTFLAGS,
        target_name: if death { "quartz-mort" } else { "quartz" },
        env: &[],
    })?;
    let wifi = build(&Job {
        workspace: &services,
        package: "quartz-wifid",
        artifact: "quartz-wifid",
        target: TARGET,
        features: if death { &[WIFI_TRIAL_FEATURE] } else { &[] },
        flags: USER_RUSTFLAGS,
        target_name: if death { "quartz-essai" } else { "quartz" },
        env: &[],
    })?;
    // Le pilote de la carte Intel AX211 : le même dans toutes les images.
    let iwl = build(&Job {
        workspace: &services,
        package: "quartz-iwld",
        artifact: "quartz-iwld",
        target: TARGET,
        features: &[],
        flags: USER_RUSTFLAGS,
        target_name: "quartz",
        env: &[],
    })?;
    let network = build(&Job {
        workspace: &root,
        package: "silex-reseau",
        artifact: "reseau",
        target: TARGET,
        features: if death {
            &[SERVICE_FEATURE, PROBE_FEATURE]
        } else {
            &[SERVICE_FEATURE]
        },
        flags: RESEAU_RUSTFLAGS,
        target_name: if death { "user-sonde" } else { "user-reseau" },
        env: &[],
    })?;
    // Les réglages : leur magasin, sur la partition d'essai, que le bureau
    // appelle directement.
    let reglages = build(&Job {
        workspace: &root,
        package: "silex-reglages",
        artifact: "reglagesd",
        target: TARGET,
        features: &[],
        flags: USER_RUSTFLAGS,
        target_name: "user",
        env: &[],
    })?;
    // Les disques et le micrologiciel décrits au bureau.
    let hardware = build(&Job {
        workspace: &root,
        package: "silex-materiel",
        artifact: "materiel",
        target: TARGET,
        features: &[],
        flags: USER_RUSTFLAGS,
        target_name: "user",
        env: &[],
    })?;
    // Le shell de chaque fenêtre de « Terminal » et son pseudo-terminal.
    let terminal = build(&Job {
        workspace: &root,
        package: "silex-terminal",
        artifact: "terminald",
        target: TARGET,
        features: &["service"],
        flags: USER_RUSTFLAGS,
        target_name: "user",
        env: &[],
    })?;
    // Le moteur de rendu d'Opale, construit contre le Quartz et le Basalte
    // qu'il épingle, et son gardien ; deux images d'essai les remplacent
    // ([`Twist`], scénarios opale-mort, opale-menteur et opale-muet).
    let mute = wanted.twist == Twist::EngineMute;
    let engine = if mute || wanted.twist == Twist::EngineLies {
        build(&Job {
            workspace: &root,
            package: "silex-rendu",
            artifact: "menteur",
            target: TARGET,
            features: if mute {
                &[SERVICE_FEATURE, LIAR_FEATURE, MUTE_FEATURE]
            } else {
                &[SERVICE_FEATURE, LIAR_FEATURE]
            },
            flags: USER_RUSTFLAGS,
            target_name: if mute { "user-muet" } else { "user-menteur" },
            env: &[],
        })?
    } else {
        build(&Job {
            workspace: &sibling("opale")?.join("silex"),
            package: "opaled",
            artifact: "opaled",
            target: TARGET,
            features: &[],
            flags: USER_RUSTFLAGS,
            target_name: "opale",
            env: &[],
        })?
    };
    let dies = wanted.twist == Twist::EngineDies;
    let keeper = build(&Job {
        workspace: &root,
        package: "silex-rendu",
        artifact: "rendud",
        target: TARGET,
        features: if dies {
            &[SERVICE_FEATURE, DEATH_FEATURE]
        } else {
            &[SERVICE_FEATURE]
        },
        flags: USER_RUSTFLAGS,
        target_name: if dies { "user-moteur-mort" } else { "user" },
        env: &[],
    })?;
    let mut programs = vec![
        ("init", init),
        ("quartz-ps2d", ps2),
        ("quartz-devmgr", devmgr),
        ("quartz-xhcid", usb),
        ("quartz-inventory", inventory),
        ("quartz-nvmed", nvme),
        ("quartz-diskd", disk),
        ("quartz-partd", partition),
        ("ardoised", files),
        ("ardoised-memoire", memory),
        ("bureau", bureau),
        ("ext4d", ext4),
        ("racine", racine),
        ("arret", arret),
        ("quartz-netd", net),
        ("quartz-wifid", wifi),
        ("quartz-iwld", iwl),
        ("quartz-gpud", gpu),
        ("reseau", network),
        ("reglagesd", reglages),
        ("materiel", hardware),
        ("terminald", terminal),
        ("rendud", keeper),
        (ENGINE_ENTRY, engine),
    ];
    if trial {
        let back = build(&Job {
            workspace: &root,
            package: "silex-retour",
            artifact: "retourd",
            target: TARGET,
            features: &[],
            flags: USER_RUSTFLAGS,
            target_name: "user",
            env: &[],
        })?;
        programs.push(("retourd", back));
    }
    if wanted.twist == Twist::IntelReading {
        let card = build(&Job {
            workspace: &services,
            package: "quartz-igdd",
            artifact: "quartz-igdd",
            target: TARGET,
            features: wanted.twist.quartz().0,
            flags: USER_RUSTFLAGS,
            target_name: wanted.twist.quartz().1,
            env: &[],
        })?;
        programs.push(("quartz-igdd", card));
    }
    let (data, files) = image_data(death, crl, intel, wanted)?;
    let carries = |entry: &str| data.iter().any(|(name, _)| *name == entry);
    let firmware = image::Firmware {
        wifi: carries(FIRMWARE_ENTRY),
        iwl_ucode: carries(IWL_UCODE_ENTRY),
        iwl_pnvm: carries(IWL_PNVM_ENTRY),
        shell: carries(SHELL_ENTRY),
    };
    let mut manifest = image::manifest(death, firmware);
    if trial {
        manifest = image::trial_manifest(&manifest, wanted.twist == Twist::IntelReading);
    }
    let boot_image =
        image::boot_image_with_data(&programs, &data, &manifest).map_err(io::Error::other)?;
    if !trial {
        image::trial_traces(&boot_image).map_err(io::Error::other)?;
    }
    let parts = Parts {
        loader,
        kernel,
        boot_image,
        files,
    };
    if !death && cut.is_none() && wanted.twist == Twist::None {
        refuse_test_builds(&esp_files(&parts))?;
    }
    Ok(parts)
}

/// Marque que porte dans son binaire tout programme construit pour un essai
/// (`BASALTE-TEST-BUILD: …` dans le noyau, `GALET-`, `ARDOISE-`, `SILEX-`,
/// `QUARTZ-`, `OPALE-TEST-BUILD: …`).
const TEST_MARK: &[u8] = b"-TEST-BUILD: ";

/// Refuse un lot dont un fichier, quel qu'il soit (chargeur, noyau, image de
/// démarrage, texte joint), porte un programme construit pour un essai. Jugés
/// ainsi : l'image ordinaire à sa construction, la clé avant toute écriture et
/// à la reprise.
///
/// # Errors
/// Le premier fichier qui porte la marque.
pub fn refuse_test_builds<B: AsRef<[u8]>>(files: &[(String, B)]) -> io::Result<()> {
    let marked = |bytes: &[u8]| bytes.windows(TEST_MARK.len()).any(|w| w == TEST_MARK);
    match files.iter().find(|(_, bytes)| marked(bytes.as_ref())) {
        None => Ok(()),
        Some((path, _)) => Err(io::Error::other(format!(
            "{path} porte un programme d'essai (marque TEST-BUILD) : refusé"
        ))),
    }
}

/// Les fichiers de l'ESP : (chemin relatif, contenu) du chargeur, du noyau
/// et de l'image de démarrage, puis ceux joints à la racine
/// ([`Parts::files`] : licence d'un micrologiciel porté).
pub fn esp_files(parts: &Parts) -> Vec<(String, &[u8])> {
    let mut files =
        basalte_image::esp_files(&parts.loader, &parts.kernel, &parts.boot_image).to_vec();
    files.extend(
        parts
            .files
            .iter()
            .map(|(name, content)| (name.clone(), content.as_slice())),
    );
    files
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

    /// Chaque marque d'essai connue, dans chacun des fichiers de l'image
    /// ordinaire, la fait refuser ; sans marque, elle passe. Les marques sont
    /// écrites ici : l'essai prouve le filtre et l'endroit où il regarde, pas
    /// que les programmes construits les portent (la porte de Quartz en juge).
    #[test]
    fn a_test_build_anywhere_makes_no_ordinary_image() {
        let device = |mark: &str| {
            let program = [b"\x7fELF..", mark.as_bytes(), b"\0.."].concat();
            basalte_image::pack(&[("init", b"i"), ("quartz-devmgr", &program)]).unwrap()
        };
        let clean = || Parts {
            loader: b"chargeur".to_vec(),
            kernel: b"noyau".to_vec(),
            boot_image: device("rien"),
            files: Vec::new(),
        };
        assert!(refuse_test_builds(&esp_files(&clean())).is_ok());
        let named = [("texte".to_string(), b"un essai sans la marque TEST-BUILD")];
        assert!(refuse_test_builds(&named).is_ok());
        let mut accepted = Vec::new();
        for mark in [
            "BASALTE-TEST-BUILD: test build",
            "BASALTE-TEST-BUILD: debug syscalls",
            "GALET-TEST-BUILD: test loader",
            "QUARTZ-TEST-BUILD: devmgr essai-reprise",
            "QUARTZ-TEST-BUILD: quartz-igd simulation",
            "QUARTZ-TEST-BUILD: inventory essai-revocation",
            "QUARTZ-TEST-BUILD: quartz-pci essai-leurre",
            "QUARTZ-TEST-BUILD: devmgr essai-relance",
            "QUARTZ-TEST-BUILD: devmgr essai-engagement",
            "QUARTZ-TEST-BUILD: igd essai-relance",
            "QUARTZ-TEST-BUILD: igd essai-reclamation",
            "QUARTZ-TEST-BUILD: igd essai-emprunt",
            "QUARTZ-TEST-BUILD: igd essai-insistance",
            "QUARTZ-TEST-BUILD: igd essai-projections",
            "QUARTZ-TEST-BUILD: igd essai-refus",
            "QUARTZ-TEST-BUILD: igd essai-tache",
            "QUARTZ-TEST-BUILD: devmgr essai-enlisement",
            "QUARTZ-TEST-BUILD: devmgr essai-tache",
            "QUARTZ-TEST-BUILD: devmgr essai-refus",
            "QUARTZ-TEST-BUILD: igd essai-enlisement",
            "QUARTZ-TEST-BUILD: inventory essai-demandes",
            "QUARTZ-TEST-BUILD: devmgr essai-repetition",
            "QUARTZ-TEST-BUILD: devmgr essai-carte-feinte",
            "QUARTZ-TEST-BUILD: igd essai-repetition",
            "QUARTZ-TEST-BUILD: igd essai-carte-feinte",
            "QUARTZ-TEST-BUILD: quartz-igd essai-repetition",
            "QUARTZ-TEST-BUILD: quartz-igd essai-carte-feinte",
            "SILEX-TEST-BUILD: bureau essai-repris",
            "OPALE-TEST-BUILD: opaled essai-mesure",
        ] {
            let marked = [
                Parts {
                    kernel: mark.into(),
                    ..clean()
                },
                Parts {
                    loader: mark.into(),
                    ..clean()
                },
                Parts {
                    boot_image: device(mark),
                    ..clean()
                },
            ];
            for (at, parts) in marked.iter().enumerate() {
                if refuse_test_builds(&esp_files(parts)).is_ok() {
                    accepted.push((mark, at));
                }
            }
        }
        assert!(accepted.is_empty(), "acceptées, et où : {accepted:?}");
    }

    /// Un artefact comme cargo le dit : son paquet, ses fonctionnalités.
    fn artifact(id: &str, features: &[&str]) -> String {
        format!(
            "{{\"reason\":\"compiler-artifact\",\"package_id\":\"{id}\",\
             \"target\":{{\"name\":\"x\",\"required-features\":[\"essai-x\"]}},\
             \"features\":{features:?},\"fresh\":true}}\n"
        )
    }

    /// Chaque fonctionnalité d'essai de l'écran Intel, seule : l'image la refuse
    /// par sa marque, la garde de cargo par le nom de son paquet.
    #[test]
    fn each_screen_trial_of_quartz_is_refused_alone_and_named() {
        for (dir, package, trial) in [
            ("devmgr", "quartz-devmgr", "essai-revocation"),
            ("devmgr", "quartz-devmgr", "essai-enlisement"),
            ("igd", "quartz-igdd", "essai-revocation"),
            ("igd", "quartz-igdd", "essai-enlisement"),
            ("inventory", "quartz-inventory", "essai-revocation"),
            ("inventory", "quartz-inventory", "essai-demandes"),
            ("devmgr", "quartz-devmgr", "essai-repetition"),
            ("devmgr", "quartz-devmgr", "essai-carte-feinte"),
            ("igd", "quartz-igdd", "essai-repetition"),
            ("igd", "quartz-igdd", "essai-carte-feinte"),
            ("quartz-igd", "quartz-igd", "essai-repetition"),
            ("quartz-igd", "quartz-igd", "essai-carte-feinte"),
        ] {
            let mark = format!("QUARTZ-TEST-BUILD: {dir} {trial}\n");
            let files = [("silex/boot.img".to_string(), mark.as_bytes())];
            let said = refuse_test_builds(&files).map_err(|e| e.to_string());
            let said = said.expect_err(&mark);
            assert!(
                said.contains("silex/boot.img") && said.contains("TEST-BUILD"),
                "{said}"
            );
            let id = format!("path+file:///x/services/{dir}#{package}@0.50.0");
            assert_eq!(
                refuse_trial_features(&artifact(&id, &[trial]), package, &[]),
                Err(format!(
                    "{package} construit avec {package}/{trial}, ni livrable ni demandé"
                ))
            );
        }
    }

    /// L'image `lecture` demande la répétition à blanc et ce qu'elle entraîne,
    /// jusque dans la bibliothèque, chacun par son nom : la carte feinte, ou la
    /// même fonctionnalité pour un programme livré, reste refusée.
    #[test]
    fn the_reading_image_asks_for_the_rehearsal_alone() {
        for twist in [
            Twist::None,
            Twist::Counted,
            Twist::EngineMute,
            Twist::IntelWithout,
        ] {
            assert_eq!(twist.quartz(), (&[][..], "quartz"), "{twist:?}");
        }
        let (asked, folder) = Twist::IntelReading.quartz();
        assert_ne!(folder, "quartz");
        let lib = |f: &[&str]| artifact("path+file:///x/crates/quartz-igd#0.51.1", f);
        for package in ["quartz-devmgr", "quartz-igdd"] {
            let own = |f: &[&str]| artifact(&format!("path+file:///x/d#{package}@0.51.1"), f);
            let good = own(&["essai-repetition", "essai-reprise"]) + &lib(&["essai-repetition"]);
            assert_eq!(refuse_trial_features(&good, package, asked), Ok(()));
            assert!(refuse_trial_features(&good, package, &[]).is_err());
            for (said, named) in [
                (
                    own(&["essai-carte-feinte"]),
                    format!("{package}/essai-carte-feinte"),
                ),
                (
                    own(&["essai-adoption"]),
                    format!("{package}/essai-adoption"),
                ),
                (
                    lib(&["essai-carte-feinte"]),
                    "quartz-igd/essai-carte-feinte".to_string(),
                ),
                (lib(&["simulation"]), "quartz-igd/simulation".to_string()),
            ] {
                let error = refuse_trial_features(&(good.clone() + &said), package, asked);
                assert!(error.unwrap_err().contains(&named), "{named}");
            }
        }
    }

    /// Ce que cargo a activé, et non ce qui est demandé : dans une brique, une
    /// fonctionnalité ni livrable ni demandée pour le programme construit
    /// arrête la construction, même inconnue ; une fonctionnalité d'essai
    /// demandée n'en autorise aucune autre.
    #[test]
    fn only_deliverable_or_requested_features_pass() {
        const SYS: &str = "path+file:///x/user/sys#basalte-sys@0.44.1";
        const PS2: &str = "path+file:///x/services/quartz-ps2d#0.48.0";
        const DEP: &str = "registry+https://github.com/rust-lang/crates.io-index#dep@1.0.0";
        const GRES: &str = "git+https://github.com/silex-forge/gres?rev=bd#gres-gpt@0.7.0";
        let judge = |said: String, requested: &[&str]| {
            refuse_trial_features(&said, "quartz-ps2d", requested)
        };
        let clean = artifact(DEP, &["simulation", "std"]) + &artifact(SYS, &["alloc", "start"]);
        assert_eq!(judge(clean.clone(), &[]), Ok(()));
        let asked = clean.clone() + &artifact(PS2, &["essai-mort"]);
        assert_eq!(judge(asked, &["essai-mort"]), Ok(()));
        let mut accepted = Vec::new();
        for (id, name, trial) in [
            (SYS, "basalte-sys", "test-hooks"),
            (
                "path+file:///x/lib/slab#basalte-slab@0.44.1",
                "basalte-slab",
                "sim",
            ),
            (
                "path+file:///x/lib/bootmenu#galet-bootmenu@0.11.2",
                "galet-bootmenu",
                "testos",
            ),
            (
                "path+file:///x/quartz-igd#0.48.0",
                "quartz-igd",
                "simulation",
            ),
            (
                "path+file:///x/quartz-pci#0.48.0",
                "quartz-pci",
                "essai-leurre",
            ),
            ("path+file:///x/jaspe-wipe#0.87.0", "jaspe-wipe", "witness"),
            (GRES, "gres-gpt", "jamais-vue"),
            // `default` est jugée comme les autres : du code peut en dépendre.
            (SYS, "basalte-sys", "default"),
            // Demandée pour le programme, pas pour une dépendance.
            (SYS, "basalte-sys", "essai-mort"),
            (PS2, "quartz-ps2d", "essai-autre"),
        ] {
            // Une dépendance indirecte, entre deux artefacts sans reproche.
            let said = clean.clone()
                + &artifact(id, &[trial])
                + &artifact(PS2, &["essai-mort"])
                + "{\"reason\":\"build-finished\",\"success\":true}\n";
            match judge(said, &["essai-mort"]) {
                Ok(()) => accepted.push((name, trial)),
                Err(why) => assert!(why.contains(name) && why.contains(trial), "{why}"),
            }
        }
        assert!(accepted.is_empty(), "acceptées : {accepted:?}");
        // Rien dit par cargo n'est pas « rien d'activé ».
        assert!(judge(String::new(), &[]).is_err());
    }

    /// La garde tient dans [`build`] même : un vrai programme, construit par
    /// cargo, dont une dépendance indirecte reçoit une fonctionnalité d'essai
    /// sans marque, n'est pas rendu ; sans elle, il l'est.
    #[test]
    fn a_real_build_stops_on_an_indirect_trial_feature() {
        let dir = work_dir().join("test-garde-cargo");
        let _ = fs::remove_dir_all(&dir);
        let put = |path: &str, text: &str| {
            let to = dir.join(path);
            fs::create_dir_all(to.parent().unwrap()).unwrap();
            fs::write(to, text).unwrap();
        };
        let package = |name: &str| {
            format!("[package]\nname = \"{name}\"\nversion = \"0.0.0\"\nedition = \"2024\"\n")
        };
        put(
            "Cargo.toml",
            "[workspace]\nresolver = \"3\"\nmembers = [\"haut\", \"milieu\", \"bas\"]\n",
        );
        put(
            "Cargo.lock",
            "version = 4\n\n[[package]]\nname = \"bas\"\nversion = \"0.0.0\"\n\n\
             [[package]]\nname = \"haut\"\nversion = \"0.0.0\"\ndependencies = [\n \"milieu\",\n]\n\n\
             [[package]]\nname = \"milieu\"\nversion = \"0.0.0\"\ndependencies = [\n \"bas\",\n]\n",
        );
        put(
            "haut/Cargo.toml",
            &(package("haut") + "[dependencies]\nmilieu = { path = \"../milieu\" }\n"),
        );
        put(
            "haut/src/main.rs",
            "#![no_std]\n#![no_main]\n#[panic_handler]\nfn stop(_: &core::panic::PanicInfo) -> ! {\n    loop {}\n}\n",
        );
        put("milieu/src/lib.rs", "#![no_std]\n");
        put("bas/src/lib.rs", "#![no_std]\n");
        put(
            "bas/Cargo.toml",
            &(package("bas") + "[features]\ntest-hooks = []\n"),
        );
        let built = |features: &str| {
            let bas = format!("bas = {{ path = \"../bas\", features = [{features}] }}\n");
            put(
                "milieu/Cargo.toml",
                &(package("milieu") + "[dependencies]\n" + &bas),
            );
            build(&Job {
                workspace: &dir,
                package: "haut",
                artifact: "haut",
                target: TARGET,
                features: &[],
                flags: USER_RUSTFLAGS,
                target_name: "test-garde",
                env: &[],
            })
        };
        assert!(built("").unwrap().starts_with(b"\x7fELF"));
        // Deux fois : la seconde, cargo n'a plus rien à compiler.
        for _ in 0..2 {
            let why = built("\"test-hooks\"").unwrap_err().to_string();
            assert!(why.contains("test-hooks") && why.contains("bas"), "{why}");
        }
        fs::remove_dir_all(&dir).unwrap();
    }

    /// Des essais lancés ensemble sur un arbre neuf (la CI) voient tous la
    /// même autorité d'essai : la première créée, posée d'un coup.
    #[test]
    fn concurrent_first_uses_share_one_test_authority() {
        let dir = work_dir().join("test-autorite");
        let _ = fs::remove_dir_all(&dir);
        let roots: Vec<Vec<u8>> = std::thread::scope(|s| {
            let handles: Vec<_> = (0..8)
                .map(|_| s.spawn(|| authority_in(&dir).unwrap().root().as_ref().to_vec()))
                .collect();
            handles.into_iter().map(|h| h.join().unwrap()).collect()
        });
        assert!(roots.windows(2).all(|w| w[0] == w[1]));
        assert_eq!(fs::read(dir.join(ROOT_FILE)).unwrap(), roots[0]);
        fs::remove_dir_all(&dir).unwrap();
    }

    /// La racine de l'autorité d'essai n'entre que dans l'image d'essai,
    /// et c'est celle que gardent les serveurs du scénario.
    #[test]
    fn only_the_test_image_carries_the_test_root() {
        let shipped = image_data(false, TestCrl::Revoking, false, Wanted::default())
            .unwrap()
            .0;
        assert!(shipped.iter().all(|(name, _)| *name != TEST_ROOT_ENTRY));
        let test = image_data(true, TestCrl::Revoking, false, Wanted::default())
            .unwrap()
            .0;
        let root = test
            .iter()
            .find(|(name, _)| *name == TEST_ROOT_ENTRY)
            .map(|(_, bytes)| bytes.clone())
            .unwrap();
        assert_eq!(root, test_authority().unwrap().root().as_ref());
        assert_eq!(fs::read(tls_dir().join(ROOT_FILE)).unwrap(), root);
    }

    /// La liste de révocation de l'autorité d'essai n'entre que dans
    /// l'image d'essai ; Tourmaline la prend sous la politique stricte, et
    /// elle nomme le certificat que sert le quatrième serveur du scénario.
    #[test]
    fn only_the_test_image_carries_the_test_revocation_list() {
        let shipped = image_data(false, TestCrl::Revoking, false, Wanted::default())
            .unwrap()
            .0;
        assert!(shipped.iter().all(|(name, _)| *name != TEST_CRL_ENTRY));
        let crl = test_crl(TestCrl::Revoking).unwrap().unwrap();
        let mut lists =
            tourmaline_tls::RevocationLists::new(tourmaline_tls::RevocationPolicy::Strict);
        lists.add(&crl).unwrap();
        assert!(
            crl.windows(REVOKED_SERIAL.len())
                .any(|w| w == REVOKED_SERIAL)
        );
    }

    /// Les listes des scénarios de révocation : tronquée (refusée à
    /// l'entrée), absente, ou presque aussi grosse que ce que `reseau`
    /// prend (et révoquant toujours le même numéro).
    #[test]
    fn each_test_list_is_what_its_scenario_needs() {
        let mut lists =
            tourmaline_tls::RevocationLists::new(tourmaline_tls::RevocationPolicy::Strict);
        let cut = test_crl(TestCrl::Truncated).unwrap().unwrap();
        assert!(lists.add(&cut).is_err());
        assert!(test_crl(TestCrl::Absent).unwrap().is_none());
        let data = image_data(true, TestCrl::Absent, false, Wanted::default())
            .unwrap()
            .0;
        assert!(data.iter().all(|(name, _)| *name != TEST_CRL_ENTRY));
        let large = test_crl(TestCrl::Large).unwrap().unwrap();
        assert!(large.len() <= silex_reseau::MAX_LISTS_BYTES);
        assert!(large.len() > silex_reseau::MAX_LISTS_BYTES - 4096);
        let mut lists =
            tourmaline_tls::RevocationLists::new(tourmaline_tls::RevocationPolicy::Strict);
        lists.add(&large).unwrap();
        assert!(
            large
                .windows(REVOKED_SERIAL.len())
                .any(|w| w == REVOKED_SERIAL)
        );
        let too_large = test_crl(TestCrl::TooLarge).unwrap().unwrap();
        assert!(too_large.len() > silex_reseau::MAX_LISTS_BYTES);
        assert!(too_large.len() < silex_reseau::MAX_LISTS_BYTES + 4096);
        // Bien formée, d'une autre autorité : prise, mais elle ne couvre pas
        // l'émetteur des serveurs d'essai.
        let stranger = test_crl(TestCrl::Stranger).unwrap().unwrap();
        let mut lists =
            tourmaline_tls::RevocationLists::new(tourmaline_tls::RevocationPolicy::Strict);
        lists.add(&stranger).unwrap();
        assert_ne!(stranger, test_crl(TestCrl::Revoking).unwrap().unwrap());
    }

    /// Ce que chaque sorte de liste fait attendre de la sonde : la ligne
    /// d'échec exacte (ou son début, la taille variant), et ce que les
    /// serveurs de l'hôte doivent voir.
    #[test]
    fn each_test_list_says_what_the_probe_does() {
        use crate::https::Judge;
        assert_eq!(TestCrl::Revoking.failure(), None);
        assert_eq!(TestCrl::Large.failure(), None);
        assert_eq!(TestCrl::Stranger.failure(), None);
        assert_eq!(TestCrl::Absent.failure(), None);
        assert_eq!(
            TestCrl::Truncated.failure(),
            Some("reseau: https probe FAILED: revocation list 0 refused (Malformed)")
        );
        assert_eq!(
            TestCrl::TooLarge.failure(),
            Some("reseau: https probe FAILED: revocation lists of ")
        );
        assert_eq!(TestCrl::Revoking.judge(), Judge::Served);
        assert_eq!(TestCrl::Large.judge(), Judge::Served);
        assert_eq!(TestCrl::Stranger.judge(), Judge::Unknown);
        for crl in [TestCrl::Truncated, TestCrl::TooLarge, TestCrl::Absent] {
            assert_eq!(crl.judge(), Judge::Untouched);
        }
    }

    /// Les services d'Ardoise gardent les drapeaux de tout programme et
    /// reçoivent chaque moteur logiciel que la configuration d'Ardoise pose
    /// pour la cible nue : `RUSTFLAGS` la remplace.
    #[test]
    fn ardoise_keeps_the_bare_target_flags_of_its_own_configuration() {
        assert!(ARDOISE_RUSTFLAGS.starts_with(USER_RUSTFLAGS));
        let config =
            fs::read_to_string(sibling("ardoise").unwrap().join(".cargo/config.toml")).unwrap();
        let bare = config.split("[target.x86_64-unknown-none]").nth(1).unwrap();
        let wanted: Vec<&str> = bare
            .lines()
            .filter_map(|l| l.trim().strip_prefix("\"--cfg\", '"))
            .filter_map(|l| l.split('\'').next())
            .collect();
        assert!(!wanted.is_empty(), "{bare}");
        for cfg in wanted {
            assert!(ARDOISE_RUSTFLAGS.contains(&cfg), "{cfg} manque");
        }
    }

    /// La table des droits par puce est dans chaque image, telle que Quartz
    /// 0.35.0 la lit : ASCII seul, deux droits, celui du pilote Wi-Fi
    /// Realtek (n° 1 de la classe 0x028000) pour la seule RTL8851B et
    /// celui de `quartz-iwld` (n° 3) pour la seule AX211 (0.46.0).
    #[test]
    fn every_image_carries_the_chip_table_of_both_wifi_chips() {
        for death in [false, true] {
            let data = image_data(death, TestCrl::Revoking, false, Wanted::default())
                .unwrap()
                .0;
            let tables: Vec<_> = data
                .iter()
                .filter(|(n, _)| *n == CHIP_RIGHTS_ENTRY)
                .collect();
            assert_eq!(tables.len(), 1);
            let table = &tables[0].1;
            assert!(table.is_ascii());
            let rights: Vec<&str> = std::str::from_utf8(table)
                .unwrap()
                .lines()
                .map(str::trim)
                .filter(|l| !l.is_empty() && !l.starts_with('#'))
                .collect();
            assert_eq!(rights, ["0x01028000 = 10ec:b851", "0x03028000 = 8086:7e40"]);
        }
    }

    /// L'entrée du réseau enregistré est toujours là, pour la clé comme
    /// pour l'essai : sans réseau désigné, une ligne vide, qui n'en dit
    /// aucun (Basalte refuserait de lancer `reseau` sans elle).
    #[test]
    fn the_saved_network_entry_is_always_there() {
        if std::env::var_os(SAVED_VAR).is_some() {
            return;
        }
        for death in [false, true] {
            let data = image_data(death, TestCrl::Revoking, false, Wanted::default())
                .unwrap()
                .0;
            let saved: Vec<_> = data.iter().filter(|(n, _)| *n == SAVED_ENTRY).collect();
            assert_eq!(saved.len(), 1);
            assert_eq!(saved[0].1, NO_SAVED_NETWORK);
        }
    }

    /// Une image qui porte la marque ou le message de l'`ardoised` coupé
    /// est reconnue ; les autres marques d'essai ne sont pas celle-là.
    #[test]
    fn the_cut_build_is_recognized_in_an_image() {
        let mut image = vec![0u8; 64];
        assert!(!carries_cut(&image));
        image.extend_from_slice(b"ARDOISE-TEST-BUILD: ext4d essai-mort");
        assert!(!carries_cut(&image));
        for mark in [
            b"ARDOISE-TEST-BUILD: ardoised essai-coupure".as_slice(),
            b"ardoised: stopped after this activation step (test build), cut now",
        ] {
            let mut marked = image.clone();
            marked.extend_from_slice(mark);
            marked.push(0);
            assert!(carries_cut(&marked));
        }
    }

    /// Chaque étape de l'activation a son `ardoised` d'essai, construit à
    /// part, avec `essai-coupure` et le nom de l'étape ; une étape inconnue
    /// est refusée ; l'`ardoised` de version n'a ni l'une ni l'autre.
    #[test]
    fn each_activation_step_has_its_own_cut_build() {
        let mut dirs = Vec::new();
        for step in CUT_STEPS {
            let cut = cut_of(step).unwrap();
            assert_eq!(cut.features, [CUT_FEATURE, PARTITION_FEATURE]);
            assert_eq!(cut.step, (CUT_STEP, step));
            assert!(cut.target.ends_with(step), "{}", cut.target);
            assert!(cut.esp.ends_with(step), "{}", cut.esp);
            dirs.push(cut.target);
        }
        dirs.sort_unstable();
        dirs.dedup();
        assert_eq!(dirs.len(), CUT_STEPS.len());
        assert!(cut_of("autre").is_none());
        assert_eq!(
            CUT_STEPS,
            ["alea", "superblocs", "blocs", "construit", "active"]
        );
        assert_ne!(PARTITION_FEATURE, CUT_FEATURE);
    }

    #[test]
    fn cargo_never_rewrites_a_lock_file_nor_reaches_the_network() {
        let args = cargo_args("p", "t", &[], Path::new("/x")).join(" ");
        assert_eq!(
            args,
            "build --release --locked --offline --message-format=json-render-diagnostics \
             --target-dir /x -p p --target t"
        );
        let args = cargo_args("p", "t", &["a", "b"], Path::new("/x")).join(" ");
        assert!(args.ends_with("--features a,b"), "{args}");
    }

    /// Un environnement d'essai : les variables données, rien d'autre.
    fn env_of<'a>(
        vars: &'a [(&'a str, PathBuf)],
    ) -> impl Fn(&str) -> Option<std::ffi::OsString> + 'a {
        move |name| {
            vars.iter()
                .find(|(n, _)| *n == name)
                .map(|(_, p)| p.clone().into_os_string())
        }
    }

    const INTEL: Wanted = Wanted {
        realtek: false,
        intel: true,
        twist: Twist::None,
    };

    /// Les variables Intel posées sans l'option : ignorées, et c'est dit ;
    /// l'image n'a aucune entrée `iwl_*`, et son manifeste aucun droit
    /// `boot-entry:iwl_*`. De même pour Realtek.
    #[test]
    fn variables_without_their_option_are_ignored_and_told() {
        let (ucode, pnvm) = test_intel_files().unwrap();
        let here = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml");
        let vars = [
            (IWL_UCODE_VAR, ucode),
            (IWL_PNVM_VAR, pnvm),
            (FIRMWARE_VAR, here.clone()),
        ];
        let found = firmwares(
            false,
            Wanted::default(),
            &env_of(&vars),
            &Installed {
                firmware: std::slice::from_ref(&here),
                licence: &[],
            },
        )
        .unwrap();
        assert!(found.entries.is_empty());
        assert!(found.notices.iter().any(|n| n.contains(
            "SILEX_IWL_UCODE, SILEX_IWL_PNVM posée(s) mais ignorée(s) sans --micrologiciel-intel"
        )));
        assert!(found.notices.iter().any(|n| {
            n.contains("SILEX_WIFI_FW posée(s) mais ignorée(s) sans --micrologiciel-realtek")
        }));
        let text = image::manifest(
            false,
            image::Firmware {
                wifi: false,
                iwl_ucode: false,
                iwl_pnvm: false,
                shell: false,
            },
        );
        assert!(!text.contains("boot-entry:iwl_"));
    }

    /// L'image d'essai (les scénarios) n'hérite jamais des variables, même
    /// avec les options.
    #[test]
    fn the_test_image_never_takes_the_environment() {
        let (ucode, pnvm) = test_intel_files().unwrap();
        let vars = [(IWL_UCODE_VAR, ucode), (IWL_PNVM_VAR, pnvm)];
        let all = Wanted {
            realtek: true,
            intel: true,
            twist: Twist::None,
        };
        let found = firmwares(true, all, &env_of(&vars), &Installed::NONE).unwrap();
        assert!(found.entries.is_empty());
        assert_eq!(found.notices.len(), 1, "{:?}", found.notices);
    }

    /// Avec l'option : les deux fichiers exigés, vérifiés par l'analyse de
    /// Quartz, et la licence dite ; inversés, refusés en nommant la
    /// variable ; Realtek jamais cherché sans son option.
    #[test]
    fn the_intel_option_wants_both_files_checked_and_tells_the_licence() {
        let (ucode, pnvm) = test_intel_files().unwrap();
        let both = [(IWL_UCODE_VAR, ucode.clone()), (IWL_PNVM_VAR, pnvm.clone())];
        let found = firmwares(false, INTEL, &env_of(&both), &Installed::NONE).unwrap();
        let names: Vec<&str> = found.entries.iter().map(|(n, _)| *n).collect();
        assert_eq!(names, [IWL_UCODE_ENTRY, IWL_PNVM_ENTRY]);
        assert!(found.notices.iter().any(|n| {
            n.starts_with("image avec micrologiciel Intel : ne pas publier sans la licence")
        }));
        for one in [&both[..1], &both[1..]] {
            assert!(firmwares(false, INTEL, &env_of(one), &Installed::NONE).is_err());
        }
        let swapped = [(IWL_UCODE_VAR, pnvm.clone()), (IWL_PNVM_VAR, ucode.clone())];
        let error = firmwares(false, INTEL, &env_of(&swapped), &Installed::NONE)
            .unwrap_err()
            .to_string();
        assert!(error.starts_with("SILEX_IWL_UCODE ("), "{error}");
        let here = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml");
        let installed = Installed {
            firmware: std::slice::from_ref(&here),
            licence: &[],
        };
        let found = firmwares(false, Wanted::default(), &env_of(&[]), &installed).unwrap();
        assert!(found.entries.is_empty() && found.notices.is_empty());
    }

    /// Le shell n'entre dans l'image livrée qu'avec l'empreinte épinglée, et
    /// sa licence avec lui ; l'image d'essai n'en a pas.
    #[test]
    fn the_shell_enters_the_shipped_image_by_its_pinned_sum_alone() {
        let here = Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml");
        let missing = shell_binary(&here.join("absent"), "00").unwrap_err();
        assert!(
            missing.to_string().contains("outils/freres.sh"),
            "{missing}"
        );
        let sum = sha256_hex(&fs::read(&here).unwrap());
        let wrong = shell_binary(&here, "00").unwrap_err();
        assert!(wrong.to_string().contains(&sum), "{wrong}");
        // La bonne empreinte passe ; ce fichier n'est pas un exécutable.
        let foreign = shell_binary(&here, &sum).unwrap_err();
        assert!(foreign.to_string().contains("exécutable"), "{foreign}");
        for death in [false, true] {
            let (data, files) =
                image_data(death, TestCrl::Revoking, false, Wanted::default()).unwrap();
            assert_eq!(data.iter().any(|(n, _)| *n == SHELL_ENTRY), !death);
            let licence = files.iter().find(|(n, _)| n == SHELL_LICENCE_FILE);
            assert_eq!(licence.is_some(), !death);
            if let Some((_, text)) = licence {
                let text = String::from_utf8_lossy(text);
                assert!(text.contains("MIT License") && text.contains("reuben olinsky"));
            }
            let third = files.iter().find(|(n, _)| n == SHELL_LICENCES_FILE);
            assert_eq!(third.is_some(), !death);
            if let Some((_, text)) = third {
                assert!(String::from_utf8_lossy(text).contains("tokio"));
            }
        }
        let absent = pinned(&here.join("absent"), "licences du shell", 10, "00");
        assert!(absent.unwrap_err().to_string().contains("licences"));
    }

    /// Pas de clé qui porte le shell sans ses deux textes de licence.
    #[test]
    fn a_key_with_the_shell_needs_both_its_licence_texts() {
        let image = basalte_image::pack(&[("init", b"x"), (SHELL_ENTRY, b"y")]).unwrap();
        let own = (SHELL_LICENCE_FILE.to_string(), b"MIT".to_vec());
        let third = (SHELL_LICENCES_FILE.to_string(), b"crates".to_vec());
        let empty = (SHELL_LICENCES_FILE.to_string(), Vec::new());
        assert!(shell_licensed(&image, &[own.clone(), third.clone()]).is_ok());
        for files in [vec![], vec![own.clone()], vec![third], vec![own, empty]] {
            assert!(shell_licensed(&image, &files).is_err());
        }
        let none = basalte_image::pack(&[("init", b"x")]).unwrap();
        assert!(shell_licensed(&none, &[]).is_ok());
    }

    /// Lecture bornée : au-delà, refusé en nommant la variable et le
    /// fichier ; illisible, de même.
    #[test]
    fn a_firmware_file_is_read_bounded_and_its_errors_are_named() {
        let here = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml");
        let len = fs::metadata(&here).unwrap().len();
        assert_eq!(read_firmware(&here, "V", len).unwrap().len() as u64, len);
        let error = read_firmware(&here, "V", len - 1).unwrap_err().to_string();
        assert!(
            error.starts_with(&format!("V ({}) : plus de", here.display())),
            "{error}"
        );
        let error = read_firmware(Path::new("/absent/f.ucode"), "SILEX_IWL_UCODE", 10)
            .unwrap_err()
            .to_string();
        assert!(
            error.starts_with("SILEX_IWL_UCODE (/absent/f.ucode) : "),
            "{error}"
        );
    }

    /// Seules les deux images de l'essai Intel ont le noyau d'essai, dans son
    /// propre dossier : jamais celui de l'image livrée.
    #[test]
    fn the_trial_kernel_is_for_the_intel_images_only() {
        for twist in [
            Twist::None,
            Twist::Counted,
            Twist::SlowFill,
            Twist::MemoryTaken,
            Twist::Timed,
            Twist::EngineDies,
            Twist::EngineLies,
            Twist::EngineMute,
        ] {
            assert_eq!(twist.kernel(), (&[][..], "basalte"), "{twist:?}");
        }
        for twist in [Twist::IntelWithout, Twist::IntelReading] {
            let (features, folder) = twist.kernel();
            assert_eq!(
                features,
                ["trial-quiet-screen", "trial-deadline", "test-build"]
            );
            assert_ne!(folder, "basalte");
        }
    }

    /// La clé refuse chaque trace de l'essai de la carte Intel, et l'image
    /// livrée ne reprend ni son dossier ni ses données.
    #[test]
    fn the_key_refuses_the_intel_trial() {
        for name in image::TRIAL_PROGRAMS {
            let image = basalte_image::pack(&[("init", b"x"), (name, b"y")]).unwrap();
            let error = fit_for_key(&image, &[], false).unwrap_err().to_string();
            assert!(error.contains(name), "{error}");
        }
        let rights = image::TRIAL_CHIP_RIGHTS.as_bytes();
        let image = basalte_image::pack(&[("init", b"x"), (CHIP_RIGHTS_ENTRY, rights)]).unwrap();
        let error = fit_for_key(&image, &[], false).unwrap_err().to_string();
        assert!(error.contains("carte d'affichage Intel"), "{error}");
        for twist in [Twist::IntelWithout, Twist::IntelReading] {
            let wanted = Wanted {
                twist,
                ..Wanted::default()
            };
            let (data, _) = image_data(false, TestCrl::Revoking, false, wanted).unwrap();
            let entry = |name| &data.iter().find(|(n, _)| *n == name).unwrap().1[..];
            assert_eq!(entry(CHIP_RIGHTS_ENTRY), rights);
            assert_eq!(entry(SAVED_ENTRY), NO_SAVED_NETWORK);
            assert!(data.iter().all(|(n, _)| *n != FIRMWARE_ENTRY));
        }
    }

    /// La clé publiée est contrôlée : toute entrée de micrologiciel, Intel
    /// ou Realtek, est vue dans la table de l'image.
    #[test]
    fn firmware_entries_are_seen_in_a_boot_image() {
        let with = basalte_image::pack(&[("init", b"x"), (IWL_PNVM_ENTRY, b"y")]).unwrap();
        assert_eq!(firmware_entries(&with).unwrap(), [IWL_PNVM_ENTRY]);
        let realtek = basalte_image::pack(&[("init", b"x"), (FIRMWARE_ENTRY, b"y")]).unwrap();
        assert_eq!(firmware_entries(&realtek).unwrap(), [FIRMWARE_ENTRY]);
        let none = basalte_image::pack(&[("init", b"x")]).unwrap();
        assert!(firmware_entries(&none).unwrap().is_empty());
    }

    /// Un micrologiciel rtw89 d'essai au format d'en-tête 0 : une section
    /// de quatre octets, rien de Realtek (l'en-tête suit
    /// `quartz_rtw89::firmware::Image::parse`).
    fn test_realtek() -> Vec<u8> {
        let mut words = [0u32; 8];
        words[3] = 48 << 16;
        words[6] = 1 << 8;
        let mut bytes: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
        for word in [0x8000_0000u32, 4, 0, 0] {
            bytes.extend_from_slice(&word.to_le_bytes());
        }
        bytes.extend_from_slice(&[0xA5; 4]);
        bytes
    }

    /// Fichiers Realtek d'essai sous `target/silex/rtw-essai/` : le
    /// micrologiciel d'essai et un texte de licence d'essai.
    fn test_realtek_files() -> (PathBuf, PathBuf) {
        let dir = work_dir().join("rtw-essai");
        fs::create_dir_all(&dir).unwrap();
        let (fw, licence) = (dir.join("essai-fw.bin"), dir.join("licence-essai.txt"));
        fs::write(&fw, test_realtek()).unwrap();
        fs::write(
            &licence,
            "Copyright (c) 2010, Realtek Semiconductor Corporation (texte d'essai)\n",
        )
        .unwrap();
        (fw, licence)
    }

    const REALTEK: Wanted = Wanted {
        realtek: true,
        intel: false,
        twist: Twist::None,
    };

    /// Avec l'option Realtek : le fichier vérifié par l'analyse de Quartz,
    /// sa licence exigée et jointe à côté de l'ESP avec un texte qui dit
    /// que l'image porte ce micrologiciel ; l'avis ne dit que le nom du
    /// fichier et sa taille, jamais son chemin.
    #[test]
    fn the_realtek_option_wants_a_checked_file_and_its_licence() {
        let (fw, licence) = test_realtek_files();
        let vars = [(FIRMWARE_VAR, fw.clone()), (LICENCE_VAR, licence.clone())];
        let found = firmwares(false, REALTEK, &env_of(&vars), &Installed::NONE).unwrap();
        let names: Vec<&str> = found.entries.iter().map(|(n, _)| *n).collect();
        assert_eq!(names, [FIRMWARE_ENTRY]);
        let files: Vec<&str> = found.files.iter().map(|(n, _)| n.as_str()).collect();
        assert_eq!(files, [LICENCE_FILE, FIRMWARE_NOTE_FILE]);
        assert_eq!(found.files[0].1, fs::read(&licence).unwrap());
        let note = String::from_utf8(found.files[1].1.clone()).unwrap();
        assert!(
            note.contains(FIRMWARE_ENTRY) && note.contains(LICENCE_FILE),
            "{note}"
        );
        let notice = found
            .notices
            .iter()
            .find(|n| n.starts_with("image avec micrologiciel Realtek"))
            .unwrap();
        assert!(notice.contains("essai-fw.bin, 52 octets"), "{notice}");
        let dir = fw.parent().unwrap().display().to_string();
        assert!(found.notices.iter().all(|n| !n.contains(&dir)), "{notice}");
        // Pris où linux-firmware les installe, sans variable.
        let installed = Installed {
            firmware: std::slice::from_ref(&fw),
            licence: std::slice::from_ref(&licence),
        };
        let found = firmwares(false, REALTEK, &env_of(&[]), &installed).unwrap();
        assert_eq!(found.entries.len(), 1);
        assert_eq!(found.files.len(), 2);
        // Sans licence : refusé, et c'est dit.
        let alone = [(FIRMWARE_VAR, fw.clone())];
        let error = firmwares(false, REALTEK, &env_of(&alone), &Installed::NONE)
            .unwrap_err()
            .to_string();
        assert!(error.contains(LICENCE_VAR), "{error}");
        // Une licence qui n'est pas celle de Realtek : refusée.
        let here = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml");
        let wrong = [(FIRMWARE_VAR, fw.clone()), (LICENCE_VAR, here.clone())];
        let error = firmwares(false, REALTEK, &env_of(&wrong), &Installed::NONE)
            .unwrap_err()
            .to_string();
        assert!(error.starts_with("SILEX_WIFI_LICENCE ("), "{error}");
        // Un fichier qui n'est pas un micrologiciel rtw89 (ici le PNVM
        // d'essai d'Intel) : refusé en nommant la variable.
        let (_, pnvm) = test_intel_files().unwrap();
        let swapped = [(FIRMWARE_VAR, pnvm), (LICENCE_VAR, licence)];
        let error = firmwares(false, REALTEK, &env_of(&swapped), &Installed::NONE)
            .unwrap_err()
            .to_string();
        assert!(
            error.starts_with("SILEX_WIFI_FW (") && error.contains("pas un micrologiciel rtw89"),
            "{error}"
        );
    }

    /// Une sortie de `zstd` en échec est récoltée et dite.
    #[test]
    fn a_broken_zst_is_refused_and_named() {
        let dir = work_dir().join("rtw-essai");
        fs::create_dir_all(&dir).unwrap();
        let broken = dir.join("abime.bin.zst");
        fs::write(&broken, b"pas du zstd").unwrap();
        let error = read_firmware(&broken, FIRMWARE_VAR, 1 << 20)
            .unwrap_err()
            .to_string();
        assert!(error.starts_with("SILEX_WIFI_FW ("), "{error}");
    }

    /// L'image d'essai porte les fichiers Intel d'essai de Quartz quand on
    /// les demande, et seulement alors ; ce ne sont pas ceux d'Intel (ils
    /// sont faits ici, et l'image livrée n'en prend que de l'environnement).
    #[test]
    fn the_test_image_carries_the_test_intel_files_when_asked() {
        let without = image_data(true, TestCrl::Revoking, false, Wanted::default())
            .unwrap()
            .0;
        assert!(
            without
                .iter()
                .all(|(n, _)| *n != IWL_UCODE_ENTRY && *n != IWL_PNVM_ENTRY)
        );
        let with = image_data(true, TestCrl::Revoking, true, Wanted::default())
            .unwrap()
            .0;
        let entry = |name: &str| {
            with.iter()
                .find(|(n, _)| *n == name)
                .map(|(_, b)| b.clone())
                .unwrap()
        };
        let ucode = entry(IWL_UCODE_ENTRY);
        // Le format TLV d'iwlwifi : quatre octets nuls puis la marque.
        assert_eq!(&ucode[4..8], &0x0A4C_5749_u32.to_le_bytes());
        assert!(!entry(IWL_PNVM_ENTRY).is_empty());
    }

    #[test]
    fn the_esp_holds_the_loader_the_kernel_and_the_boot_image() {
        let dir = work_dir().join("test-esp");
        let parts = Parts {
            loader: vec![1],
            kernel: vec![2],
            boot_image: vec![3],
            files: vec![(LICENCE_FILE.to_string(), vec![4])],
        };
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("stale"), b"x").unwrap();
        write_esp(&dir, &parts).unwrap();
        assert!(!dir.join("stale").exists());
        assert_eq!(fs::read(dir.join("EFI/BOOT/BOOTX64.EFI")).unwrap(), [1]);
        assert_eq!(fs::read(dir.join("silex/kernel.elf")).unwrap(), [2]);
        assert_eq!(fs::read(dir.join("silex/boot.img")).unwrap(), [3]);
        // La licence d'un micrologiciel est posée à côté, à la racine.
        assert_eq!(fs::read(dir.join(LICENCE_FILE)).unwrap(), [4]);
        fs::remove_dir_all(&dir).unwrap();
    }
}
