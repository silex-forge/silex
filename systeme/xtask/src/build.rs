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

use crate::image;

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
        features: &[CUT_FEATURE],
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
/// Variable qui désigne le micrologiciel (vide : aucun ; `.bin`, ou `.zst` décompressé
/// par `zstd`) ; à défaut, celui que Linux installe.
pub const FIRMWARE_VAR: &str = "SILEX_WIFI_FW";
/// Micrologiciel installé par Linux (paquet `linux-firmware`).
const FIRMWARE_PATHS: [&str; 2] = [
    "/usr/lib/firmware/rtw89/rtw8851b_fw-1.bin",
    "/usr/lib/firmware/rtw89/rtw8851b_fw-1.bin.zst",
];
/// Variable qui désigne le fichier du réseau enregistré (`ssid=`,
/// `psk=`) ; sans elle, l'image n'en porte aucun.
pub const SAVED_VAR: &str = "SILEX_WIFI_RESEAU";

/// Où est le micrologiciel : le fichier que désigne `wanted`
/// ([`FIRMWARE_VAR`]) ; une variable vide veut une image sans
/// micrologiciel (la capacité du pilote est alors retirée du manifeste) ;
/// sinon le premier de `installed` qui existe.
fn firmware_path(wanted: Option<std::ffi::OsString>, installed: &[PathBuf]) -> Option<PathBuf> {
    match wanted {
        Some(path) if path.is_empty() => None,
        Some(path) => Some(PathBuf::from(path)),
        None => installed.iter().find(|path| path.is_file()).cloned(),
    }
}

/// Le micrologiciel de la carte Wi-Fi, lu là où on l'a désigné ou là où
/// Linux l'a installé ; `None` s'il n'y en a pas : le pilote le dira.
/// Jamais versé dans un dépôt : il n'entre que dans l'image.
pub fn wifi_firmware() -> io::Result<Option<Vec<u8>>> {
    let installed: Vec<PathBuf> = FIRMWARE_PATHS.iter().map(PathBuf::from).collect();
    let found = firmware_path(std::env::var_os(FIRMWARE_VAR), &installed);
    let Some(path) = found else {
        return Ok(None);
    };
    if path.extension().is_some_and(|ext| ext == "zst") {
        let out = Command::new("zstd")
            .args(["-dc", "--"])
            .arg(&path)
            .stdin(Stdio::null())
            .output()?;
        if !out.status.success() {
            return Err(io::Error::other(format!(
                "{} : zstd a échoué",
                path.display()
            )));
        }
        return Ok(Some(out.stdout));
    }
    fs::read(&path).map(Some)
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
/// [`REVOKED_SERIAL`].
fn image_data(death: bool, crl: TestCrl) -> io::Result<Vec<(&'static str, Vec<u8>)>> {
    let mut data = vec![(CHIP_RIGHTS_ENTRY, image::CHIP_RIGHTS.as_bytes().to_vec())];
    if death {
        let authority = test_authority()?;
        data.push((TEST_ROOT_ENTRY, authority.root().as_ref().to_vec()));
        if let Some(list) = test_crl(crl)? {
            data.push((TEST_CRL_ENTRY, list));
        }
    }
    if let Some(firmware) = wifi_firmware()? {
        data.push((FIRMWARE_ENTRY, firmware));
    }
    let saved = match std::env::var_os(SAVED_VAR) {
        Some(path) => fs::read(path)?,
        None => NO_SAVED_NETWORK.to_vec(),
    };
    data.push((SAVED_ENTRY, saved));
    Ok(data)
}

/// Construit tout. Le noyau est le noyau livré, sans appel de
/// développement : les lignes d'état du bureau passent par sa capacité
/// `log`. Avec `death`,
/// le pilote PS/2 est celui qui meurt sur commande : image d'essai, jamais
/// celle de la clé. Avec `cut`, le service de fichiers de la partition est
/// l'`ardoised` d'essai qui s'arrête après cette étape de l'activation.
pub fn build_all(death: bool, cut: Option<Cut>, crl: TestCrl) -> io::Result<Parts> {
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
        features: &[],
        flags: KERNEL_RUSTFLAGS,
        target_name: "basalte",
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
        features: &[],
        flags: USER_RUSTFLAGS,
        target_name: "quartz",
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
    let table = image::ardoise_clients(image::BUREAU_MANIFEST).map_err(io::Error::other)?;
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
        target_name: cut.map_or("ardoise", |c| c.target),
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
        features: if death { &[FULL_FEATURE] } else { &[] },
        flags: USER_RUSTFLAGS,
        target_name: if death { "user-plein" } else { "user" },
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
    let programs = [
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
    ];
    let data = image_data(death, crl)?;
    let firmware = data.iter().any(|(name, _)| *name == FIRMWARE_ENTRY);
    let boot_image =
        image::boot_image_with_data(&programs, &data, &image::manifest(death, firmware))
            .map_err(io::Error::other)?;
    Ok(Parts {
        loader,
        kernel,
        boot_image,
    })
}

/// Les fichiers de l'ESP : (chemin relatif, contenu) du chargeur, du noyau
/// et de l'image de démarrage.
pub fn esp_files(parts: &Parts) -> Vec<(String, &[u8])> {
    basalte_image::esp_files(&parts.loader, &parts.kernel, &parts.boot_image).to_vec()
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
        let shipped = image_data(false, TestCrl::Revoking).unwrap();
        assert!(shipped.iter().all(|(name, _)| *name != TEST_ROOT_ENTRY));
        let test = image_data(true, TestCrl::Revoking).unwrap();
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
        let shipped = image_data(false, TestCrl::Revoking).unwrap();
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
        let data = image_data(true, TestCrl::Absent).unwrap();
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
            let data = image_data(death, TestCrl::Revoking).unwrap();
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
            let data = image_data(death, TestCrl::Revoking).unwrap();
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
            assert_eq!(cut.features, [CUT_FEATURE]);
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
            "build --release --locked --offline --target-dir /x -p p --target t"
        );
        let args = cargo_args("p", "t", &["a", "b"], Path::new("/x")).join(" ");
        assert!(args.ends_with("--features a,b"), "{args}");
    }

    #[test]
    fn the_firmware_is_the_one_asked_for_or_installed_and_empty_means_none() {
        let here = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml");
        let installed = [PathBuf::from("/absent/rtw8851b_fw"), here.clone()];
        assert_eq!(firmware_path(None, &installed), Some(here));
        assert_eq!(
            firmware_path(Some("/mon/fichier.bin".into()), &installed),
            Some(PathBuf::from("/mon/fichier.bin"))
        );
        assert_eq!(firmware_path(Some("".into()), &installed), None);
        assert_eq!(firmware_path(None, &installed[..1]), None);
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
