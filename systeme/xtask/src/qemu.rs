//! QEMU (q35 + OVMF) : lancement, moniteur (touches, souris, captures),
//! journal du noyau lu sur le port série.

use std::env;
use std::fs;
use std::io::{self, Read, Write};
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::thread::sleep;
use std::time::{Duration, Instant};

use crate::picture::Picture;
use crate::qmp::Keyboard;
use crate::vnc::Vnc;

/// Micrologiciels essayés : (code, variables).
const OVMF: [(&str, &str); 3] = [
    (
        "/usr/share/edk2/x64/OVMF_CODE.4m.fd",
        "/usr/share/edk2/x64/OVMF_VARS.4m.fd",
    ),
    (
        "/usr/share/OVMF/OVMF_CODE_4M.fd",
        "/usr/share/OVMF/OVMF_VARS_4M.fd",
    ),
    (
        "/usr/share/edk2/ovmf/OVMF_CODE.fd",
        "/usr/share/edk2/ovmf/OVMF_VARS.fd",
    ),
];

/// Numéros de série de la machine d'essai (table SMBIOS de type 1) et de
/// son disque : distinctifs, pour être cherchés au journal, qui ne les dit
/// jamais (`discret::journal`).
pub const MACHINE_SERIAL: &str = "SERIE-MACHINE-ESSAI";
pub const DISK_SERIAL: &str = "SERIE-DISQUE-ESSAI";

/// Plus grand journal série relu.
const MAX_LOG: u64 = 4 << 20;
/// Pas des attentes.
const STEP: Duration = Duration::from_millis(100);

/// `O_NONBLOCK` de Linux : ouvrir un tube sans attendre qui y écrit.
const NONBLOCK: i32 = 0o4000;
/// Plus grande capture lue.
const MAX_SCREEN: usize = 1 << 28;

/// Le tube nommé par lequel QEMU rend l'écran : ses octets ne passent que par
/// la mémoire du noyau, jamais par le disque. Une capture peut montrer une
/// clé de secours.
struct Screen {
    path: PathBuf,
}

impl Screen {
    /// Le tube de `dir`, neuf, à ce seul utilisateur.
    fn new(dir: &Path) -> io::Result<Self> {
        let path = dir.join("screen.tube");
        for old in [&path, &dir.join("screen.ppm")] {
            if old.exists() {
                fs::remove_file(old)?;
            }
        }
        let made = Command::new("mkfifo")
            .args(["-m", "600"])
            .arg(&path)
            .status()?;
        if made.success() {
            Ok(Self { path })
        } else {
            Err(io::Error::other(format!("mkfifo a fini en {made}")))
        }
    }

    /// Demande une capture par `ask`, qui reçoit le tube, et la lit.
    fn take(
        &self,
        ask: impl FnOnce(&Path) -> io::Result<()>,
        timeout: Duration,
    ) -> io::Result<Picture> {
        // Ouvert avant la demande : QEMU attendrait un lecteur.
        let mut tube = fs::OpenOptions::new()
            .read(true)
            .custom_flags(NONBLOCK)
            .open(&self.path)?;
        ask(&self.path)?;
        let end = Instant::now() + timeout;
        let mut bytes = Vec::new();
        let mut part = vec![0; 1 << 16];
        loop {
            match tube.read(&mut part) {
                // Personne n'y écrit, encore ou déjà.
                Ok(0) => {
                    if let Some(picture) = Picture::from_ppm(&bytes) {
                        return Ok(picture);
                    }
                    sleep(Duration::from_millis(5));
                }
                Ok(n) => bytes.extend_from_slice(&part[..n]),
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => {
                    sleep(Duration::from_millis(1));
                }
                Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
                Err(e) => return Err(e),
            }
            if bytes.len() > MAX_SCREEN {
                return Err(io::Error::other("capture d'écran trop grande"));
            }
            if Instant::now() >= end {
                return Err(io::Error::other("capture d'écran absente après 10 s"));
            }
        }
    }
}

impl Drop for Screen {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.path);
    }
}

/// Plus grand pas d'un déplacement de souris, par axe.
const MOUSE_STEP: i32 = 100;

/// Les pas, de [`MOUSE_STEP`] au plus par axe, qui font `(dx, dy)`.
fn mouse_steps(mut dx: i32, mut dy: i32) -> Vec<(i32, i32)> {
    let mut steps = Vec::new();
    while dx != 0 || dy != 0 {
        let step = (
            dx.clamp(-MOUSE_STEP, MOUSE_STEP),
            dy.clamp(-MOUSE_STEP, MOUSE_STEP),
        );
        steps.push(step);
        dx -= step.0;
        dy -= step.1;
    }
    steps
}

/// OVMF : `SILEX_OVMF_CODE` et `SILEX_OVMF_VARS` ensemble, sinon le premier
/// couple installé.
fn locate_ovmf() -> io::Result<(PathBuf, PathBuf)> {
    if let (Ok(code), Ok(vars)) = (env::var("SILEX_OVMF_CODE"), env::var("SILEX_OVMF_VARS")) {
        return Ok((code.into(), vars.into()));
    }
    OVMF.iter()
        .map(|(c, v)| (PathBuf::from(c), PathBuf::from(v)))
        .find(|(c, v)| c.is_file() && v.is_file())
        .ok_or_else(|| {
            io::Error::other(
                "micrologiciel OVMF introuvable (SILEX_OVMF_CODE et SILEX_OVMF_VARS le désignent)",
            )
        })
}

/// Mémoire vidéo de la machine du mode sûr, en Mio.
const SAFE_VIDEO_MIB: u64 = 16;

/// Attente, au plus, d'un écran au repos, captures comprises : jusqu'à la
/// 0.43.0, quarante pauses de 150 ms sans compter les captures (6 s
/// annoncées, davantage sans KVM en grand écran) ; désormais le temps vrai.
const SETTLE_TIMEOUT: Duration = Duration::from_secs(20);
/// Pause entre deux captures d'un écran qui se pose.
const SETTLE_PAUSE: Duration = Duration::from_millis(150);

/// Une capture d'un écran qui se pose.
pub struct Settled {
    /// La dernière capture.
    pub picture: Picture,
    /// Deux captures de suite identiques.
    pub still: bool,
}

/// Capture par `capture` jusqu'à deux images de suite identiques, ou
/// jusqu'à `deadline` : une capture lente compte dans l'attente, et
/// aucune n'est commencée si l'échéance tombe avant sa fin probable (la
/// pause comprise).
pub fn settle_until(
    mut capture: impl FnMut() -> io::Result<Picture>,
    deadline: Instant,
    pause: Duration,
) -> io::Result<Settled> {
    let mut last = capture()?;
    loop {
        if Instant::now() + pause >= deadline {
            return Ok(Settled {
                picture: last,
                still: false,
            });
        }
        sleep(pause);
        let next = capture()?;
        if next == last {
            return Ok(Settled {
                picture: next,
                still: true,
            });
        }
        last = next;
    }
}

/// La carte graphique virtio-gpu de la machine.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Gpu {
    #[default]
    None,
    /// Elle montre ce qu'on lui donne, sans dessiner.
    Plain,
    /// Elle sait dessiner : Venus, par la carte de l'hôte ([`venus_missing`]).
    Venus,
    /// La même, sans personne pour la regarder : QEMU ne relit pas l'écran à
    /// chaque image, ce que fait `egl-headless`. Aucune capture possible.
    Unseen,
}

impl Gpu {
    /// Elle sait dessiner.
    #[must_use]
    pub const fn draws(self) -> bool {
        matches!(self, Self::Venus | Self::Unseen)
    }
}

/// L'affichage d'une carte [`Gpu::Unseen`].
const UNSEEN_DISPLAY: &str = "dbus,p2p=yes,gl=on";

/// Mémoire que la carte de l'hôte partage avec Silex, en Mio.
const VENUS_WINDOW_MIB: u32 = 256;

/// Le programme que virglrenderer lance pour Venus, là où les distributions
/// le posent ; sa variable d'environnement passe avant.
const RENDER_SERVERS: [&str; 4] = [
    "/usr/lib/virgl_render_server",
    "/usr/libexec/virgl_render_server",
    "/usr/lib/virglrenderer/virgl_render_server",
    "/usr/local/libexec/virgl_render_server",
];

/// Ce qui manque à cet hôte pour une carte [`Gpu::Venus`] ; `None` : rien.
#[must_use]
pub fn venus_missing() -> Option<&'static str> {
    let server = env::var_os("RENDER_SERVER_EXEC_PATH").map(PathBuf::from);
    let known = RENDER_SERVERS.iter().map(PathBuf::from);
    if !server.into_iter().chain(known).any(|path| path.is_file()) {
        return Some("virgl_render_server");
    }
    let node = fs::read_dir("/dev/dri").is_ok_and(|entries| {
        let mut names = entries.flatten().map(|e| e.file_name());
        names.any(|name| name.to_string_lossy().starts_with("renderD"))
    });
    if !node {
        return Some("une carte graphique de l'hôte (/dev/dri/renderD*)");
    }
    let devices = Command::new("qemu-system-x86_64")
        .args(["-device", "help"])
        .output();
    let known = devices
        .is_ok_and(|out| String::from_utf8_lossy(&out.stdout).contains("\"virtio-gpu-gl-pci\""));
    (!known).then_some("virtio-gpu-gl-pci dans QEMU")
}

/// Ce qui manque à cet hôte pour la montrer dans une fenêtre ; `None` : rien.
#[must_use]
pub fn window_missing() -> Option<&'static str> {
    let displays = Command::new("qemu-system-x86_64")
        .args(["-display", "help"])
        .output();
    let known = displays.is_ok_and(|out| {
        let text = String::from_utf8_lossy(&out.stdout).into_owned();
        text.lines().any(|line| line.trim() == "sdl")
    });
    (!known).then_some("l'affichage SDL de QEMU")
}

/// La machine d'essai : écran, mémoire, accélération, contrôleur PS/2.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rig {
    /// Mode d'écran que le micrologiciel prend (lu de l'EDID de la carte).
    pub width: u32,
    pub height: u32,
    /// Mémoire, en Mio.
    pub memory_mib: u32,
    /// KVM demandé (pris seulement si l'hôte l'offre) ; sinon TCG.
    pub kvm: bool,
    /// Horloge du processeur annoncée invariante, sans quoi le noyau ne sert
    /// pas d'échéance entre deux battements ; prise seulement si l'hôte
    /// l'offre ([`invariant_clock`]) et sous KVM.
    pub invariant: bool,
    /// Contrôleur i8042 présent.
    pub i8042: bool,
    /// Machine du mode sûr : la carte offre des modes plus grands que
    /// `width` × `height`, qui est le mode que le micrologiciel prend et
    /// que le chargeur garde quand on fait Échap dans son menu.
    pub safe: bool,
    /// Contrôleur xHCI avec un clavier et une souris USB.
    pub usb: bool,
    /// Disque NVMe : l'image `disque.img` du dossier de la machine.
    pub nvme: bool,
    /// La partition d'essai du disque porte le volume d'un autre : le
    /// refus du service de fichiers est attendu au journal.
    pub foreign: bool,
    /// Carte réseau virtio sur le réseau de l'émulateur, dont l'adresse
    /// 10.0.2.100 mène aux serveurs d'essai de l'hôte, à ces ports ;
    /// `None` : aucune carte réseau.
    pub net: Option<NetPorts>,
    /// Carte graphique virtio-gpu (`gpu0`) de la définition du mode, à
    /// côté de la carte VGA du micrologiciel, montrée à un client VNC par
    /// la prise `vnc.sock` du dossier de la machine.
    pub gpu: Gpu,
    /// Un contrôleur réseau « autre » (classe 02.80.00, celle du Wi-Fi)
    /// qui n'est pas la puce RTL8851B : le commutateur `rocker` de QEMU
    /// (1b36:0006). Le droit par puce du pilote Wi-Fi ne doit pas l'ouvrir.
    pub decoy: bool,
    /// Le processeur annonce `rdrand`, seule source d'aléa d'Ardoise ;
    /// `false` : le chiffrement est refusé faute d'aléa.
    pub rdrand: bool,
    /// La ligne d'échec de la sonde HTTPS que le scénario attend (liste de
    /// révocation refusée ; son début si la taille varie) : seule celle-là
    /// est tolérée au journal.
    pub https_failure: Option<&'static str>,
}

impl Rig {
    /// Machine accélérée par KVM : demandé, et offert par l'hôte.
    pub fn accelerated(&self) -> bool {
        self.kvm && kvm_offered()
    }

    /// La machine ordinaire des scénarios.
    pub const DEFAULT: Self = Self {
        width: 1360,
        height: 768,
        memory_mib: 768,
        kvm: true,
        invariant: true,
        i8042: true,
        safe: false,
        usb: false,
        nvme: false,
        foreign: false,
        net: None,
        gpu: Gpu::None,
        decoy: false,
        rdrand: true,
        https_failure: None,
    };

    /// Nom court, pour les dossiers et les verdicts : `1280x800`, suivi de
    /// ce qui s'écarte de la machine ordinaire.
    pub fn label(&self) -> String {
        let mut label = format!("{}x{}", self.width, self.height);
        if !self.kvm {
            label.push_str("-tcg");
        }
        if self.memory_mib != Self::DEFAULT.memory_mib {
            label.push_str(&format!("-{}M", self.memory_mib));
        }
        if !self.i8042 {
            label.push_str("-sans-ps2");
        }
        if self.safe {
            label.push_str("-sur");
        }
        if self.usb {
            label.push_str("-usb");
        }
        if self.nvme {
            label.push_str("-nvme");
        }
        if self.foreign {
            label.push_str("-etrangere");
        }
        if self.net.is_some() {
            label.push_str("-reseau");
        }
        match self.gpu {
            Gpu::None => {}
            Gpu::Plain => label.push_str("-carte"),
            Gpu::Venus => label.push_str("-venus"),
            Gpu::Unseen => label.push_str("-venus-sans-relecture"),
        }
        if self.decoy {
            label.push_str("-leurre");
        }
        if !self.rdrand {
            label.push_str("-sans-rdrand");
        }
        label
    }

    /// Mémoire vidéo de la carte, en Mio : la plus petite puissance de
    /// deux qui porte le mode en 32 bits par point. Le chargeur prend le
    /// plus grand mode que le micrologiciel offre, et le micrologiciel
    /// offre tous ceux de sa liste que cette mémoire porte : la borner
    /// borne la liste. Le mode demandé n'est donc pris que s'il est le plus
    /// grand de sa taille de mémoire (832 × 624, 1360 × 768, 1920 × 1080,
    /// 2560 × 1600, 3840 × 2160). La
    /// machine du mode sûr a 16 Mio : des modes plus grands existent.
    fn video_mib(&self) -> u64 {
        if self.safe {
            return SAFE_VIDEO_MIB;
        }
        let bytes = u64::from(self.width) * u64::from(self.height) * 4;
        bytes.div_ceil(1 << 20).next_power_of_two()
    }
}

/// Comment la machine est montrée et écoutée.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// Fenêtre de QEMU, port série sur la sortie standard.
    Window,
    /// Sans fenêtre : moniteur sur l'entrée standard de QEMU, port série
    /// dans le fichier donné.
    Driven,
}

/// Sous KVM, l'APIC local est émulé par QEMU et non par le noyau de l'hôte.
/// Avec l'APIC du noyau, sur la machine de travail, un processeur virtuel
/// arrêté par `hlt` dans le micrologiciel n'était parfois plus réveillé par
/// sa minuterie : le menu du chargeur restait figé sur « Démarrage dans
/// 3 s » jusqu'à ce qu'une commande du moniteur réveille le processeur, et
/// le scénario échouait faute de première image.
const KVM_IRQCHIP: &str = ",kernel-irqchip=split";

/// Contrôleur xHCI, clavier et souris USB (protocole de démarrage) sur ses
/// ports racine.
const USB_DEVICES: [&str; 3] = [
    "qemu-xhci,id=xhci",
    "usb-kbd,bus=xhci.0",
    "usb-mouse,bus=xhci.0",
];

/// Adresse et port, vus de Silex, du serveur d'essai de l'hôte.
pub const GUEST_ECHO: &str = "10.0.2.100:7";
/// Adresse, vue de Silex, des serveurs HTTPS d'essai de l'hôte.
const GUEST_SERVER: &str = "10.0.2.100";
/// Leurs ports, vus de Silex : la page, le certificat expiré, l'autre
/// autorité, le certificat révoqué.
pub const GUEST_HTTPS_PORTS: [u16; crate::https::SERVERS] = [443, 444, 445, 446];

/// Ports de l'hôte des serveurs d'essai du réseau.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NetPorts {
    /// Le serveur d'écho TCP (10.0.2.100:7).
    pub echo: u16,
    /// Les serveurs HTTPS, dans l'ordre de [`GUEST_HTTPS_PORTS`].
    pub https: [u16; crate::https::SERVERS],
}

impl NetPorts {
    /// Les redirections de l'émulateur : de 10.0.2.100 vers l'hôte. L'écho
    /// passe par une prise ouverte au démarrage, une seule connexion ;
    /// chaque connexion HTTPS par le relais `relay` (ce programme, voir
    /// [`crate::relais`]), lancé pour elle : elle finit, et sa place dans la
    /// pile de Silex se rend.
    fn forwards(&self, relay: &str) -> String {
        let mut rules = vec![format!(
            "guestfwd=tcp:{GUEST_ECHO}-tcp:127.0.0.1:{}",
            self.echo
        )];
        for (guest, host) in GUEST_HTTPS_PORTS.iter().zip(self.https) {
            rules.push(format!(
                "guestfwd=tcp:{GUEST_SERVER}:{guest}-cmd:{relay} {} {host}",
                crate::relais::COMMAND
            ));
        }
        rules.join(",")
    }
}
/// Le programme du relais : celui-ci. Son chemin passe dans une option de
/// l'émulateur, coupée aux virgules, et dans une commande, coupée aux
/// espaces : il n'en porte pas.
fn relay_program() -> String {
    let path = std::env::current_exe().map_or_else(|_| "xtask".into(), |p| p.display().to_string());
    assert!(
        !path.contains([',', ' ']),
        "chemin du relais sans virgule ni espace exigé : {path}"
    );
    path
}

/// Adresse de la carte réseau des scénarios.
pub const GUEST_MAC: &str = "52:54:00:12:34:56";

/// Nom de l'image du disque NVMe, dans le dossier de la machine.
pub const DISK_IMAGE: &str = "disque.img";
/// Nom de la prise VNC de la carte graphique, dans le dossier de la
/// machine.
const VNC_SOCKET: &str = "vnc.sock";

/// Nom de la prise QMP, dans le dossier de la machine.
const QMP_SOCKET: &str = "qmp.sock";

/// La prise VNC de la machine du dossier `dir`.
pub fn vnc_socket(dir: &Path) -> PathBuf {
    socket(dir, VNC_SOCKET)
}

/// La prise `name` du dossier `dir`, relative au dossier courant quand elle
/// peut l'être : le chemin d'une prise Unix tient en 108 octets, et celui des
/// dossiers de scénarios est plus long.
pub fn socket(dir: &Path, name: &str) -> PathBuf {
    let path = dir.join(name);
    env::current_dir()
        .ok()
        .and_then(|here| path.strip_prefix(here).ok().map(Path::to_path_buf))
        .unwrap_or(path)
}
/// Le leurre de [`Rig::decoy`] : un commutateur Rocker sans port, de la
/// classe 02.80.00 mais de 1b36:0006.
pub const DECOY_DEVICE: &str = "rocker,name=leurre";

/// La fenêtre d'une machine dont la carte dessine : son image est dans la
/// mémoire de la carte de l'hôte. SDL ouvre une fenêtre par carte ; GTK range
/// la seconde dans un onglet caché, que Silex voit comme un écran éteint, et
/// échoue à partager la carte de l'hôte (`eglMakeCurrent failed`).
const WINDOW_WITH_CARD: &str = "sdl,gl=on";

/// Nom de la carte graphique virtio-gpu pour le moniteur.
pub const GPU_DEVICE: &str = "gpu0";

/// Arguments de QEMU ; `dir` : dossier de la machine (journal série,
/// image du disque).
fn args(code: &Path, vars: &Path, esp: &Path, rig: &Rig, mode: Mode, dir: &Path) -> Vec<String> {
    let mut machine = String::from("q35");
    if !rig.i8042 {
        machine.push_str(",i8042=off");
    }
    if rig.kvm {
        machine.push_str(KVM_IRQCHIP);
    }
    let venus = rig.gpu.draws();
    if venus {
        machine.push_str(",memory-backend=mem");
    }
    let mut args = vec!["-machine".to_string(), machine, "-no-reboot".to_string()];
    let mut cpu = String::from(if rig.kvm {
        "host,la57=off"
    } else {
        "max,la57=off"
    });
    if rig.kvm && rig.invariant {
        cpu.push_str(",+invtsc");
    }
    if !rig.rdrand {
        cpu.push_str(",-rdrand");
    }
    args.extend(["-cpu".to_string(), cpu]);
    if rig.kvm {
        args.extend(["-accel", "kvm"].map(String::from));
    }
    args.extend([
        // L'horloge de la machine en UTC, à l'heure de l'hôte : le chargeur
        // la lit, Basalte la publie, et les certificats se jugent contre
        // elle.
        "-rtc".to_string(),
        "base=utc".to_string(),
        "-smbios".to_string(),
        format!("type=1,serial={MACHINE_SERIAL}"),
        "-m".to_string(),
        format!("{}M", rig.memory_mib),
        "-vga".to_string(),
        "none".to_string(),
        "-device".to_string(),
        format!(
            "VGA,xres={},yres={},vgamem_mb={}",
            rig.width,
            rig.height,
            rig.video_mib()
        ),
        "-drive".to_string(),
        format!("if=pflash,format=raw,readonly=on,file={}", code.display()),
        "-drive".to_string(),
        format!("if=pflash,format=raw,file={}", vars.display()),
        "-drive".to_string(),
        format!("format=raw,file=fat:rw:{}", esp.display()),
    ]);
    match rig.net {
        // Le réseau de l'émulateur (DHCP et DNS de QEMU) ; ce qui va vers
        // 10.0.2.100 (7, 443, 444, 445, 446) est suivi vers les serveurs d'essai
        // de l'hôte.
        Some(ports) => args.extend([
            "-netdev".to_string(),
            format!("user,id=net0,{}", ports.forwards(&relay_program())),
            "-device".to_string(),
            format!("virtio-net-pci,disable-legacy=on,netdev=net0,romfile=,mac={GUEST_MAC}"),
        ]),
        None => args.extend(["-nic".to_string(), "none".to_string()]),
    }
    if rig.usb {
        for device in USB_DEVICES {
            args.extend(["-device".to_string(), device.to_string()]);
        }
    }
    if rig.nvme {
        // Disque inscriptible pour QEMU : s'il reste identique à l'octet,
        // c'est que Silex n'y a rien écrit.
        args.extend([
            "-drive".to_string(),
            format!(
                "if=none,id=disque,format=raw,file={}",
                dir.join(DISK_IMAGE).display()
            ),
            "-device".to_string(),
            format!("nvme,serial={DISK_SERIAL},drive=disque"),
        ]);
    }
    if rig.decoy {
        args.extend(["-device".to_string(), DECOY_DEVICE.to_string()]);
    }
    if venus {
        // Ce que la carte de l'hôte partage avec Silex demande que la mémoire de
        // la machine soit elle-même partageable.
        args.extend([
            "-object".to_string(),
            format!("memory-backend-memfd,id=mem,size={}M", rig.memory_mib),
        ]);
    }
    if rig.gpu != Gpu::None {
        let model = if venus {
            format!("virtio-gpu-gl-pci,venus=on,blob=on,hostmem={VENUS_WINDOW_MIB}M")
        } else {
            "virtio-gpu-pci".to_string()
        };
        let card = [
            "-device".to_string(),
            format!(
                "{model},id={GPU_DEVICE},xres={},yres={}",
                rig.width, rig.height
            ),
        ];
        if mode == Mode::Window {
            // Avant tout autre écran : SDL ne sait partager la carte de l'hôte
            // qu'avec le premier.
            args.splice(0..0, card);
        } else {
            args.extend(card);
            if rig.gpu != Gpu::Unseen {
                args.extend([
                    "-vnc".to_string(),
                    format!("unix:{},display={GPU_DEVICE}", vnc_socket(dir).display()),
                ]);
            }
        }
    }
    match mode {
        Mode::Window => {
            if venus {
                args.extend(["-display", WINDOW_WITH_CARD].map(String::from));
            }
            args.extend(["-serial", "stdio"].map(String::from));
        }
        Mode::Driven => args.extend([
            "-display".to_string(),
            match rig.gpu {
                Gpu::Venus => "egl-headless",
                Gpu::Unseen => UNSEEN_DISPLAY,
                Gpu::None | Gpu::Plain => "none",
            }
            .to_string(),
            "-monitor".to_string(),
            "stdio".to_string(),
            "-serial".to_string(),
            format!("file:{}", dir.join("serial.log").display()),
            "-qmp".to_string(),
            format!(
                "unix:{},server=on,wait=off",
                socket(dir, QMP_SOCKET).display()
            ),
        ]),
    }
    args
}

/// L'hôte offre KVM et `SILEX_NO_KVM` n'est pas défini.
fn kvm_offered() -> bool {
    env::var_os("SILEX_NO_KVM").is_none() && Path::new("/dev/kvm").exists()
}

/// L'hôte dit-il, dans son `/proc/cpuinfo`, que l'horloge de ses processeurs
/// ne change ni de cadence ni ne s'arrête ?
fn invariant_clock(cpuinfo: &str) -> bool {
    let mut flags = cpuinfo
        .lines()
        .filter(|line| line.starts_with("flags"))
        .peekable();
    // Un seul qui ne le dit pas suffit : QEMU peut courir sur lui.
    flags.peek().is_some()
        && flags.all(|line| {
            let has = |flag| line.split_whitespace().any(|f| f == flag);
            has("constant_tsc") && has("nonstop_tsc")
        })
}

/// Prépare la commande : copie fraîche des variables d'OVMF dans `dir`.
fn command(esp: &Path, dir: &Path, rig: &Rig, mode: Mode) -> io::Result<Command> {
    let (code, vars) = locate_ovmf()?;
    fs::create_dir_all(dir)?;
    let vars_copy = dir.join("ovmf-vars.fd");
    fs::copy(&vars, &vars_copy)?;
    let rig = Rig {
        kvm: rig.kvm && kvm_offered(),
        invariant: rig.invariant
            && fs::read_to_string("/proc/cpuinfo").is_ok_and(|text| invariant_clock(&text)),
        ..*rig
    };
    let mut cmd = Command::new("qemu-system-x86_64");
    cmd.args(args(&code, &vars_copy, esp, &rig, mode, dir));
    Ok(cmd)
}

/// Lance Silex dans une fenêtre et attend la fin de QEMU.
pub fn run_window(esp: &Path, dir: &Path, rig: &Rig) -> io::Result<()> {
    let status = command(esp, dir, rig, Mode::Window)?.status()?;
    if status.success() {
        Ok(())
    } else {
        Err(io::Error::other(format!("QEMU a fini en {status}")))
    }
}

/// Une machine pilotée par son moniteur.
pub struct Machine {
    child: Child,
    monitor: ChildStdin,
    dir: PathBuf,
    esp: PathBuf,
    screen: Screen,
    /// La vue de la carte qui dessine ([`Gpu::Venus`]) : son image est une
    /// texture de l'hôte, que `screendump` ne sait pas rendre ; toutes les
    /// captures se font par elle.
    venus: Option<Option<Vnc>>,
}

impl Machine {
    /// Démarre l'ESP `esp` ; fichiers de travail dans `dir`.
    pub fn start(esp: &Path, dir: &Path, rig: &Rig) -> io::Result<Self> {
        let mut cmd = command(esp, dir, rig, Mode::Driven)?;
        let serial = dir.join("serial.log");
        if serial.exists() {
            fs::remove_file(&serial)?;
        }
        let screen = Screen::new(dir)?;
        let mut child = cmd
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()?;
        let monitor = child.stdin.take().expect("entrée du moniteur");
        Ok(Self {
            child,
            monitor,
            dir: dir.to_path_buf(),
            esp: esp.to_path_buf(),
            screen,
            venus: (rig.gpu == Gpu::Venus).then_some(None),
        })
    }

    /// L'ESP démarrée : une autre machine peut la démarrer aussi.
    pub fn esp(&self) -> &Path {
        &self.esp
    }

    /// Journal du noyau écrit jusqu'ici (borné).
    pub fn log(&self) -> String {
        let path = self.dir.join("serial.log");
        let mut text = Vec::new();
        if let Ok(file) = fs::File::open(path) {
            let _ = file.take(MAX_LOG).read_to_end(&mut text);
        }
        String::from_utf8_lossy(&text).into_owned()
    }

    /// Attend que le journal contienne `needle`.
    pub fn wait_for(&mut self, needle: &str, timeout: Duration) -> io::Result<()> {
        let end = Instant::now() + timeout;
        loop {
            if self.log().contains(needle) {
                return Ok(());
            }
            if let Some(status) = self.child.try_wait()? {
                return Err(io::Error::other(format!(
                    "QEMU a fini ({status}) avant « {needle} »"
                )));
            }
            if Instant::now() >= end {
                return Err(io::Error::other(format!(
                    "« {needle} » absent du journal après {} s",
                    timeout.as_secs()
                )));
            }
            sleep(STEP);
        }
    }

    /// Coupe le courant : QEMU est tué sur-le-champ, sans rien demander au
    /// système, comme une prise qu'on arrache.
    pub fn kill(&mut self) -> io::Result<()> {
        self.child.kill()?;
        self.child.wait().map(|_| ())
    }

    /// Attend que QEMU finisse de lui-même (machine éteinte).
    pub fn wait_exit(&mut self, timeout: Duration) -> io::Result<()> {
        let end = Instant::now() + timeout;
        while self.child.try_wait()?.is_none() {
            if Instant::now() >= end {
                return Err(io::Error::other(format!(
                    "la machine tourne encore après {} s",
                    timeout.as_secs()
                )));
            }
            sleep(STEP);
        }
        Ok(())
    }

    /// Envoie une commande au moniteur.
    pub fn monitor(&mut self, command: &str) -> io::Result<()> {
        writeln!(self.monitor, "{command}")?;
        self.monitor.flush()
    }

    /// Appuie et relâche une touche (nom du moniteur : `a`, `ret`,
    /// `meta_l`, `shift-a`…).
    pub fn key(&mut self, name: &str) -> io::Result<()> {
        self.monitor(&format!("sendkey {name}"))?;
        // `sendkey` tient la touche 100 ms : la suivante part après.
        sleep(Duration::from_millis(200));
        Ok(())
    }

    /// Le clavier, événement par événement (voir [`Keyboard`]).
    pub fn keyboard(&self) -> io::Result<Keyboard> {
        Keyboard::connect(&socket(&self.dir, QMP_SOCKET))
    }

    /// Déplace la souris de `(dx, dy)` points (vers la droite, vers le bas).
    ///
    /// La souris PS/2 de QEMU porte 127 points au plus par paquet et sa
    /// file ne garde que quatre paquets : un grand déplacement demandé d'un
    /// coup n'arriverait qu'en partie. Il est donc envoyé par pas.
    pub fn mouse_move(&mut self, dx: i32, dy: i32) -> io::Result<()> {
        for (x, y) in mouse_steps(dx, dy) {
            self.monitor(&format!("mouse_move {x} {y}"))?;
            sleep(Duration::from_millis(40));
        }
        sleep(STEP);
        Ok(())
    }

    /// Enfonce (`true`) ou relâche le bouton gauche.
    pub fn mouse_left(&mut self, pressed: bool) -> io::Result<()> {
        self.monitor(&format!("mouse_button {}", u8::from(pressed)))?;
        sleep(STEP);
        Ok(())
    }

    /// Capture l'écran (celui du micrologiciel, la carte VGA).
    pub fn screenshot(&mut self) -> io::Result<Picture> {
        self.screenshot_of(None)
    }

    /// Capture l'écran de la carte `device` (`None` : la carte VGA).
    pub fn screenshot_of(&mut self, device: Option<&str>) -> io::Result<Picture> {
        if let Some(view) = &mut self.venus {
            if view.is_none() {
                *view = Some(Vnc::connect(&vnc_socket(&self.dir))?);
            }
            if let Some(vnc) = view {
                return vnc.picture();
            }
        }
        let monitor = &mut self.monitor;
        let ask = |path: &Path| {
            let device = device.map_or(String::new(), |d| format!(" {d}"));
            writeln!(monitor, "screendump {}{device}", path.display())?;
            monitor.flush()
        };
        self.screen.take(ask, Duration::from_secs(10))
    }

    /// Capture l'écran une fois qu'il ne change plus (deux captures de
    /// suite identiques).
    pub fn settled(&mut self) -> io::Result<Picture> {
        self.settled_of(None)
    }

    /// Capture l'écran de la carte `device` une fois qu'il ne change plus,
    /// [`SETTLE_TIMEOUT`] au plus, captures comprises.
    pub fn settled_of(&mut self, device: Option<&str>) -> io::Result<Picture> {
        let deadline = Instant::now() + SETTLE_TIMEOUT;
        let settled = settle_until(|| self.screenshot_of(device), deadline, SETTLE_PAUSE)?;
        if settled.still {
            Ok(settled.picture)
        } else {
            Err(io::Error::other(format!(
                "l'écran change encore après {} s",
                SETTLE_TIMEOUT.as_secs()
            )))
        }
    }

    /// L'écran au repos, ou la dernière capture faite à `deadline` : aucune
    /// capture n'est commencée après l'échéance.
    pub fn settled_until(&mut self, deadline: Instant) -> io::Result<Picture> {
        settle_until(|| self.screenshot_of(None), deadline, SETTLE_PAUSE).map(|s| s.picture)
    }
}

impl Drop for Machine {
    fn drop(&mut self) {
        let _ = self.monitor("quit");
        let end = Instant::now() + Duration::from_secs(3);
        while Instant::now() < end {
            if matches!(self.child.try_wait(), Ok(Some(_))) {
                return;
            }
            sleep(STEP);
        }
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Une capture passe d'un processus à l'autre sans devenir un fichier, et
    /// rien n'en reste.
    #[test]
    fn a_capture_never_becomes_a_file() {
        let dir = crate::build::work_dir().join("essais").join("tube");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("screen.ppm"), b"reste").unwrap();
        let screen = Screen::new(&dir).unwrap();
        let (width, height) = (640u32, 480u32);
        let mut ppm = format!("P6\n{width} {height}\n255\n").into_bytes();
        ppm.extend((0..width * height * 3).map(|i| (i % 251) as u8));
        for _ in 0..2 {
            let sent = ppm.clone();
            let mut writer = None;
            let picture = screen
                .take(
                    |path| {
                        let path = path.to_path_buf();
                        writer = Some(std::thread::spawn(move || {
                            let mut out = fs::OpenOptions::new().write(true).open(path).unwrap();
                            out.write_all(&sent).unwrap();
                        }));
                        Ok(())
                    },
                    Duration::from_secs(10),
                )
                .unwrap();
            writer.unwrap().join().unwrap();
            assert!(Picture::from_ppm(&ppm).unwrap() == picture);
            let files: Vec<_> = fs::read_dir(&dir).unwrap().map(Result::unwrap).collect();
            assert_eq!(files.len(), 1);
            assert!(!files[0].file_type().unwrap().is_file());
        }
        // Une capture coupée en route n'est pas rendue.
        let cut = screen.take(
            |path| {
                let path = path.to_path_buf();
                std::thread::spawn(move || {
                    let mut out = fs::OpenOptions::new().write(true).open(path).unwrap();
                    let _ = out.write_all(b"P6\n640 480\n255\nabc");
                });
                Ok(())
            },
            Duration::from_millis(300),
        );
        assert!(cut.is_err());
        drop(screen);
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 0);
        fs::remove_dir(&dir).unwrap();
    }

    fn joined(rig: &Rig, mode: Mode) -> String {
        args(
            Path::new("/c.fd"),
            Path::new("/v.fd"),
            Path::new("/esp"),
            rig,
            mode,
            Path::new("/d"),
        )
        .join(" ")
    }

    const TCG: Rig = Rig {
        kvm: false,
        ..Rig::DEFAULT
    };

    #[test]
    fn a_driven_machine_has_no_window_a_monitor_and_a_serial_file() {
        let a = joined(&TCG, Mode::Driven);
        for part in [
            "-machine q35 ",
            "-cpu max,la57=off",
            "-m 768M",
            "-vga none -device VGA,xres=1360,yres=768,vgamem_mb=4",
            "if=pflash,format=raw,readonly=on,file=/c.fd",
            "if=pflash,format=raw,file=/v.fd",
            "format=raw,file=fat:rw:/esp",
            "-display none",
            "-monitor stdio",
            "-serial file:/d/serial.log",
            "-qmp unix:/d/qmp.sock,server=on,wait=off",
            "-nic none",
            "-no-reboot",
        ] {
            assert!(a.contains(part), "{part} absent de {a}");
        }
        assert!(!a.contains("kvm"), "{a}");
    }

    #[test]
    fn a_window_shows_the_screen_and_the_serial_port() {
        let a = joined(&Rig::DEFAULT, Mode::Window);
        assert!(
            a.contains("-serial stdio") && !a.contains("-display none"),
            "{a}"
        );
        assert!(
            a.contains("-cpu host,la57=off,+invtsc ") && a.contains("-accel kvm"),
            "{a}"
        );
        assert!(a.contains("-machine q35,kernel-irqchip=split "), "{a}");
    }

    /// L'horloge invariante n'est annoncée que là où l'hôte l'a, et sous KVM.
    #[test]
    fn the_invariant_clock_is_the_host_s() {
        let host = "processor : 0\nflags\t\t: fpu tsc constant_tsc nonstop_tsc arat\n";
        assert!(invariant_clock(host));
        assert!(!invariant_clock(&host.replace("nonstop_tsc", "")));
        assert!(!invariant_clock(""));
        assert!(invariant_clock(&format!("{host}{host}")));
        let odd = host.replace("constant_tsc", "");
        assert!(!invariant_clock(&format!("{host}{odd}")));
        let rig = Rig {
            invariant: false,
            ..Rig::DEFAULT
        };
        assert!(joined(&rig, Mode::Driven).contains("-cpu host,la57=off "));
        assert!(joined(&TCG, Mode::Driven).contains("-cpu max,la57=off "));
    }

    /// La carte que personne ne regarde : ni VNC, ni relecture de l'écran.
    #[test]
    fn an_unseen_card_draws_without_being_read_back() {
        let rig = Rig {
            gpu: Gpu::Unseen,
            ..Rig::DEFAULT
        };
        let a = joined(&rig, Mode::Driven);
        assert!(a.contains("venus=on") && a.contains("-display dbus,p2p=yes,gl=on "));
        assert!(!a.contains("-vnc") && !a.contains("egl-headless"));
    }

    /// La carte qui dessine, dans une fenêtre : la même que pour les scénarios,
    /// sans la vue VNC, qui fermerait la fenêtre.
    #[test]
    fn a_window_can_have_the_drawing_card_of_the_scenarios() {
        let rig = Rig {
            gpu: Gpu::Venus,
            ..Rig::DEFAULT
        };
        let (window, driven) = (joined(&rig, Mode::Window), joined(&rig, Mode::Driven));
        let card =
            "-device virtio-gpu-gl-pci,venus=on,blob=on,hostmem=256M,id=gpu0,xres=1360,yres=768";
        assert!(window.contains(card) && driven.contains(card), "{window}");
        assert!(window.contains("memory-backend-memfd,id=mem,size=768M"));
        assert!(window.contains(&format!("-display {WINDOW_WITH_CARD} ")));
        // SDL ne fait un contexte OpenGL que pour le premier écran.
        assert!(window.find("virtio-gpu-gl-pci") < window.find("-device VGA"));
        assert!(driven.find("virtio-gpu-gl-pci") > driven.find("-device VGA"));
        assert!(!window.contains("-vnc") && !window.contains("egl-headless"));
    }

    /// Une machine sans `rdrand` (scénario « chiffre-sans-alea ») : le
    /// processeur ne l'annonce plus, sous KVM comme sans ; le nom le dit.
    #[test]
    fn a_machine_without_rdrand_hides_it_from_the_processor() {
        for kvm in [true, false] {
            let rig = Rig {
                kvm,
                rdrand: false,
                ..Rig::DEFAULT
            };
            let a = joined(&rig, Mode::Driven);
            let cpu = if kvm {
                "-cpu host,la57=off,+invtsc,-rdrand "
            } else {
                "-cpu max,la57=off,-rdrand "
            };
            assert!(a.contains(cpu), "{a}");
            assert!(rig.label().ends_with("-sans-rdrand"), "{}", rig.label());
        }
        let a = joined(&Rig::DEFAULT, Mode::Driven);
        assert!(!a.contains("rdrand"), "{a}");
        assert!(!Rig::DEFAULT.label().contains("rdrand"));
    }

    /// Une capture lente ne repousse pas l'échéance : `settle_until` rend
    /// la dernière capture faite, sans en commencer une après l'échéance,
    /// même si l'écran bouge encore ; un écran immobile est rendu aussitôt.
    #[test]
    fn a_slow_capture_does_not_push_the_deadline_back() {
        let frame = |n: u8| {
            Picture::from_ppm(&[b"P6\n1 1\n255\n".as_slice(), &[n, 0, 0]].concat()).unwrap()
        };
        let mut n = 0u8;
        let start = Instant::now();
        let deadline = start + Duration::from_millis(400);
        let moving = settle_until(
            || {
                sleep(Duration::from_millis(150));
                n = n.wrapping_add(1);
                Ok(frame(n))
            },
            deadline,
            Duration::from_millis(10),
        )
        .unwrap();
        let took = start.elapsed();
        assert!(!moving.still, "jamais immobile");
        assert!(took < Duration::from_millis(400 + 150 + 50), "{took:?}");
        let still = settle_until(
            || Ok(frame(7)),
            Instant::now() + Duration::from_secs(5),
            Duration::from_millis(10),
        )
        .unwrap();
        assert!(still.still);
    }

    #[test]
    fn a_long_mouse_move_is_cut_into_steps_that_sum_to_it() {
        assert_eq!(mouse_steps(50, -30), [(50, -30)]);
        assert_eq!(mouse_steps(0, 0), []);
        let steps = mouse_steps(-710, 120);
        assert_eq!(steps.len(), 8);
        assert!(steps.iter().all(|(x, y)| x.abs() <= 100 && y.abs() <= 100));
        let sum = steps.iter().fold((0, 0), |a, s| (a.0 + s.0, a.1 + s.1));
        assert_eq!(sum, (-710, 120));
    }

    #[test]
    fn the_rig_sets_the_mode_the_memory_and_the_controller() {
        let rig = Rig {
            width: 2560,
            height: 1600,
            memory_mib: 256,
            kvm: false,
            invariant: true,
            i8042: false,
            safe: false,
            usb: true,
            nvme: true,
            foreign: true,
            net: Some(NetPorts {
                echo: 40007,
                https: [40443, 40444, 40445, 40446],
            }),
            gpu: Gpu::Plain,
            decoy: true,
            rdrand: true,
            https_failure: None,
        };
        let a = joined(&rig, Mode::Driven);
        let relay = relay_program();
        let ordinary = joined(&Rig::DEFAULT, Mode::Driven);
        assert!(!ordinary.contains("xhci") && !ordinary.contains("nvme"));
        assert!(!ordinary.contains("rocker"));
        assert!(a.contains("-device rocker,name=leurre"), "{a}");
        assert!(ordinary.contains("-nic none") && !ordinary.contains("netdev"));
        assert!(!ordinary.contains("virtio-gpu") && !ordinary.contains("-vnc"));
        assert!(!a.contains("-nic none"), "{a}");
        for part in [
            "-machine q35,i8042=off",
            "-device qemu-xhci,id=xhci -device usb-kbd,bus=xhci.0 -device usb-mouse,bus=xhci.0",
            "-m 256M",
            "VGA,xres=2560,yres=1600,vgamem_mb=16",
            "-drive if=none,id=disque,format=raw,file=/d/disque.img -device nvme,serial=SERIE-DISQUE-ESSAI,drive=disque",
            "-smbios type=1,serial=SERIE-MACHINE-ESSAI",
            format!(
                "-netdev user,id=net0,guestfwd=tcp:10.0.2.100:7-tcp:127.0.0.1:40007,\
                 guestfwd=tcp:10.0.2.100:443-cmd:{relay} relais 40443,\
                 guestfwd=tcp:10.0.2.100:444-cmd:{relay} relais 40444,\
                 guestfwd=tcp:10.0.2.100:445-cmd:{relay} relais 40445,\
                 guestfwd=tcp:10.0.2.100:446-cmd:{relay} relais 40446"
            )
            .as_str(),
            "-rtc base=utc",
            "-device virtio-net-pci,disable-legacy=on,netdev=net0,romfile=,mac=52:54:00:12:34:56",
            "-device virtio-gpu-pci,id=gpu0,xres=2560,yres=1600 -vnc unix:/d/vnc.sock,display=gpu0",
        ] {
            assert!(a.contains(part), "{part} absent de {a}");
        }
        assert_eq!(
            rig.label(),
            "2560x1600-tcg-256M-sans-ps2-usb-nvme-etrangere-reseau-carte-leurre"
        );
        assert_eq!(Rig::DEFAULT.label(), "1360x768");
        let safe = Rig {
            width: 800,
            height: 600,
            safe: true,
            ..Rig::DEFAULT
        };
        assert_eq!(
            (safe.video_mib(), safe.label()),
            (16, "800x600-sur".to_string())
        );
        let small = Rig {
            width: 832,
            height: 624,
            ..Rig::DEFAULT
        };
        assert_eq!(small.video_mib(), 2);
        let wide = Rig {
            width: 3840,
            height: 2160,
            ..Rig::DEFAULT
        };
        assert_eq!(wide.video_mib(), 32);
    }
}
