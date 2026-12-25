//! Scénarios : Silex démarré sous QEMU, piloté par le moniteur, jugé sur
//! le journal du noyau et sur des captures d'écran. Chaque scénario laisse
//! ses captures dans `target/silex/scenarios/<nom>/`.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::Duration;

use crate::build;
use crate::discret;
use crate::disque::{self, Spare};
use crate::echo::EchoServer;
use crate::https::{BODY_PREFIX, HttpsServers, Judge};
use crate::image;
use crate::picture::Picture;
use crate::qemu::{DISK_IMAGE, GPU_DEVICE, Machine, NetPorts, Rig, vnc_socket};
use crate::vnc::{Shape, Vnc};

/// Délai du démarrage jusqu'à la première image du bureau : sans KVM,
/// tout est émulé.
fn boot_timeout(rig: &Rig) -> Duration {
    Duration::from_secs(if rig.kvm { 90 } else { 300 })
}

/// Un scénario.
struct Scenario {
    name: &'static str,
    /// Machine avec un contrôleur i8042.
    i8042: bool,
    /// Mode d'écran imposé ; `None` : joué dans chaque mode demandé.
    mode: Option<(u32, u32)>,
    /// Image d'essai dont le pilote PS/2 meurt à la première touche F12.
    death: bool,
    /// Machine du mode sûr (voir [`Rig::safe`]).
    safe: bool,
    /// Machine à contrôleur xHCI, clavier et souris USB.
    usb: bool,
    /// Machine à disque NVMe (table GPT, partition ext4, partition
    /// d'essai telle que `Spare` la dit). Après le scénario, rien n'a
    /// changé hors de la partition d'essai ; une partition étrangère n'a
    /// pas changé non plus ; un volume d'Ardoise y est sain.
    disk: Option<Spare>,
    /// Machine à carte réseau virtio, sur le réseau de l'émulateur ; un
    /// serveur d'écho tourne sur l'hôte le temps du scénario, et doit avoir
    /// reçu les octets de la sonde (`silex_reseau::payload`) quand l'image
    /// d'essai la porte (`death`) ; sans elle, `reseau` prend seulement
    /// son bail.
    net: bool,
    /// Machine à carte graphique virtio-gpu de la définition du mode,
    /// montrée à un client VNC (voir [`Rig::gpu`]).
    gpu: bool,
    /// Machine au leurre réseau « autre » (voir [`Rig::decoy`]).
    decoy: bool,
    /// Le processeur annonce `rdrand` (voir [`Rig::rdrand`]).
    rdrand: bool,
    /// L'`ardoised` de la partition s'arrête après cette étape de
    /// l'activation (voir [`build::CUT_STEPS`]) ; `None` : celui de version.
    cut: Option<&'static str>,
    /// La liste de révocation de l'image d'essai (voir [`build::TestCrl`]).
    crl: build::TestCrl,
    /// L'image d'essai porte les fichiers Intel d'essai de Quartz
    /// (micrologiciel et PNVM faits par son script, rien d'Intel).
    intel: bool,
    /// Premier démarrage.
    play: Play,
    /// Démarrages suivants, sur le même disque.
    then: &'static [Play],
    /// Ce que le disque doit porter à la fin (avant, après).
    verify: Option<Verify>,
}

/// Un démarrage d'un scénario.
type Play = fn(&mut Machine, &Path, &Rig) -> io::Result<()>;
/// Un jugement du disque après le scénario (avant, après).
type Verify = fn(&[u8], &[u8]) -> io::Result<()>;

/// Les scénarios.
const SCENARIOS: [Scenario; 60] = [
    Scenario {
        name: "bureau",
        i8042: true,
        mode: None,
        death: false,
        safe: false,
        usb: false,
        disk: None,
        net: false,
        gpu: false,
        decoy: false,
        rdrand: true,
        cut: None,
        crl: build::TestCrl::Revoking,
        intel: false,
        play: desktop,
        then: &[],
        verify: None,
    },
    Scenario {
        name: "clavier",
        i8042: true,
        mode: None,
        death: false,
        safe: false,
        usb: false,
        disk: None,
        net: false,
        gpu: false,
        decoy: false,
        rdrand: true,
        cut: None,
        crl: build::TestCrl::Revoking,
        intel: false,
        play: keyboard,
        then: &[],
        verify: None,
    },
    Scenario {
        name: "clavier-seul",
        i8042: true,
        mode: None,
        death: false,
        safe: false,
        usb: false,
        disk: None,
        net: false,
        gpu: false,
        decoy: false,
        rdrand: true,
        cut: None,
        crl: build::TestCrl::Revoking,
        intel: false,
        play: keyboard_only,
        then: &[],
        verify: None,
    },
    Scenario {
        name: "souris",
        i8042: true,
        mode: None,
        death: false,
        safe: false,
        usb: false,
        disk: None,
        net: false,
        gpu: false,
        decoy: false,
        rdrand: true,
        cut: None,
        crl: build::TestCrl::Revoking,
        intel: false,
        play: mouse,
        then: &[],
        verify: None,
    },
    Scenario {
        name: "arret",
        i8042: true,
        mode: Some((Rig::DEFAULT.width, Rig::DEFAULT.height)),
        death: false,
        safe: false,
        usb: false,
        disk: None,
        net: false,
        gpu: false,
        decoy: false,
        rdrand: true,
        cut: None,
        crl: build::TestCrl::Revoking,
        intel: false,
        play: power_off,
        then: &[],
        verify: None,
    },
    Scenario {
        name: "sans-ps2",
        i8042: false,
        mode: None,
        death: false,
        safe: false,
        usb: false,
        disk: None,
        net: false,
        gpu: false,
        decoy: false,
        rdrand: true,
        cut: None,
        crl: build::TestCrl::Revoking,
        intel: false,
        play: no_controller,
        then: &[],
        verify: None,
    },
    Scenario {
        name: "usb",
        i8042: false,
        mode: None,
        death: false,
        safe: false,
        usb: true,
        disk: None,
        net: false,
        gpu: false,
        decoy: false,
        rdrand: true,
        cut: None,
        crl: build::TestCrl::Revoking,
        intel: false,
        play: usb_mouse,
        then: &[],
        verify: None,
    },
    Scenario {
        name: "usb-clavier",
        i8042: false,
        mode: None,
        death: false,
        safe: false,
        usb: true,
        disk: None,
        net: false,
        gpu: false,
        decoy: false,
        rdrand: true,
        cut: None,
        crl: build::TestCrl::Revoking,
        intel: false,
        play: usb_keyboard,
        then: &[],
        verify: None,
    },
    Scenario {
        name: "fichiers",
        i8042: true,
        mode: None,
        death: false,
        safe: false,
        usb: false,
        disk: None,
        net: false,
        gpu: false,
        decoy: false,
        rdrand: true,
        cut: None,
        crl: build::TestCrl::Revoking,
        intel: false,
        play: files,
        then: &[],
        verify: None,
    },
    Scenario {
        name: "disque",
        i8042: true,
        mode: None,
        death: false,
        safe: false,
        usb: false,
        disk: Some(Spare::Wiped),
        net: false,
        gpu: false,
        decoy: false,
        rdrand: true,
        cut: None,
        crl: build::TestCrl::Revoking,
        intel: false,
        play: disk_read,
        then: &[],
        verify: None,
    },
    Scenario {
        name: "notes",
        i8042: true,
        mode: None,
        death: false,
        safe: false,
        usb: false,
        disk: None,
        net: false,
        gpu: false,
        decoy: false,
        rdrand: true,
        cut: None,
        crl: build::TestCrl::Revoking,
        intel: false,
        play: notes,
        then: &[],
        verify: None,
    },
    Scenario {
        name: "notes-question",
        i8042: true,
        mode: None,
        death: false,
        safe: false,
        usb: false,
        disk: None,
        net: false,
        gpu: false,
        decoy: false,
        rdrand: true,
        cut: None,
        crl: build::TestCrl::Revoking,
        intel: false,
        play: notes_question,
        then: &[],
        verify: None,
    },
    Scenario {
        name: "notes-plein",
        i8042: true,
        mode: Some((Rig::DEFAULT.width, Rig::DEFAULT.height)),
        death: true,
        safe: false,
        usb: false,
        disk: None,
        net: false,
        gpu: false,
        decoy: false,
        rdrand: true,
        cut: None,
        crl: build::TestCrl::Revoking,
        intel: false,
        play: notes_full,
        then: &[],
        verify: None,
    },
    Scenario {
        name: "copie-quota",
        i8042: true,
        mode: None,
        death: true,
        safe: false,
        usb: false,
        disk: None,
        net: false,
        gpu: false,
        decoy: false,
        rdrand: true,
        cut: None,
        crl: build::TestCrl::Revoking,
        intel: false,
        play: copy_quota,
        then: &[],
        verify: None,
    },
    Scenario {
        name: "materiel",
        i8042: true,
        mode: None,
        death: false,
        safe: false,
        usb: false,
        disk: None,
        net: false,
        gpu: false,
        decoy: false,
        rdrand: true,
        cut: None,
        crl: build::TestCrl::Revoking,
        intel: false,
        play: hardware,
        then: &[],
        verify: None,
    },
    Scenario {
        name: "materiel-complet",
        i8042: false,
        mode: None,
        death: false,
        safe: false,
        usb: true,
        disk: Some(Spare::Wiped),
        net: false,
        gpu: false,
        decoy: false,
        rdrand: true,
        cut: None,
        crl: build::TestCrl::Revoking,
        intel: false,
        play: hardware_filled,
        then: &[],
        verify: None,
    },
    Scenario {
        name: "fichiers-mort",
        i8042: true,
        mode: Some((Rig::DEFAULT.width, Rig::DEFAULT.height)),
        death: true,
        safe: false,
        usb: false,
        disk: None,
        net: false,
        gpu: false,
        decoy: false,
        rdrand: true,
        cut: None,
        crl: build::TestCrl::Revoking,
        intel: false,
        play: files_death,
        then: &[],
        verify: None,
    },
    Scenario {
        name: "grand-ecran",
        i8042: true,
        mode: Some(LARGE_SCREEN),
        death: false,
        safe: false,
        usb: false,
        disk: None,
        net: false,
        gpu: false,
        decoy: false,
        rdrand: true,
        cut: None,
        crl: build::TestCrl::Revoking,
        intel: false,
        play: large_screen,
        then: &[],
        verify: None,
    },
    Scenario {
        name: "mode-sur",
        i8042: true,
        mode: Some(FIRMWARE_MODE),
        death: false,
        safe: true,
        usb: false,
        disk: None,
        net: false,
        gpu: false,
        decoy: false,
        rdrand: true,
        cut: None,
        crl: build::TestCrl::Revoking,
        intel: false,
        play: safe_mode,
        then: &[],
        verify: None,
    },
    Scenario {
        name: "diagnostic",
        i8042: true,
        mode: Some((Rig::DEFAULT.width, Rig::DEFAULT.height)),
        death: false,
        safe: false,
        usb: false,
        disk: None,
        net: false,
        gpu: false,
        decoy: false,
        rdrand: true,
        cut: None,
        crl: build::TestCrl::Revoking,
        intel: false,
        play: diagnostic,
        then: &[],
        verify: None,
    },
    Scenario {
        name: "mode-choisi",
        i8042: true,
        mode: Some((Rig::DEFAULT.width, Rig::DEFAULT.height)),
        death: false,
        safe: false,
        usb: false,
        disk: None,
        net: false,
        gpu: false,
        decoy: false,
        rdrand: true,
        cut: None,
        crl: build::TestCrl::Revoking,
        intel: false,
        play: chosen_mode,
        then: &[],
        verify: None,
    },
    Scenario {
        name: "mort",
        i8042: true,
        mode: Some((Rig::DEFAULT.width, Rig::DEFAULT.height)),
        death: true,
        safe: false,
        usb: false,
        disk: None,
        net: false,
        gpu: false,
        decoy: false,
        rdrand: true,
        cut: None,
        crl: build::TestCrl::Revoking,
        intel: false,
        play: driver_death,
        then: &[],
        verify: None,
    },
    Scenario {
        name: "fichiers-gardes",
        i8042: true,
        mode: None,
        death: false,
        safe: false,
        usb: false,
        disk: Some(Spare::Wiped),
        net: false,
        gpu: false,
        decoy: false,
        rdrand: true,
        cut: None,
        crl: build::TestCrl::Revoking,
        intel: false,
        play: kept_written,
        then: &[kept_read],
        verify: Some(kept_on_disk),
    },
    Scenario {
        name: "coupure",
        i8042: true,
        mode: None,
        death: false,
        safe: false,
        usb: false,
        disk: Some(Spare::Wiped),
        net: false,
        gpu: false,
        decoy: false,
        rdrand: true,
        cut: None,
        crl: build::TestCrl::Revoking,
        intel: false,
        play: cut_written,
        then: &[cut_read],
        verify: Some(cut_on_disk),
    },
    Scenario {
        name: "partition-etrangere",
        i8042: true,
        mode: None,
        death: false,
        safe: false,
        usb: false,
        disk: Some(Spare::Foreign),
        net: false,
        gpu: false,
        decoy: false,
        rdrand: true,
        cut: None,
        crl: build::TestCrl::Revoking,
        intel: false,
        play: foreign_refused,
        then: &[],
        verify: None,
    },
    Scenario {
        name: "reseau",
        i8042: true,
        mode: None,
        death: true,
        safe: false,
        usb: false,
        disk: None,
        net: true,
        gpu: false,
        decoy: false,
        rdrand: true,
        cut: None,
        crl: build::TestCrl::Revoking,
        intel: false,
        play: network,
        then: &[],
        verify: None,
    },
    Scenario {
        name: "reseau-repos",
        i8042: true,
        mode: None,
        death: true,
        safe: false,
        usb: false,
        disk: None,
        net: true,
        gpu: false,
        decoy: false,
        rdrand: true,
        cut: None,
        crl: build::TestCrl::Revoking,
        intel: false,
        play: network_at_rest,
        then: &[],
        verify: None,
    },
    Scenario {
        name: "reglages",
        i8042: true,
        mode: None,
        death: false,
        safe: false,
        usb: false,
        disk: Some(Spare::Wiped),
        net: false,
        gpu: false,
        decoy: false,
        rdrand: true,
        cut: None,
        crl: build::TestCrl::Revoking,
        intel: false,
        play: settings_written,
        then: &[settings_read],
        verify: Some(settings_on_disk),
    },
    Scenario {
        name: "prive",
        i8042: true,
        mode: None,
        death: true,
        safe: false,
        usb: false,
        disk: Some(Spare::Legacy),
        net: false,
        gpu: false,
        decoy: false,
        rdrand: true,
        cut: None,
        crl: build::TestCrl::Revoking,
        intel: false,
        play: private_refused,
        then: &[],
        verify: Some(private_on_disk),
    },
    Scenario {
        name: "carte",
        i8042: true,
        mode: None,
        death: false,
        safe: false,
        usb: false,
        disk: None,
        net: false,
        gpu: true,
        decoy: false,
        rdrand: true,
        cut: None,
        crl: build::TestCrl::Revoking,
        intel: false,
        play: card,
        then: &[],
        verify: None,
    },
    Scenario {
        name: "carte-curseur",
        i8042: true,
        mode: Some((Rig::DEFAULT.width, Rig::DEFAULT.height)),
        death: false,
        safe: false,
        usb: false,
        disk: None,
        net: false,
        gpu: true,
        decoy: false,
        rdrand: true,
        cut: None,
        crl: build::TestCrl::Revoking,
        intel: false,
        play: card_cursor,
        then: &[],
        verify: None,
    },
    Scenario {
        name: "carte-taille",
        i8042: true,
        mode: Some((Rig::DEFAULT.width, Rig::DEFAULT.height)),
        death: false,
        safe: false,
        usb: false,
        disk: None,
        net: false,
        gpu: true,
        decoy: false,
        rdrand: true,
        cut: None,
        crl: build::TestCrl::Revoking,
        intel: false,
        play: card_size,
        then: &[],
        verify: None,
    },
    Scenario {
        name: "carte-mort",
        i8042: true,
        mode: Some((Rig::DEFAULT.width, Rig::DEFAULT.height)),
        death: true,
        safe: false,
        usb: false,
        disk: None,
        net: false,
        gpu: true,
        decoy: false,
        rdrand: true,
        cut: None,
        crl: build::TestCrl::Revoking,
        intel: false,
        play: card_death,
        then: &[],
        verify: None,
    },
    Scenario {
        name: "shell",
        i8042: true,
        mode: None,
        death: false,
        safe: false,
        usb: false,
        disk: Some(Spare::Wiped),
        net: false,
        gpu: false,
        decoy: false,
        rdrand: true,
        cut: None,
        crl: build::TestCrl::Revoking,
        intel: false,
        play: shell,
        then: &[],
        verify: Some(kept_on_disk),
    },
    Scenario {
        name: "terminal-journal",
        i8042: true,
        mode: None,
        death: true,
        safe: false,
        usb: false,
        disk: None,
        net: false,
        gpu: false,
        decoy: false,
        rdrand: true,
        cut: None,
        crl: build::TestCrl::Revoking,
        intel: false,
        play: terminal_journal,
        then: &[],
        verify: None,
    },
    Scenario {
        name: "moniteur",
        i8042: true,
        mode: None,
        death: false,
        safe: false,
        usb: false,
        disk: None,
        net: false,
        gpu: false,
        decoy: false,
        rdrand: true,
        cut: None,
        crl: build::TestCrl::Revoking,
        intel: false,
        play: monitor,
        then: &[],
        verify: None,
    },
    Scenario {
        name: "revocation",
        i8042: true,
        mode: None,
        death: true,
        safe: false,
        usb: false,
        disk: None,
        net: true,
        gpu: false,
        decoy: false,
        rdrand: true,
        cut: None,
        crl: build::TestCrl::Revoking,
        intel: false,
        play: revocation,
        then: &[],
        verify: None,
    },
    Scenario {
        name: "revocation-tronquee",
        i8042: true,
        mode: None,
        death: true,
        safe: false,
        usb: false,
        disk: None,
        net: true,
        gpu: false,
        decoy: false,
        rdrand: true,
        cut: None,
        crl: build::TestCrl::Truncated,
        intel: false,
        play: revocation_truncated,
        then: &[],
        verify: None,
    },
    Scenario {
        name: "revocation-absente",
        i8042: true,
        mode: None,
        death: true,
        safe: false,
        usb: false,
        disk: None,
        net: false,
        gpu: false,
        decoy: false,
        rdrand: true,
        cut: None,
        crl: build::TestCrl::Absent,
        intel: false,
        play: revocation_absent,
        then: &[],
        verify: None,
    },
    Scenario {
        name: "revocation-grande",
        i8042: true,
        mode: None,
        death: true,
        safe: false,
        usb: false,
        disk: None,
        net: true,
        gpu: false,
        decoy: false,
        rdrand: true,
        cut: None,
        crl: build::TestCrl::Large,
        intel: false,
        play: revocation_large,
        then: &[],
        verify: None,
    },
    Scenario {
        name: "revocation-trop-grande",
        i8042: true,
        mode: None,
        death: true,
        safe: false,
        usb: false,
        disk: None,
        net: true,
        gpu: false,
        decoy: false,
        rdrand: true,
        cut: None,
        crl: build::TestCrl::TooLarge,
        intel: false,
        play: revocation_too_large,
        then: &[],
        verify: None,
    },
    Scenario {
        name: "revocation-etrangere",
        i8042: true,
        mode: None,
        death: true,
        safe: false,
        usb: false,
        disk: None,
        net: true,
        gpu: false,
        decoy: false,
        rdrand: true,
        cut: None,
        crl: build::TestCrl::Stranger,
        intel: false,
        play: revocation_stranger,
        then: &[],
        verify: None,
    },
    Scenario {
        name: "puces",
        i8042: true,
        mode: None,
        death: false,
        safe: false,
        usb: false,
        disk: None,
        net: false,
        gpu: false,
        decoy: true,
        rdrand: true,
        cut: None,
        crl: build::TestCrl::Revoking,
        intel: false,
        play: chip_rights,
        then: &[],
        verify: None,
    },
    Scenario {
        name: "wifi-intel-absente",
        i8042: true,
        mode: None,
        death: false,
        safe: false,
        usb: false,
        disk: None,
        net: false,
        gpu: false,
        decoy: false,
        rdrand: true,
        cut: None,
        crl: build::TestCrl::Revoking,
        intel: false,
        play: intel_absent,
        then: &[],
        verify: None,
    },
    Scenario {
        name: "wifi-intel-essai",
        i8042: true,
        mode: None,
        death: true,
        safe: false,
        usb: false,
        disk: None,
        net: false,
        gpu: false,
        decoy: false,
        rdrand: true,
        cut: None,
        crl: build::TestCrl::Revoking,
        intel: true,
        play: intel_test_files,
        then: &[],
        verify: None,
    },
    Scenario {
        name: "cles-illisibles",
        i8042: true,
        mode: None,
        death: true,
        safe: false,
        usb: false,
        disk: Some(Spare::Unreadable),
        net: false,
        gpu: false,
        decoy: false,
        rdrand: true,
        cut: None,
        crl: build::TestCrl::Revoking,
        intel: false,
        play: keys_unreadable,
        then: &[],
        verify: None,
    },
    Scenario {
        name: "chiffre",
        i8042: true,
        mode: None,
        death: false,
        safe: false,
        usb: false,
        disk: Some(Spare::Wiped),
        net: false,
        gpu: false,
        decoy: false,
        rdrand: true,
        cut: None,
        crl: build::TestCrl::Revoking,
        intel: false,
        play: encrypt_activate,
        then: &[encrypt_unlock, encrypt_relocked],
        verify: Some(activated_on_disk),
    },
    Scenario {
        name: "chiffre-ancien-clair",
        i8042: true,
        mode: None,
        death: false,
        safe: false,
        usb: false,
        disk: Some(Spare::Legacy),
        net: false,
        gpu: false,
        decoy: false,
        rdrand: true,
        cut: None,
        crl: build::TestCrl::Revoking,
        intel: false,
        play: encrypt_old_clear,
        then: &[],
        verify: Some(old_clear_on_disk),
    },
    Scenario {
        name: "chiffre-sans-alea",
        i8042: true,
        mode: None,
        death: false,
        safe: false,
        usb: false,
        disk: Some(Spare::Wiped),
        net: false,
        gpu: false,
        decoy: false,
        rdrand: false,
        cut: None,
        crl: build::TestCrl::Revoking,
        intel: false,
        play: encrypt_without_random,
        then: &[],
        verify: Some(kept_on_disk),
    },
    Scenario {
        name: "chiffre-coupure-alea",
        i8042: true,
        mode: None,
        death: false,
        safe: false,
        usb: false,
        disk: Some(Spare::Wiped),
        net: false,
        gpu: false,
        decoy: false,
        rdrand: true,
        cut: Some("alea"),
        crl: build::TestCrl::Revoking,
        intel: false,
        play: cut_activation_prepare,
        then: &[cut_activation, cut_after_drawn],
        verify: Some(cut_drawn_on_disk),
    },
    Scenario {
        name: "chiffre-coupure-superblocs",
        i8042: true,
        mode: None,
        death: false,
        safe: false,
        usb: false,
        disk: Some(Spare::Wiped),
        net: false,
        gpu: false,
        decoy: false,
        rdrand: true,
        cut: Some("superblocs"),
        crl: build::TestCrl::Revoking,
        intel: false,
        play: cut_activation_prepare,
        then: &[cut_activation, cut_after_wiped],
        verify: Some(cut_clear_empty_on_disk),
    },
    Scenario {
        name: "chiffre-coupure-blocs",
        i8042: true,
        mode: None,
        death: false,
        safe: false,
        usb: false,
        disk: Some(Spare::Wiped),
        net: false,
        gpu: false,
        decoy: false,
        rdrand: true,
        cut: Some("blocs"),
        crl: build::TestCrl::Revoking,
        intel: false,
        play: cut_activation_prepare,
        then: &[cut_activation, cut_after_wiped],
        verify: Some(cut_clear_empty_on_disk),
    },
    Scenario {
        name: "chiffre-coupure-construit",
        i8042: true,
        mode: None,
        death: false,
        safe: false,
        usb: false,
        disk: Some(Spare::Wiped),
        net: false,
        gpu: false,
        decoy: false,
        rdrand: true,
        cut: Some("construit"),
        crl: build::TestCrl::Revoking,
        intel: false,
        play: cut_activation_prepare,
        then: &[cut_activation, cut_after_built],
        verify: Some(cut_clear_empty_on_disk),
    },
    Scenario {
        name: "chiffre-coupure-active",
        i8042: true,
        mode: None,
        death: false,
        safe: false,
        usb: false,
        disk: Some(Spare::Wiped),
        net: false,
        gpu: false,
        decoy: false,
        rdrand: true,
        cut: Some("active"),
        crl: build::TestCrl::Revoking,
        intel: false,
        play: cut_activation_prepare,
        then: &[cut_activation, cut_after_activated],
        verify: Some(cut_sealed_on_disk),
    },
    Scenario {
        name: "chiffre-ferme-sans-alea",
        i8042: true,
        mode: None,
        death: false,
        safe: false,
        usb: false,
        disk: Some(Spare::Encrypted),
        net: false,
        gpu: false,
        decoy: false,
        rdrand: false,
        cut: None,
        crl: build::TestCrl::Revoking,
        intel: false,
        play: locked_without_random,
        then: &[],
        verify: Some(locked_without_random_on_disk),
    },
    Scenario {
        name: "chiffre-coupe-sans-alea",
        i8042: true,
        mode: None,
        death: false,
        safe: false,
        usb: false,
        disk: Some(Spare::EncryptedNoHome),
        net: false,
        gpu: false,
        decoy: false,
        rdrand: false,
        cut: None,
        crl: build::TestCrl::Revoking,
        intel: false,
        play: cut_then_no_random,
        then: &[],
        verify: Some(locked_without_random_on_disk),
    },
    Scenario {
        name: "chiffre-secours",
        i8042: true,
        mode: None,
        death: false,
        safe: false,
        usb: false,
        disk: Some(Spare::Encrypted),
        net: false,
        gpu: false,
        decoy: false,
        rdrand: true,
        cut: None,
        crl: build::TestCrl::Revoking,
        intel: false,
        play: recovery_unlock,
        then: &[],
        verify: Some(recovery_on_disk),
    },
    Scenario {
        name: "chiffre-non-lie",
        i8042: true,
        mode: None,
        death: false,
        safe: false,
        usb: false,
        disk: Some(Spare::Unbound),
        net: false,
        gpu: false,
        decoy: false,
        rdrand: true,
        cut: None,
        crl: build::TestCrl::Revoking,
        intel: false,
        play: unbound_volume_said,
        then: &[],
        verify: None,
    },
    Scenario {
        name: "verrouiller",
        i8042: true,
        mode: None,
        death: false,
        safe: false,
        usb: false,
        disk: Some(Spare::Encrypted),
        net: true,
        gpu: false,
        decoy: false,
        rdrand: true,
        cut: None,
        crl: build::TestCrl::Revoking,
        intel: false,
        play: lock_on_demand,
        then: &[],
        verify: Some(recovery_on_disk),
    },
    Scenario {
        name: "wifi-journal",
        i8042: true,
        mode: None,
        death: false,
        safe: false,
        usb: false,
        disk: Some(Spare::Legacy),
        net: true,
        gpu: false,
        decoy: false,
        rdrand: true,
        cut: None,
        crl: build::TestCrl::Revoking,
        intel: false,
        play: saved_network_not_named,
        then: &[],
        verify: None,
    },
];

/// Mode que le micrologiciel prend sur la machine du mode sûr : celui du
/// seul portable essayé.
const FIRMWARE_MODE: (u32, u32) = (800, 600);

/// Échelle entière que le bureau de Jaspe déduit de la hauteur de l'écran
/// (`jaspe_bureau::scale_for` : un cran par 720 lignes, de 1 à 3).
fn scale(rig: &Rig) -> u32 {
    (rig.height / 720).clamp(1, 3)
}

/// Mode sûr : Échap dans le menu graphique du chargeur remet le mode du
/// micrologiciel ; Silex démarre dans ce mode, alors que la carte en offre
/// de plus grands.
fn safe_mode(machine: &mut Machine, dir: &Path, rig: &Rig) -> io::Result<()> {
    machine.wait_for(BEFORE_MENU, boot_timeout(rig))?;
    std::thread::sleep(MENU_PAUSE);
    machine.key("esc")?;
    std::thread::sleep(MENU_PAUSE);
    machine.key("ret")?;
    let shown = desktop_shown(machine, rig)?;
    save(dir, "bureau-mode-sur", &shown)?;
    let log = machine.log();
    let line = "firmware mode kept (text menu, safe mode)";
    check(log.contains(line), || {
        format!("« {line} » absent du journal")
    })?;
    let colors = shown.colors(64);
    check(colors >= 64, || {
        format!("l'écran n'a que {colors} couleurs : pas un bureau")
    })
}

/// Dernière ligne du chargeur avant son menu.
const BEFORE_MENU: &str = "dmesg:";
/// Invite de la pause du démarrage de diagnostic, après le rapport d'écran.
const SCREEN_REPORT: &str = "boot: screen report above; press a key to go on";
/// Délai accordé au chargeur entre deux touches de son menu.
const MENU_PAUSE: Duration = Duration::from_secs(1);

/// Entrée « Silex — diagnostic », la dernière du menu : le chargeur écrit ce
/// qu'il a vu de chaque sortie graphique et attend une touche, trente
/// secondes au plus ; la touche donnée, le bureau démarre comme d'ordinaire.
/// La capture de la pause est l'écran que la notice demande de photographier.
fn diagnostic(machine: &mut Machine, dir: &Path, rig: &Rig) -> io::Result<()> {
    machine.wait_for(BEFORE_MENU, boot_timeout(rig))?;
    std::thread::sleep(MENU_PAUSE);
    machine.key("down")?;
    std::thread::sleep(MENU_PAUSE);
    machine.key("ret")?;
    machine.wait_for(SCREEN_REPORT, boot_timeout(rig))?;
    let report = machine.settled()?;
    save(dir, "1-rapport-ecran", &report)?;
    let log = machine.log();
    // Tant que la touche n'est pas donnée, le chargeur ne lit pas le noyau.
    check(!log.contains("boot: reading "), || {
        "le chargeur n'a pas attendu de touche après le rapport d'écran".into()
    })?;
    // En diagnostic, le rapport porte sur toutes les sorties graphiques.
    for line in [
        "boot: diagnostic boot: ",
        "boot: gop: 2 handles, using #0",
        "boot: gop #0: ",
        "boot: gop #1: ",
        "boot: mode: asked ",
        "boot: menu: graphical",
    ] {
        check(log.contains(line), || {
            format!("« {line} » absent du journal")
        })?;
    }
    machine.key("spc")?;
    let shown = desktop_shown(machine, rig)?;
    save(dir, "2-bureau", &shown)?;
    let colors = shown.colors(64);
    check(colors >= 64, || {
        format!("l'écran n'a que {colors} couleurs : pas un bureau")
    })?;
    // Le noyau de diagnostic redémarre la machine dix secondes après le
    // repos : avec un bureau qui attend ses entrées, ce repos ne vient pas.
    std::thread::sleep(DIAGNOSTIC_REST);
    let later = machine.settled()?;
    let starts = machine.log().matches("init: started").count();
    check(starts == 1, || {
        format!("la machine a redémarré : {starts} démarrages au journal")
    })?;
    let colors = later.colors(64);
    check(colors >= 64, || {
        format!("après l'attente, l'écran n'a que {colors} couleurs : plus de bureau")
    })
}

/// Attente après le bureau du démarrage de diagnostic : plus que les dix
/// secondes au bout desquelles le noyau redémarrerait une machine au repos.
const DIAGNOSTIC_REST: Duration = Duration::from_secs(13);

/// Taille que la ligne `boot: screen:` du chargeur annonce.
fn announced_screen(log: &str) -> Option<(u32, u32)> {
    let line = log.lines().find_map(|l| l.strip_prefix("boot: screen: "))?;
    let (width, rest) = line.split_once('x')?;
    let (height, _) = rest.split_once(' ')?;
    Some((width.parse().ok()?, height.parse().ok()?))
}

/// Choix manuel du mode : flèche droite dans le menu graphique du chargeur
/// pose un autre mode d'écran, Entrée démarre Silex dedans ; le bureau
/// couvre ce mode, qui n'est pas celui que le chargeur avait retenu.
fn chosen_mode(machine: &mut Machine, dir: &Path, rig: &Rig) -> io::Result<()> {
    machine.wait_for(BEFORE_MENU, boot_timeout(rig))?;
    std::thread::sleep(MENU_PAUSE);
    machine.key("right")?;
    std::thread::sleep(MENU_PAUSE);
    let menu = machine.settled()?;
    save(dir, "1-menu-autre-mode", &menu)?;
    machine.key("ret")?;
    machine.wait_for("bureau: first frame", boot_timeout(rig))?;
    let log = machine.log();
    let line = "mode chosen by hand in the menu";
    check(log.contains(line), || {
        format!("« {line} » absent du journal")
    })?;
    let chosen =
        announced_screen(&log).ok_or_else(|| refuse("ligne « boot: screen: » illisible".into()))?;
    check(chosen != (rig.width, rig.height), || {
        format!("le mode est resté {} × {}", rig.width, rig.height)
    })?;
    check((menu.width, menu.height) == chosen, || {
        format!(
            "menu de {} × {} alors que le mode choisi est {} × {}",
            menu.width, menu.height, chosen.0, chosen.1
        )
    })?;
    let rig = &Rig {
        width: chosen.0,
        height: chosen.1,
        ..*rig
    };
    let shown = desktop_shown(machine, rig)?;
    save(dir, "2-bureau", &shown)?;
    let colors = shown.colors(64);
    check(colors >= 64, || {
        format!("l'écran n'a que {colors} couleurs : pas un bureau")
    })
}

/// Le plus grand écran que le bureau couvre en entier ; son image dépasse
/// 16 Mio. Depuis Galet 0.8.0 le chargeur prend jusqu'à 3840 × 2400.
const LARGE_SCREEN: (u32, u32) = (3840, 2160);
/// Fond d'attente du processus `bureau`, avant la première image.
const BACKDROP: u32 = 0x0016_181D;

/// Hauteur et fond du bandeau d'état (`silex_pilotes::notice`).
const BAND_HEIGHT: u32 = 28;
const BAND_BACKGROUND: u32 = 0x00F2_C14E;
/// Délai accordé au bureau, de l'écran projeté à sa première image, quand
/// le contrôleur PS/2 ne répond pas.
const SILENT_CONTROLLER_TIMEOUT: Duration = Duration::from_secs(25);

/// Part, en millièmes, des points des dernières lignes de l'écran qui ont
/// la couleur de fond du bandeau.
fn band_share(picture: &Picture) -> u64 {
    let top = picture.height.saturating_sub(BAND_HEIGHT);
    let mut same = 0u64;
    for y in top..picture.height {
        for x in 0..picture.width {
            same += u64::from(picture.pixel(x, y) & 0x00FF_FFFF == BAND_BACKGROUND);
        }
    }
    same * 1000 / (u64::from(picture.width) * u64::from(BAND_HEIGHT)).max(1)
}

fn refuse(why: String) -> io::Error {
    io::Error::other(why)
}

fn check(ok: bool, why: impl FnOnce() -> String) -> io::Result<()> {
    if ok { Ok(()) } else { Err(refuse(why())) }
}

/// Écrit `picture` en PNG dans le dossier du scénario.
fn save(dir: &Path, name: &str, picture: &Picture) -> io::Result<()> {
    fs::write(dir.join(format!("{name}.png")), picture.to_png())
}

/// Une panique est-elle dite dans le journal ? Le démarrage de diagnostic
/// annonce ce qu'il ferait « after a panic » : ces lignes n'en sont pas une.
fn panicked(log: &str) -> bool {
    log.lines()
        .any(|line| line.contains("panic") && !line.contains("at once after a panic"))
}

/// Un échec que la machine n'explique pas est-il dit dans le journal ?
/// Sans contrôleur i8042, le pilote PS/2 annonce le sien : seul celui du
/// bureau compte. Les refus du disque attendus ne comptent pas.
fn failed(log: &str, rig: &Rig) -> bool {
    log.lines().any(|line| {
        line.contains("FAILED")
            && (rig.i8042 || line.contains("bureau: FAILED"))
            && !expected(line, rig)
    })
}

/// Lignes d'échec du journal, hors les refus du disque attendus.
fn failures(log: &str, rig: &Rig) -> usize {
    log.lines()
        .filter(|line| line.contains("FAILED") && !expected(line, rig))
        .count()
}

/// Un refus attendu : sans disque NVMe, `ext4d` n'a pas de disque et le
/// relais d'écriture n'accorde aucune partition au service de fichiers ;
/// avec une partition d'essai étrangère, ce service la refuse.
fn expected(line: &str, rig: &Rig) -> bool {
    (!rig.nvme && (line.contains(NO_DISK) || line.contains(NO_PARTITION)))
        || (rig.foreign && line.contains(FOREIGN))
        || (!rig.rdrand && line.contains(NO_ENTROPY_ACCOUNT))
        || rig
            .https_failure
            .is_some_and(|failure| line.contains(failure))
}

/// Sans `rdrand`, Ardoise (0.21.4) refuse le compte d'un client dont le
/// dossier chiffré est à faire (statut 23, `NoEntropy`) : refus attendu.
const NO_ENTROPY_ACCOUNT: &str = "not applied, FAILED status 23, its clients get no access to data";

/// Ce qu'écrit `ext4d` sur une machine sans disque NVMe.
const NO_DISK: &str = "ext4: FAILED no disk";
/// Ce qu'écrit le service de fichiers quand le relais n'accorde rien.
const NO_PARTITION: &str = "fs: FAILED no partition granted, nothing written";
/// Ce qu'il écrit devant la partition d'un autre.
const FOREIGN: &str = "fs: FAILED foreign partition refused, nothing written";
/// Le volume en mémoire sert le bureau.
const MEMORY_SERVING: &str =
    "memoire: serving 4 clients of the table, private folders under prive/";
/// Le service de la partition d'essai sert les clients de sa table.
const TABLE_SERVING: &str = "fs: serving 4 clients of the table, private folders under prive/";
/// Le service de fichiers a formaté la partition d'essai vierge.
const FORMATTED: &str = "fs: blank partition formatted, generation ";
/// Le bureau a pris le volume en mémoire.
const IN_MEMORY: &str = "bureau: files in memory, nothing survives a restart";
/// Le bureau a pris le volume de la partition d'essai.
const ON_PARTITION: &str = "bureau: files on the test partition, kept across restarts";

/// Attend la première image du bureau, puis l'écran au repos. Refuse si le
/// bureau a annoncé un échec.
pub fn desktop_shown(machine: &mut Machine, rig: &Rig) -> io::Result<Picture> {
    let shown = desktop_with_dialog(machine, rig)?;
    // Une partition en clair : Jaspe ouvre devant le bureau le dialogue qui
    // propose de la protéger ; Échap (« Plus tard ») le ferme, rien n'est
    // chiffré. Les scénarios qui ne parlent pas des clés partent de là.
    if !machine.log().contains(KEYS_CLEAR) {
        return Ok(shown);
    }
    machine.key("esc")?;
    let later = changed_from(machine, &shown)?;
    check(later != shown, || {
        "Échap n'a pas fermé le dialogue de déverrouillage".to_string()
    })?;
    Ok(later)
}

/// Le bureau, dialogue de déverrouillage compris s'il s'est ouvert : la
/// première image, de la taille du mode, sans échec au journal.
fn desktop_with_dialog(machine: &mut Machine, rig: &Rig) -> io::Result<Picture> {
    machine.wait_for("bureau: first frame", boot_timeout(rig))?;
    let picture = machine.settled()?;
    check(
        (picture.width, picture.height) == (rig.width, rig.height),
        || {
            format!(
                "écran de {} × {} au lieu de {} × {}",
                picture.width, picture.height, rig.width, rig.height
            )
        },
    )?;
    // Sans contrôleur, le pilote PS/2 annonce son échec : c'est attendu ;
    // seul celui du bureau compte.
    let log = machine.log();
    check(!failed(&log, rig) && !panicked(&log), || {
        format!("échec annoncé dans le journal :\n{log}")
    })?;
    Ok(picture)
}

/// Palier a : le bureau est dessiné dans le tampon d'écran.
fn desktop(machine: &mut Machine, dir: &Path, rig: &Rig) -> io::Result<()> {
    let shown = desktop_shown(machine, rig)?;
    save(dir, "bureau", &shown)?;
    // Sans carte réseau virtio, le pilote et le gestionnaire de réseau le
    // disent, et ce dernier finit sans être relancé.
    machine.wait_for("init: reseau ended", network_timeout(rig))?;
    let log = machine.log();
    // Sans carte graphique virtio-gpu, le pilote le dit et reste en vie ;
    // le bureau reste sur le tampon du micrologiciel, comme avant.
    check(!log.contains(ON_CARD), || {
        "le bureau dit composer sur une carte absente".to_string()
    })?;
    // Le micrologiciel du Wi-Fi n'est lu que par son entrée (Quartz
    // 0.34.0) : le pilote en dit la longueur exacte, ou dit qu'il n'y en a
    // pas dans l'image ; sans carte, il le dit aussi. L'inventaire tient son
    // droit de lister, sinon il se tait sur les fonctions PCI.
    // Les scénarios ne portent aucun micrologiciel (0.48.0 : seulement par
    // option, image livrée).
    let firmware = "wifi: no firmware in the boot image".to_string();
    for line in [
        "net: no virtio-net card, serving none",
        NO_NETWORK_CARD,
        NO_GPU_CARD,
        firmware.as_str(),
        "wifi: no wireless card, serving none",
    ] {
        check(log.contains(line), || {
            format!("« {line} » absent du journal")
        })?;
    }
    check(!log.contains("inventory: no registry capability"), || {
        "l'inventaire n'a pas reçu le droit de lister".to_string()
    })?;
    // Le chargeur dit ce qu'il a vu de l'écran et ce qu'il en a fait.
    for line in [
        "boot: gop: ",
        "boot: mode: asked ",
        "boot: menu: graphical",
        "screen: handed to a service",
        "bureau: screen mapped",
    ] {
        check(log.contains(line), || {
            format!("« {line} » absent du journal")
        })?;
    }
    let colors = shown.colors(64);
    check(colors >= 64, || {
        format!("l'écran n'a que {colors} couleurs : pas un bureau")
    })?;
    // Le noyau est le noyau livré (`build.rs` ne lui donne aucune
    // fonctionnalité) : les pilotes y écrivent par leur journal de service,
    // le noyau signe leurs lignes du nom de leur section.
    for line in [
        "ps2: keyboard ready",
        "ps2: mouse ready",
        "xhci: no controller, serving no device",
        // Sans disque NVMe, le pilote le dit, et le bureau démarre avec
        // son volume en mémoire.
        "nvme: no controller, serving no disk",
        IN_MEMORY,
        MEMORY_SERVING,
        "bureau: input drivers read",
        "bureau: ps2 driver: keyboard and pointer present",
        "bureau: usb driver: no keyboard, no pointer",
        "bureau: keyboard and pointer present",
        // Sans disque, pas de partition : dit dans l'explorateur, sans
        // bandeau.
        "bureau: files volume: no test partition",
    ] {
        check(log.contains(line), || {
            format!("« {line} » absent du journal")
        })?;
    }
    let share = band_share(&shown);
    check(share == 0, || {
        format!(
            "un bandeau reste à l'écran ({share} ‰ des dernières lignes) alors que rien ne manque"
        )
    })
}

/// Le disque : sur une machine à disque NVMe (table GPT, partition ext4,
/// partition d'essai vidée par `wipefs`), le bureau démarre ; le pilote
/// décrit le disque ; le relais de lecture seule le sert à `ext4d`, qui
/// monte la partition ext4, et `racine` en écrit la racine ; le relais
/// d'écriture accorde la partition d'essai, que le service de fichiers
/// prend pour vierge et formate, et le bureau s'en sert. [`run`] compare
/// ensuite le disque hors de la partition d'essai, et relit son volume.
fn disk_read(machine: &mut Machine, dir: &Path, rig: &Rig) -> io::Result<()> {
    let shown = desktop_shown(machine, rig)?;
    save(dir, "bureau-disque", &shown)?;
    let last = disque::ROOT.len();
    let summary = format!("racine: root: {last} entries, {last} shown");
    machine.wait_for(&summary, DISK_TIMEOUT)?;
    let log = machine.log();
    let ext4_kib = disque::EXT4_SECTORS * 512 / 1024;
    let mut lines = vec![
        "nvme: controller at ".to_string(),
        ", QEMU NVMe Ctrl".to_string(),
        format!(
            "nvme: {} blocks of 512 bytes, {} MiB",
            disque::SECTORS,
            disque::SECTORS * 512 / (1 << 20)
        ),
        "nvme: block 0 read, boot signature present".to_string(),
        "nvme: GPT header present".to_string(),
        // Le gestionnaire confie le contrôleur par sa classe PCI exacte
        // (Quartz 0.33.0).
        "given to class 01.08.02".to_string(),
        format!("disk: {} blocks of 512 bytes, read-only", disque::SECTORS),
        format!("ext4: ext4 volume of {ext4_kib} KiB, blocks of 4096"),
        "ext4: serving, read-only".to_string(),
    ];
    lines.extend(
        disque::ROOT
            .iter()
            .map(|(name, kind)| format!("racine: entry {name} {kind}")),
    );
    lines.extend(granted());
    lines.push(FORMATTED.to_string());
    for line in &lines {
        check(log.contains(line.as_str()), || {
            format!("« {line} » absent du journal :\n{log}")
        })?;
    }
    // Le volume ext4 n'est servi qu'en lecture.
    for refused in ["write", "writable", "ext4: FAILED", "racine: no root"] {
        check(
            !log.lines().any(|l| {
                (l.starts_with("ext4:") || l.starts_with("racine:")) && l.contains(refused)
            }),
            || format!("« {refused} » dans le journal du disque :\n{log}"),
        )?;
    }
    Ok(())
}

/// Ce que disent le relais d'écriture, le service de fichiers et le bureau
/// quand la partition d'essai est accordée.
fn granted() -> Vec<String> {
    vec![
        format!(
            "partition: {} blocks of 512 bytes from block {}, granted for writing",
            disque::SPARE_SECTORS,
            disque::SPARE_FIRST
        ),
        format!(
            "fs: partition of {} KiB granted for writing",
            disque::SPARE_SECTORS * 512 / 1024
        ),
        TABLE_SERVING.to_string(),
        ON_PARTITION.to_string(),
    ]
}

/// Le journal porte toutes ces lignes, et aucun échec.
fn all_said(machine: &Machine, rig: &Rig, lines: &[String]) -> io::Result<()> {
    let log = machine.log();
    for line in lines {
        check(log.contains(line.as_str()), || {
            format!("« {line} » absent du journal :\n{log}")
        })?;
    }
    check(failures(&log, rig) == 0 && !panicked(&log), || {
        format!("échec annoncé dans le journal :\n{log}")
    })
}

/// Notes ouverte, une ligne écrite, enregistrée sous « essai.txt » : rend
/// la capture de Notes vide et celle du document enregistré.
fn write_essai(machine: &mut Machine, dir: &Path) -> io::Result<(Picture, Picture)> {
    let empty = after_keys(machine, dir, &["meta_l", "ret", "meta_l-ret"], "2-notes")?;
    let written = after_keys(
        machine,
        dir,
        &["b", "o", "n", "j", "o", "u", "r", "ret"],
        "3-ligne-ecrite",
    )?;
    machine.key("ctrl-s")?;
    let saved = after_keys(machine, dir, &ESSAI_TXT, "4-enregistre")?;
    let n = saved.changed(&written).unwrap_or(u64::MAX);
    check(n > 20, || {
        format!("enregistrer n'a changé que {n} points du nom du document")
    })?;
    Ok((empty, saved))
}

/// Ce que Notes enregistre de la ligne écrite par [`write_essai`].
const ESSAI_CONTENT: &[u8] = b"bonjour\n";
/// Chemin du fichier dans le volume d'Ardoise.
const ESSAI_PATH: &str = "home/essai.txt";

/// Des fichiers qui restent, premier démarrage : la partition d'essai,
/// vierge, est formatée ; Notes y enregistre « essai.txt » ; Silex + Maj +
/// Q éteint la machine, après une dernière validation du volume.
fn kept_written(machine: &mut Machine, dir: &Path, rig: &Rig) -> io::Result<()> {
    let base = desktop_shown(machine, rig)?;
    save(dir, "1-bureau", &base)?;
    let mut lines = granted();
    lines.push(FORMATTED.to_string());
    all_said(machine, rig, &lines)?;
    write_essai(machine, dir)?;
    ask_power_off(machine)?;
    machine.wait_exit(POWER_OFF_TIMEOUT)?;
    all_said(
        machine,
        rig,
        &[
            "bureau: power off asked".to_string(),
            "bureau: files committed before power off, generation ".to_string(),
        ],
    )
}

/// Des fichiers qui restent, second démarrage : le volume est monté, pas
/// reformaté ; l'explorateur montre « essai.txt » et Notes le rouvre.
fn kept_read(machine: &mut Machine, dir: &Path, rig: &Rig) -> io::Result<()> {
    let base = desktop_shown(machine, rig)?;
    save(dir, "5-redemarre", &base)?;
    let mut lines = granted();
    lines.push("fs: Ardoise volume mounted, generation ".to_string());
    all_said(machine, rig, &lines)?;
    check(!machine.log().contains(FORMATTED), || {
        "le volume a été reformaté au second démarrage".to_string()
    })?;
    essai_reopened(machine, dir, &base)?;
    all_said(machine, rig, &[])
}

/// Notes ouverte, puis l'explorateur, qui montre « essai.txt » : Notes le
/// rouvre, et son contenu diffère de Notes vide.
fn essai_reopened(machine: &mut Machine, dir: &Path, base: &Picture) -> io::Result<()> {
    let empty = after_keys(machine, dir, &["meta_l", "ret", "meta_l-ret"], "6-notes")?;
    machine.key("meta_l-a")?;
    let mut list = OPEN_FILES.to_vec();
    list.push("end");
    let listed = after_keys(machine, dir, &list, "7-explorateur")?;
    let n = listed.changed(base).unwrap_or(u64::MAX);
    check(n > 10_000, || {
        format!("le lanceur a changé {n} points : pas la fenêtre de l'explorateur")
    })?;
    let reopened = after_keys(machine, dir, &["ret", "meta_l-ret"], "8-rouvert")?;
    let n = reopened.changed(&empty).unwrap_or(u64::MAX);
    check(n > 100, || {
        format!("le document rouvert ne diffère que de {n} points de Notes vide")
    })
}

/// Le fichier est sur la partition, au bon contenu, dans un volume sain.
fn kept_on_disk(_: &[u8], after: &[u8]) -> io::Result<()> {
    let content = disque::spare_file(after, ESSAI_PATH).map_err(refuse)?;
    check(content == ESSAI_CONTENT, || {
        format!(
            "{ESSAI_PATH} porte {:?} au lieu de {:?}",
            String::from_utf8_lossy(&content),
            String::from_utf8_lossy(ESSAI_CONTENT)
        )
    })
}

/// Ce que dit le bureau quand le volume de la partition est en clair : le
/// dialogue de déverrouillage s'ouvre devant le bureau, sur « Protéger ».
const KEYS_CLEAR: &str = "bureau: keys: volume in clear";
/// … quand il est chiffré et fermé : le dialogue demande la phrase.
const KEYS_LOCKED: &str = "bureau: keys: volume locked";
/// L'activation a réussi : la clé de secours est à l'écran.
const KEYS_PROTECTED: &str = "bureau: keys: volume protected, recovery key shown";
/// Ardoise a reformaté le volume, chiffré, et refait l'admission.
const REFORMATTED_ENCRYPTED: &str = "fs: volume reformatted encrypted, clients admitted again";
/// La phrase juste a ouvert le volume.
const KEYS_UNLOCKED: &str = "bureau: keys: unlocked by the passphrase";
/// Ardoise refait l'admission après chaque déverrouillage (0.21.3).
const UNLOCKED_READMITTED: &str = "fs: volume unlocked, clients admitted again";
/// Une phrase fausse n'a rien ouvert.
const KEYS_WRONG: &str = "bureau: keys: wrong secret, still locked";
/// Sans aléa, rien n'est chiffré.
const KEYS_NO_ENTROPY: &str = "bureau: keys: no entropy, nothing encrypted";
/// Ce que dit `ardoised` avec `rdrand`, et sans.
const HARDWARE_RANDOM: &str = "fs: hardware random ready, private folders can be encrypted";
const NO_HARDWARE_RANDOM: &str = "fs: no hardware random, nothing encrypted can be written";
/// Le bureau sur la partition fermée.
const ON_LOCKED_PARTITION: &str =
    "bureau: files on the test partition, locked behind the unlock dialog";

/// Délai d'une demande au service des clés : Argon2id (64 Mio) pour la
/// phrase ; sans KVM, tout est émulé.
fn keys_timeout(rig: &Rig) -> Duration {
    Duration::from_secs(if rig.kvm { 90 } else { 900 })
}

/// Une phrase fausse, publique : elle n'ouvre rien.
const WRONG_PHRASE: &str = "pierre de feu";

/// Les touches de `text` : des lettres que QWERTY et AZERTY placent au
/// même endroit, et l'espace.
fn typed(text: &str) -> io::Result<Vec<String>> {
    text.chars()
        .map(|c| match c {
            ' ' => Ok("spc".to_string()),
            c if crate::secrets::SAME_ON_BOTH.contains(c) => Ok(c.to_string()),
            _ => Err(refuse(format!("« {c} » ne se tape pas pareil en AZERTY"))),
        })
        .collect()
}

/// Tape `text` (voir [`typed`]).
fn type_text(machine: &mut Machine, text: &str) -> io::Result<()> {
    for key in typed(text)? {
        machine.key(&key)?;
    }
    Ok(())
}

/// L'écran stable une fois changé depuis `before` ([`KEYS_TIMEOUT`] au
/// plus, une seule échéance) ; à l'appelant de juger.
fn changed_from(machine: &mut Machine, before: &Picture) -> io::Result<Picture> {
    let deadline = std::time::Instant::now() + KEYS_TIMEOUT;
    loop {
        let next = machine.settled_until(deadline)?;
        if next != *before || std::time::Instant::now() >= deadline {
            return Ok(next);
        }
    }
}

/// La phrase d'essai de cette construction (voir [`crate::secrets`]).
fn test_phrase() -> io::Result<String> {
    crate::secrets::phrase(&build::work_dir())
}

/// Le dialogue sur « Protéger » : la phrase, Entrée, la même, puis la
/// case « Je comprends… » cochée, le bouton qui efface (Jaspe 0.72.0 met
/// « Afficher » à droite du premier champ : un seul Tab mène de la
/// confirmation à la case, il en fallait deux avec la 0.70.0) ;
/// rend l'écran avant le bouton et celui d'après, une fois stable.
fn protect(machine: &mut Machine, dir: &Path, phrase: &str) -> io::Result<(Picture, Picture)> {
    let before = machine.settled()?;
    type_text(machine, phrase)?;
    machine.key("ret")?;
    type_text(machine, phrase)?;
    let typed = changed_from(machine, &before)?;
    save(dir, "2-phrases", &typed)?;
    let n = typed.changed(&before).unwrap_or(0);
    check(n > 20, || {
        format!("la frappe de la phrase n'a changé que {n} points : le dialogue n'a pas le clavier")
    })?;
    for key in ["tab", "spc", "tab", "ret"] {
        machine.key(key)?;
    }
    Ok((before, typed))
}

/// Le chiffrement, premier démarrage : partition vierge, formatée en
/// clair ; le dialogue propose de la protéger ; la phrase d'essai deux
/// fois, la case, « Effacer et protéger » : Ardoise reformate le volume,
/// chiffré, la clé de secours s'affiche, cochée puis effacée par
/// « Terminer ». Notes enregistre « essai.txt », Silex + Maj + Q éteint.
fn encrypt_activate(machine: &mut Machine, dir: &Path, rig: &Rig) -> io::Result<()> {
    let shown = desktop_with_dialog(machine, rig)?;
    save(dir, "1-dialogue", &shown)?;
    let mut lines = granted();
    lines.extend([
        FORMATTED.to_string(),
        HARDWARE_RANDOM.to_string(),
        KEYS_CLEAR.to_string(),
    ]);
    all_said(machine, rig, &lines)?;
    let phrase = test_phrase()?;
    let (_, typed) = protect(machine, dir, &phrase)?;
    machine.wait_for(KEYS_PROTECTED, keys_timeout(rig))?;
    machine.wait_for(REFORMATTED_ENCRYPTED, keys_timeout(rig))?;
    let said = activation_steps_said(machine)?;
    check(said == build::CUT_STEPS.len(), || {
        format!("{said} étapes de l'activation au journal au lieu de 5")
    })?;
    let key = changed_from(machine, &typed)?;
    save(dir, "3-cle-de-secours", &key)?;
    let n = key.changed(&typed).unwrap_or(0);
    check(n > 1_000, || {
        format!("l'écran de la clé de secours ne diffère que de {n} points")
    })?;
    // La case « J'ai noté la clé » a le clavier : Espace, puis Terminer.
    for k in ["spc", "tab", "ret"] {
        machine.key(k)?;
    }
    let closed = changed_from(machine, &key)?;
    save(dir, "4-ferme", &closed)?;
    let n = closed.changed(&key).unwrap_or(0);
    check(n > 1_000, || {
        format!("Terminer n'a changé que {n} points : le dialogue est resté")
    })?;
    write_essai(machine, dir)?;
    append_marker(machine, dir)?;
    ask_power_off(machine)?;
    machine.wait_exit(POWER_OFF_TIMEOUT)?;
    all_said(
        machine,
        rig,
        &[
            "bureau: power off asked".to_string(),
            "bureau: files committed before power off, generation ".to_string(),
        ],
    )?;
    secret_not_said(machine, &phrase)
}

/// Le journal ne porte ni la phrase d'essai ni la phrase fausse.
fn secret_not_said(machine: &Machine, phrase: &str) -> io::Result<()> {
    let log = machine.log();
    for secret in [phrase, WRONG_PHRASE] {
        check(!log.contains(secret), || {
            "une phrase secrète est au journal".to_string()
        })?;
    }
    Ok(())
}

/// Le chiffrement, second démarrage : le volume est fermé, le dialogue
/// demande la phrase ; une phrase fausse est refusée, dit à l'écran ; la
/// phrase d'essai ouvre ; l'explorateur montre « essai.txt », que Notes
/// rouvre.
fn encrypt_unlock(machine: &mut Machine, dir: &Path, rig: &Rig) -> io::Result<()> {
    let shown = desktop_with_dialog(machine, rig)?;
    save(dir, "5-ferme", &shown)?;
    let mut lines = granted_locked();
    lines.extend([KEYS_LOCKED.to_string(), SETTINGS_LOCKED.to_string()]);
    all_said(machine, rig, &lines)?;
    check(!machine.log().contains(FORMATTED), || {
        "le volume a été reformaté au second démarrage".to_string()
    })?;
    type_text(machine, WRONG_PHRASE)?;
    let typed = changed_from(machine, &shown)?;
    machine.key("ret")?;
    machine.wait_for(KEYS_WRONG, keys_timeout(rig))?;
    let refused = changed_from(machine, &typed)?;
    save(dir, "6-phrase-fausse", &refused)?;
    let n = refused.changed(&typed).unwrap_or(0);
    check(n > 100, || {
        format!("la phrase fausse n'a changé que {n} points : refus non dit")
    })?;
    check(!machine.log().contains(KEYS_UNLOCKED), || {
        "la phrase fausse a ouvert le volume".to_string()
    })?;
    let phrase = test_phrase()?;
    type_text(machine, &phrase)?;
    machine.key("ret")?;
    machine.wait_for(KEYS_UNLOCKED, keys_timeout(rig))?;
    machine.wait_for(UNLOCKED_READMITTED, keys_timeout(rig))?;
    // Les réglages, illisibles tant que le volume était fermé, sont relus
    // à son ouverture (Jaspe 0.72.0, `Reload`).
    machine.wait_for(SETTINGS_REREAD, keys_timeout(rig))?;
    let open = changed_from(machine, &refused)?;
    save(dir, "7-ouvert", &open)?;
    let n = open.changed(&refused).unwrap_or(0);
    check(n > 1_000, || {
        format!("la phrase juste n'a changé que {n} points : le dialogue est resté")
    })?;
    essai_reopened(machine, dir, &open)?;
    all_said(machine, rig, &[])?;
    secret_not_said(machine, &phrase)
}

/// Verrouiller, c'est redémarrer (Silex 0.45.0) : au troisième démarrage
/// le volume est de nouveau fermé ; « Plus tard » (Échap) ferme le
/// dialogue sans rien ouvrir, puis Silex + Maj + Q éteint.
fn encrypt_relocked(machine: &mut Machine, dir: &Path, rig: &Rig) -> io::Result<()> {
    let shown = desktop_with_dialog(machine, rig)?;
    save(dir, "9-ferme-encore", &shown)?;
    let mut lines = granted_locked();
    lines.push(KEYS_LOCKED.to_string());
    all_said(machine, rig, &lines)?;
    machine.key("esc")?;
    let later = changed_from(machine, &shown)?;
    save(dir, "10-plus-tard", &later)?;
    check(later != shown, || {
        "Échap n'a pas fermé le dialogue".to_string()
    })?;
    ask_power_off(machine)?;
    machine.wait_exit(POWER_OFF_TIMEOUT)?;
    check(!machine.log().contains(KEYS_UNLOCKED), || {
        "le volume s'est ouvert sans phrase".to_string()
    })?;
    all_said(machine, rig, &["bureau: power off asked".to_string()])
}

/// Comme [`granted`], la partition étant chiffrée et fermée.
fn granted_locked() -> Vec<String> {
    let mut lines = granted();
    lines.retain(|l| l != ON_PARTITION);
    lines.push(ON_LOCKED_PARTITION.to_string());
    lines
}

/// Un motif reconnaissable que Notes écrit dans « essai.txt » après
/// l'activation : on le cherche ensuite, octet par octet, dans l'image
/// brute de la partition. Lettres tapées pareil en QWERTY et AZERTY.
const MARKER: &str = "silextexteclerepourlehotesilextexteclerepourlehote";

/// Notes (déjà sur « essai.txt ») : le motif sur une ligne de plus,
/// enregistré ; rend l'écran d'après, à l'appelant de juger.
fn append_marker(machine: &mut Machine, dir: &Path) -> io::Result<Picture> {
    let before = machine.settled()?;
    type_text(machine, MARKER)?;
    for key in ["ret", "ctrl-s", "ret"] {
        machine.key(key)?;
    }
    let after = changed_from(machine, &before)?;
    save(dir, "4b-motif", &after)?;
    Ok(after)
}

/// Le volume chiffré : il se monte, mais « essai.txt » ne se lit pas sans
/// la clé ; ni le texte de Notes, ni le motif, ni la phrase d'essai ne sont
/// en clair sur la partition, ni rien hors d'elle n'a changé.
fn encrypted_on_disk(_: &[u8], after: &[u8]) -> io::Result<()> {
    check(disque::spare_file(after, ESSAI_PATH).is_err(), || {
        format!("{ESSAI_PATH} se lit sans la clé : le volume n'est pas chiffré")
    })?;
    let spare = disque::spare(after);
    let phrase = test_phrase()?;
    for (what, secret) in [
        ("le texte de Notes", ESSAI_CONTENT),
        ("le motif écrit par Notes", MARKER.as_bytes()),
        ("la phrase d'essai", phrase.as_bytes()),
    ] {
        check(!spare.windows(secret.len()).any(|w| w == secret), || {
            format!("{what} est en clair sur la partition")
        })?;
    }
    Ok(())
}

/// `chiffre` : comme [`encrypted_on_disk`], et la preuve que la recherche
/// a un sens — ouvert sur l'hôte par la phrase, « essai.txt » porte bien
/// le texte et le motif.
fn activated_on_disk(before: &[u8], after: &[u8]) -> io::Result<()> {
    encrypted_on_disk(before, after)?;
    let phrase = test_phrase()?;
    let content =
        disque::spare_file_opened(after, ESSAI_PATH, phrase.as_bytes()).map_err(refuse)?;
    let expected = [ESSAI_CONTENT, MARKER.as_bytes(), b"\n"].concat();
    check(content == expected, || {
        format!(
            "{ESSAI_PATH} ouvert par la phrase porte {:?}",
            String::from_utf8_lossy(&content)
        )
    })
}

/// Une image chiffrée démarrée sur une machine sans `rdrand` (relecture
/// d'Ardoise 0.21.3) : le volume est fermé, `ardoised` dit qu'il n'a pas
/// d'aléa ; la phrase ouvre (rien à tirer pour lire) ; Notes tente
/// d'enregistrer « essai.txt », le texte et le motif — refusé (lecture
/// seule, rien de chiffré ne s'écrit sans aléa) ou non, aucun octet ne
/// doit en arriver en clair sur la partition. Silex + Maj + Q éteint ; si
/// Notes demande quoi faire du texte, « Ne pas enregistrer », puis Silex +
/// Maj + Q de nouveau.
fn locked_without_random(machine: &mut Machine, dir: &Path, rig: &Rig) -> io::Result<()> {
    let shown = desktop_with_dialog(machine, rig)?;
    save(dir, "1-ferme", &shown)?;
    let mut lines = granted_locked();
    lines.extend([NO_HARDWARE_RANDOM.to_string(), KEYS_LOCKED.to_string()]);
    all_said(machine, rig, &lines)?;
    let phrase = test_phrase()?;
    type_text(machine, &phrase)?;
    machine.key("ret")?;
    machine.wait_for(KEYS_UNLOCKED, keys_timeout(rig))?;
    machine.wait_for(UNLOCKED_READMITTED, keys_timeout(rig))?;
    let open = changed_from(machine, &shown)?;
    save(dir, "2-ouvert", &open)?;
    check(open != shown, || {
        "la phrase n'a pas fermé le dialogue".to_string()
    })?;
    try_save_then_power_off(machine, dir, rig, &phrase)
}

/// Un volume chiffré activé avant Ardoise 0.21.8 : ses dossiers privés ne
/// sont liés à aucun client, et le journal le dit au démarrage. Il s'ouvre
/// comme avant.
fn unbound_volume_said(machine: &mut Machine, dir: &Path, rig: &Rig) -> io::Result<()> {
    let shown = desktop_with_dialog(machine, rig)?;
    save(dir, "1-ferme", &shown)?;
    machine.wait_for(UNBOUND_ACCOUNTS, keys_timeout(rig))?;
    for c in disque::UNBOUND_PHRASE.chars() {
        // Le clavier du bureau est lu en AZERTY.
        machine.key(&match c {
            'a' => "q".to_string(),
            '\'' => "4".to_string(),
            ' ' => "spc".to_string(),
            c => c.to_string(),
        })?;
    }
    machine.key("ret")?;
    machine.wait_for(KEYS_UNLOCKED, keys_timeout(rig))?;
    let open = changed_from(machine, &shown)?;
    save(dir, "2-ouvert", &open)
}

/// Ce qu'`ardoised` (0.21.8) écrit devant un volume chiffré d'avant ; le
/// journal y met le nom du service (`fs: `) à la place d'`ardoised: `.
const UNBOUND_ACCOUNTS: &str = "encrypted volume made before 0.21.8, private folders NOT bound";
/// Ses autres lignes neuves : un compte refait, des poignées dérivées ni
/// données ni coupées. Aucun scénario n'y mène.
const ARDOISE_ALARMS: [&str; 4] = [
    "empty folder of refused account",
    "neither clock nor randomness for an epoch, no derived handle",
    "derived handles of a previous run not revoked, none will be given",
    "a derived handle could not be revoked, will be tried again",
];

/// Le journal ne porte aucune alerte d'Ardoise que le disque n'explique
/// pas ; `unbound` : le volume est d'avant la 0.21.8, et doit être dit tel.
fn ardoise_quiet(log: &str, unbound: bool) -> io::Result<()> {
    check(log.contains(UNBOUND_ACCOUNTS) == unbound, || {
        format!("volume d'avant Ardoise 0.21.8 : {unbound} attendu, le journal dit l'inverse")
    })?;
    match ARDOISE_ALARMS.iter().find(|alarm| log.contains(**alarm)) {
        Some(alarm) => Err(refuse(format!("alerte d'Ardoise au journal : « {alarm} »"))),
        None => Ok(()),
    }
}

/// Notes : « bonjour » et le motif, enregistrés sous « essai.txt » si le
/// volume l'accepte ; puis Silex + Maj + Q ; si Notes demande quoi faire du
/// texte, « Ne pas enregistrer », puis Silex + Maj + Q de nouveau.
fn try_save_then_power_off(
    machine: &mut Machine,
    dir: &Path,
    rig: &Rig,
    phrase: &str,
) -> io::Result<()> {
    after_keys(machine, dir, &["meta_l", "ret", "meta_l-ret"], "3-notes")?;
    let before = machine.settled()?;
    type_text(machine, "bonjour")?;
    machine.key("ret")?;
    type_text(machine, MARKER)?;
    machine.key("ret")?;
    machine.key("ctrl-s")?;
    for key in ESSAI_TXT {
        machine.key(key)?;
    }
    let tried = changed_from(machine, &before)?;
    save(dir, "4-enregistrement", &tried)?;
    ask_power_off(machine)?;
    if machine.wait_exit(Duration::from_secs(10)).is_err() {
        // Texte non enregistré : Notes pose la question ; « Ne pas
        // enregistrer » ferme Notes, et l'arrêt redemandé éteint.
        let asked = machine.settled()?;
        save(dir, "5-question", &asked)?;
        for key in ["tab", "ret"] {
            machine.key(key)?;
        }
        changed_from(machine, &asked)?;
        ask_power_off(machine)?;
        machine.wait_exit(POWER_OFF_TIMEOUT)?;
    }
    secret_not_said(machine, phrase)?;
    all_said(machine, rig, &["bureau: power off asked".to_string()])
}

/// Coupure juste après l'activation (volume chiffré sans `home`), puis une
/// machine sans `rdrand` (relecture d'Ardoise 0.21.3, constat 1) : la
/// phrase est juste, mais la réadmission ne peut pas faire de dossier
/// chiffré ; Ardoise (0.21.4) refuse le déverrouillage (« clients not all
/// admitted again, status 23 »), le dialogue dit « sans aléa », le volume
/// reste fermé. « Plus tard », Notes tente d'enregistrer : rien ne doit
/// arriver en clair sur la partition (0.21.3 y faisait `home` en clair).
fn cut_then_no_random(machine: &mut Machine, dir: &Path, rig: &Rig) -> io::Result<()> {
    let shown = desktop_with_dialog(machine, rig)?;
    save(dir, "1-ferme", &shown)?;
    let mut lines = granted_locked();
    lines.extend([NO_HARDWARE_RANDOM.to_string(), KEYS_LOCKED.to_string()]);
    all_said(machine, rig, &lines)?;
    let phrase = test_phrase()?;
    type_text(machine, &phrase)?;
    machine.key("ret")?;
    machine.wait_for(KEYS_NO_ENTROPY, keys_timeout(rig))?;
    machine.wait_for(READMISSION_REFUSED, keys_timeout(rig))?;
    let refused = changed_from(machine, &shown)?;
    save(dir, "2-sans-alea", &refused)?;
    check(!machine.log().contains(KEYS_UNLOCKED), || {
        "le volume s'est ouvert sans pouvoir chiffrer".to_string()
    })?;
    machine.key("esc")?;
    let later = changed_from(machine, &refused)?;
    check(later != refused, || {
        "Échap n'a pas fermé le dialogue".to_string()
    })?;
    try_save_then_power_off(machine, dir, rig, &phrase)
}

/// La réadmission qui suit un déverrouillage a échoué (Ardoise 0.21.4).
const READMISSION_REFUSED: &str = "fs: clients not all admitted again, status 23";

/// Sans aléa, sur le volume chiffré : toujours chiffré, sain, aucun octet
/// du texte, du motif ni de la phrase en clair ; ce que l'enregistrement a
/// donné est dit (gardé chiffré, ou refusé).
fn locked_without_random_on_disk(before: &[u8], after: &[u8]) -> io::Result<()> {
    let (sealed, _) = disque::spare_state(after, &[]).map_err(refuse)?;
    check(sealed, || "le volume n'est plus chiffré".to_string())?;
    encrypted_on_disk(before, after)?;
    let phrase = test_phrase()?;
    let kept = disque::spare_file_opened(after, ESSAI_PATH, phrase.as_bytes()).is_ok();
    println!(
        "sans aléa, volume chiffré : {ESSAI_PATH} {}",
        if kept {
            "gardé, chiffré"
        } else {
            "non enregistré"
        }
    );
    Ok(())
}

/// Un volume d'Ardoise d'avant, en clair : le dialogue propose de le
/// protéger, « Plus tard » (Échap) le ferme ; rien n'est reformaté, Silex
/// + Maj + Q éteint.
fn encrypt_old_clear(machine: &mut Machine, dir: &Path, rig: &Rig) -> io::Result<()> {
    let shown = desktop_with_dialog(machine, rig)?;
    save(dir, "1-dialogue", &shown)?;
    let mut lines = granted();
    lines.extend([
        "fs: Ardoise volume mounted, generation ".to_string(),
        KEYS_CLEAR.to_string(),
    ]);
    all_said(machine, rig, &lines)?;
    machine.key("esc")?;
    let later = changed_from(machine, &shown)?;
    save(dir, "2-plus-tard", &later)?;
    check(later != shown, || {
        "Échap n'a pas fermé le dialogue".to_string()
    })?;
    ask_power_off(machine)?;
    machine.wait_exit(POWER_OFF_TIMEOUT)?;
    let log = machine.log();
    for line in [FORMATTED, KEYS_PROTECTED, REFORMATTED_ENCRYPTED] {
        check(!log.contains(line), || format!("« {line} » au journal"))?;
    }
    all_said(machine, rig, &["bureau: power off asked".to_string()])
}

/// Le volume d'avant est resté en clair : ses fichiers se lisent sans
/// clé, au contenu d'avant.
fn old_clear_on_disk(before: &[u8], after: &[u8]) -> io::Result<()> {
    private_on_disk(before, after)
}

/// Sans `rdrand` : `ardoised` le dit, le dialogue refuse de protéger avec
/// une phrase, le volume reste en clair ; « Plus tard », Notes y enregistre
/// « essai.txt » (relu en clair sur l'hôte), puis Silex + Maj + Q éteint.
fn encrypt_without_random(machine: &mut Machine, dir: &Path, rig: &Rig) -> io::Result<()> {
    let shown = desktop_with_dialog(machine, rig)?;
    save(dir, "1-dialogue", &shown)?;
    let mut lines = granted();
    lines.extend([NO_HARDWARE_RANDOM.to_string(), KEYS_CLEAR.to_string()]);
    all_said(machine, rig, &lines)?;
    let phrase = test_phrase()?;
    let (_, typed) = protect(machine, dir, &phrase)?;
    machine.wait_for(KEYS_NO_ENTROPY, keys_timeout(rig))?;
    let refused = changed_from(machine, &typed)?;
    save(dir, "3-sans-alea", &refused)?;
    let n = refused.changed(&typed).unwrap_or(0);
    check(n > 100, || {
        format!("le refus faute d'aléa n'a changé que {n} points : non dit")
    })?;
    machine.key("esc")?;
    let later = changed_from(machine, &refused)?;
    check(later != refused, || {
        "Échap n'a pas fermé le dialogue".to_string()
    })?;
    write_essai(machine, dir)?;
    ask_power_off(machine)?;
    machine.wait_exit(POWER_OFF_TIMEOUT)?;
    let log = machine.log();
    for line in [KEYS_PROTECTED, REFORMATTED_ENCRYPTED] {
        check(!log.contains(line), || format!("« {line} » au journal"))?;
    }
    all_said(
        machine,
        rig,
        &[
            "bureau: power off asked".to_string(),
            "bureau: files committed before power off, generation ".to_string(),
        ],
    )?;
    secret_not_said(machine, &phrase)
}

/// Ouvre « Réglages », puis son panneau « Sécurité », neuvième de la
/// barre (`jaspe_bureau::settings::Category::ALL`).
const OPEN_SECURITY: [&str; 9] = [
    "home", "down", "down", "down", "down", "down", "down", "down", "down",
];

/// L'état des clés illisible au démarrage (image d'essai : le bureau le
/// rend illisible pour ses lectures du démarrage, Ardoise ne sachant pas
/// le faire) : le bandeau le dit dès la première image, rien n'est tenu
/// pour ouvert et aucune phrase n'est demandée ; le bureau relit l'état de
/// lui-même (Jaspe 0.73.0), sans une touche : quand la lecture réussit, le
/// bandeau part et le bureau reprend ses lignes.
fn keys_unreadable(machine: &mut Machine, dir: &Path, rig: &Rig) -> io::Result<()> {
    let shown = desktop_with_dialog(machine, rig)?;
    save(dir, "1-bandeau", &shown)?;
    all_said(
        machine,
        rig,
        &[
            "bureau: TEST BUILD: key state made unreadable for the start".to_string(),
            "bureau: keys: key service unavailable".to_string(),
            "bureau: files on the test partition, key state unreadable, nothing taken as open"
                .to_string(),
        ],
    )?;
    let share = band_share(&shown);
    check(share > 500, || {
        format!("pas de bandeau pour l'état illisible ({share} ‰ des dernières lignes)")
    })?;
    let log = machine.log();
    for line in [KEYS_CLEAR, KEYS_LOCKED, "band lifted"] {
        check(!log.contains(line), || {
            format!("« {line} » avant toute relecture :\n{log}")
        })?;
    }
    // Aucune phrase n'est demandée : une phrase tapée puis Entrée ne
    // part vers aucun service des clés.
    type_text(machine, WRONG_PHRASE)?;
    machine.key("ret")?;
    let _ = still(machine, dir, "1b-frappe")?;
    let log = machine.log();
    for line in [
        "keys: unlocked",
        "keys: wrong secret",
        "keys: request waiting",
        "keys: busy",
    ] {
        check(!log.contains(line), || {
            format!("« {line} » : une phrase a été demandée devant un état illisible")
        })?;
    }
    machine.wait_for("bureau: keys: state read again, band lifted", KEYS_TIMEOUT)?;
    all_said(machine, rig, &[KEYS_CLEAR.to_string()])?;
    let lifted = still(machine, dir, "2-sans-bandeau")?;
    let share = band_share(&lifted);
    check(share < 100, || {
        format!("le bandeau reste après la relecture ({share} ‰ des dernières lignes)")
    })
}

/// Ce que dit `ardoised` après l'étape `rank` (de 1 à 5) de l'activation.
fn activation_step_line(rank: usize) -> String {
    let name = build::CUT_STEPS
        .get(rank.wrapping_sub(1))
        .copied()
        .unwrap_or("?");
    format!("fs: activation step {rank}/5 {name} done")
}

/// L'`ardoised` d'essai s'est arrêté après son étape : couper maintenant.
const CUT_NOW: &str = "fs: stopped after this activation step (test build), cut now";

/// Les lignes des étapes de l'activation au journal, dans l'ordre, ni
/// secret ni longueur de phrase : rend le rang de la dernière dite.
fn activation_steps_said(machine: &Machine) -> io::Result<usize> {
    let log = machine.log();
    let mut from = 0;
    let mut said = 0;
    for rank in 1..=build::CUT_STEPS.len() {
        match log
            .get(from..)
            .and_then(|rest| rest.find(&activation_step_line(rank)))
        {
            Some(at) => {
                from += at;
                said = rank;
            }
            None => break,
        }
    }
    for rank in said + 1..=build::CUT_STEPS.len() {
        check(!log.contains(&activation_step_line(rank)), || {
            format!("étape {rank} de l'activation dite hors de son ordre")
        })?;
    }
    Ok(said)
}

/// Coupure pendant l'activation, premier démarrage : partition vierge,
/// formatée en clair ; « Plus tard », Notes enregistre « essai.txt »,
/// Silex + Maj + Q éteint.
fn cut_activation_prepare(machine: &mut Machine, dir: &Path, rig: &Rig) -> io::Result<()> {
    let base = desktop_shown(machine, rig)?;
    save(dir, "1-bureau", &base)?;
    let mut lines = granted();
    lines.extend([FORMATTED.to_string(), KEYS_CLEAR.to_string()]);
    all_said(machine, rig, &lines)?;
    write_essai(machine, dir)?;
    ask_power_off(machine)?;
    machine.wait_exit(POWER_OFF_TIMEOUT)?;
    all_said(
        machine,
        rig,
        &["bureau: files committed before power off, generation ".to_string()],
    )
}

/// Second démarrage : le volume d'avant, en clair, avec « essai.txt » ; la
/// phrase d'essai deux fois, la case, « Effacer et protéger » ; l'`ardoised`
/// d'essai s'arrête après son étape, et QEMU est tué aussitôt, sans arrêt.
fn cut_activation(machine: &mut Machine, dir: &Path, rig: &Rig) -> io::Result<()> {
    let shown = desktop_with_dialog(machine, rig)?;
    save(dir, "2-dialogue", &shown)?;
    let mut lines = granted();
    lines.extend([
        "fs: Ardoise volume mounted, generation ".to_string(),
        KEYS_CLEAR.to_string(),
    ]);
    all_said(machine, rig, &lines)?;
    let phrase = test_phrase()?;
    protect(machine, dir, &phrase)?;
    machine.wait_for(CUT_NOW, keys_timeout(rig))?;
    let said = activation_steps_said(machine)?;
    check(said >= 1, || {
        "aucune étape de l'activation au journal".to_string()
    })?;
    check(!machine.log().contains(KEYS_PROTECTED), || {
        "la clé de secours a été montrée avant la coupure".to_string()
    })?;
    secret_not_said(machine, &phrase)?;
    println!("coupure de l'activation après l'étape {said}/5");
    machine.kill()
}

/// Après une coupure à l'étape « alea » : rien n'était écrit ; le volume
/// d'avant se monte, en clair, sans être reformaté, et Notes rouvre
/// « essai.txt ».
fn cut_after_drawn(machine: &mut Machine, dir: &Path, rig: &Rig) -> io::Result<()> {
    let base = desktop_shown(machine, rig)?;
    save(dir, "5-apres-coupure", &base)?;
    let mut lines = granted();
    lines.extend([
        "fs: Ardoise volume mounted, generation ".to_string(),
        KEYS_CLEAR.to_string(),
    ]);
    all_said(machine, rig, &lines)?;
    check(!machine.log().contains(FORMATTED), || {
        "le volume d'avant a été reformaté".to_string()
    })?;
    essai_reopened(machine, dir, &base)?;
    power_off_after_cut(machine, rig)
}

/// Après une coupure à l'étape « superblocs » ou « blocs » : la partition
/// est vierge ; `ardoised` la formate en clair, le dialogue propose de
/// nouveau de protéger.
fn cut_after_wiped(machine: &mut Machine, dir: &Path, rig: &Rig) -> io::Result<()> {
    let base = desktop_shown(machine, rig)?;
    save(dir, "5-apres-coupure", &base)?;
    let mut lines = granted();
    lines.extend([FORMATTED.to_string(), KEYS_CLEAR.to_string()]);
    all_said(machine, rig, &lines)?;
    power_off_after_cut(machine, rig)
}

/// Après une coupure à l'étape « construit » : le volume neuf, en clair et
/// vide, se monte sans être reformaté.
fn cut_after_built(machine: &mut Machine, dir: &Path, rig: &Rig) -> io::Result<()> {
    let base = desktop_shown(machine, rig)?;
    save(dir, "5-apres-coupure", &base)?;
    let mut lines = granted();
    lines.extend([
        "fs: Ardoise volume mounted, generation ".to_string(),
        KEYS_CLEAR.to_string(),
    ]);
    all_said(machine, rig, &lines)?;
    check(!machine.log().contains(FORMATTED), || {
        "le volume neuf a été reformaté".to_string()
    })?;
    power_off_after_cut(machine, rig)
}

/// Après une coupure à l'étape « active » : le volume neuf est chiffré et
/// fermé ; la phrase d'essai l'ouvre (la clé de secours, jamais montrée,
/// est perdue : limite de Silex 0.45.0).
fn cut_after_activated(machine: &mut Machine, dir: &Path, rig: &Rig) -> io::Result<()> {
    let shown = desktop_with_dialog(machine, rig)?;
    save(dir, "5-apres-coupure", &shown)?;
    let mut lines = granted_locked();
    lines.push(KEYS_LOCKED.to_string());
    all_said(machine, rig, &lines)?;
    check(!machine.log().contains(FORMATTED), || {
        "le volume chiffré a été reformaté".to_string()
    })?;
    let phrase = test_phrase()?;
    type_text(machine, &phrase)?;
    machine.key("ret")?;
    machine.wait_for(KEYS_UNLOCKED, keys_timeout(rig))?;
    machine.wait_for(UNLOCKED_READMITTED, keys_timeout(rig))?;
    let open = changed_from(machine, &shown)?;
    save(dir, "6-ouvert", &open)?;
    check(open != shown, || {
        "la phrase n'a pas fermé le dialogue".to_string()
    })?;
    secret_not_said(machine, &phrase)?;
    power_off_after_cut(machine, rig)
}

/// Silex + Maj + Q, et l'arrêt dit.
fn power_off_after_cut(machine: &mut Machine, rig: &Rig) -> io::Result<()> {
    ask_power_off(machine)?;
    machine.wait_exit(POWER_OFF_TIMEOUT)?;
    all_said(machine, rig, &["bureau: power off asked".to_string()])
}

/// Le volume, relu sur l'hôte après une coupure de l'activation : sain,
/// chiffré ou non, « essai.txt » présent ou non.
fn cut_state_on_disk(after: &[u8], sealed: bool, essai: bool) -> io::Result<()> {
    let (is_sealed, found) = disque::spare_state(after, &[ESSAI_PATH]).map_err(refuse)?;
    check(is_sealed == sealed, || {
        format!("volume chiffré : {is_sealed}, attendu : {sealed}")
    })?;
    check(found == [essai], || {
        format!("{ESSAI_PATH} présent : {found:?}, attendu : {essai}")
    })
}

/// « alea » : le volume d'avant, en clair, « essai.txt » au bon contenu.
fn cut_drawn_on_disk(before: &[u8], after: &[u8]) -> io::Result<()> {
    cut_state_on_disk(after, false, true)?;
    kept_on_disk(before, after)
}

/// « superblocs », « blocs » et « construit » : un volume en clair, neuf,
/// sans « essai.txt ».
fn cut_clear_empty_on_disk(_: &[u8], after: &[u8]) -> io::Result<()> {
    cut_state_on_disk(after, false, false)
}

/// « active » : un volume chiffré ; ni le texte de Notes ni la phrase en
/// clair sur la partition.
fn cut_sealed_on_disk(before: &[u8], after: &[u8]) -> io::Result<()> {
    cut_state_on_disk(after, true, false)?;
    encrypted_on_disk(before, after)
}

/// La clé de secours de l'image chiffrée d'essai, en touches : les
/// chiffres avec Maj (AZERTY), « a » sur la touche que QEMU nomme `q`,
/// « b » à « f » à leur place ; les tirets, qu'Ardoise ignore, ne sont pas
/// tapés.
fn recovery_keys(text: &str) -> io::Result<Vec<String>> {
    text.chars()
        .filter(|c| *c != '-')
        .map(|c| match c {
            '0'..='9' => Ok(format!("shift-{c}")),
            'a' | 'A' => Ok("q".to_string()),
            'b'..='f' => Ok(c.to_string()),
            'B'..='F' => Ok(c.to_ascii_lowercase().to_string()),
            _ => Err(refuse(format!(
                "« {c} » n'est pas un chiffre de la clé de secours"
            ))),
        })
        .collect()
}

/// La clé de secours, sur l'image chiffrée d'essai : le dialogue demande la
/// phrase ; « Utiliser la clé de secours » (quatre Tab, Entrée) ; une clé
/// mal formée est refusée ; la clé gardée à la fabrication de l'image
/// ouvre le volume. Silex + Maj + Q éteint.
fn recovery_unlock(machine: &mut Machine, dir: &Path, rig: &Rig) -> io::Result<()> {
    let shown = desktop_with_dialog(machine, rig)?;
    save(dir, "1-ferme", &shown)?;
    let mut lines = granted_locked();
    lines.push(KEYS_LOCKED.to_string());
    all_said(machine, rig, &lines)?;
    for key in ["tab", "tab", "tab", "tab", "ret"] {
        machine.key(key)?;
    }
    let asked = changed_from(machine, &shown)?;
    save(dir, "2-cle-demandee", &asked)?;
    let n = asked.changed(&shown).unwrap_or(0);
    check(n > 100, || {
        format!("l'écran de la clé de secours ne diffère que de {n} points")
    })?;
    type_text(machine, "bcde")?;
    machine.key("ret")?;
    machine.wait_for(KEYS_WRONG, keys_timeout(rig))?;
    let refused = changed_from(machine, &asked)?;
    save(dir, "3-cle-fausse", &refused)?;
    check(!machine.log().contains(KEYS_BY_RECOVERY), || {
        "une clé mal formée a ouvert le volume".to_string()
    })?;
    let text = crate::secrets::recovery(&build::work_dir())?;
    for key in recovery_keys(&text)? {
        machine.key(&key)?;
    }
    machine.key("ret")?;
    machine.wait_for(KEYS_BY_RECOVERY, keys_timeout(rig))?;
    machine.wait_for(UNLOCKED_READMITTED, keys_timeout(rig))?;
    let open = changed_from(machine, &refused)?;
    save(dir, "4-ouvert", &open)?;
    let n = open.changed(&refused).unwrap_or(0);
    check(n > 1_000, || {
        format!("la clé juste n'a changé que {n} points : le dialogue est resté")
    })?;
    let log = machine.log();
    let bare: String = text.chars().filter(|c| *c != '-').collect();
    for secret in [text.as_str(), bare.as_str()] {
        check(!log.contains(secret), || {
            "la clé de secours est au journal".to_string()
        })?;
    }
    power_off_after_cut(machine, rig)
}

/// Attend la `n`-ième ligne `needle` au journal.
fn wait_nth(machine: &mut Machine, needle: &str, n: usize, timeout: Duration) -> io::Result<()> {
    let deadline = std::time::Instant::now() + timeout;
    while machine.log().matches(needle).count() < n {
        check(std::time::Instant::now() < deadline, || {
            format!(
                "« {needle} » dit moins de {n} fois après {} s",
                timeout.as_secs()
            )
        })?;
        std::thread::sleep(Duration::from_millis(100));
    }
    Ok(())
}

/// Les touches qui mènent, du panneau « Sécurité » choisi dans la barre
/// de gauche, au bouton « Verrouiller maintenant », puis l'activent :
/// Entrée met le focus sur le premier bouton du panneau (« Changer la
/// phrase… »), deux Tab passent « Nouvelle clé de secours… ».
const LOCK_NOW: [&str; 4] = ["ret", "tab", "tab", "ret"];

/// Verrouiller à la demande (Silex 0.46.0) : le volume chiffré ouvert par
/// la phrase, « Réglages › Sécurité », « Verrouiller maintenant » ; le
/// volume se ferme, `reglagesd` oublie ce qu'il en a lu, la phrase est
/// redemandée et rouvre tout, réglages relus. Le shell ouvert est fermé ; que
/// sa fenêtre soit vidée est jugé sur l'hôte (`silex_pilotes::shell`).
fn lock_on_demand(machine: &mut Machine, dir: &Path, rig: &Rig) -> io::Result<()> {
    let shown = desktop_with_dialog(machine, rig)?;
    save(dir, "1-ferme", &shown)?;
    let mut lines = granted_locked();
    lines.push(KEYS_LOCKED.to_string());
    all_said(machine, rig, &lines)?;
    let phrase = test_phrase()?;
    type_text(machine, &phrase)?;
    machine.key("ret")?;
    machine.wait_for(KEYS_UNLOCKED, keys_timeout(rig))?;
    machine.wait_for(UNLOCKED_READMITTED, keys_timeout(rig))?;
    machine.wait_for(SETTINGS_REREAD, keys_timeout(rig))?;
    // `reseau`, démarré le volume fermé, relit son fichier dès qu'il s'ouvre.
    machine.wait_for(RESEAU_REREAD, keys_timeout(rig))?;
    let open = machine.settled()?;
    save(dir, "2-ouvert", &open)?;
    // Un shell ouvert, qui a pu lire les fichiers.
    after_keys(machine, dir, &OPEN_TERMINAL, "3-terminal")?;
    said_times(machine, TERMINAL_SHELL, 1)?;
    let opened = after_keys(machine, dir, &OPEN_SETTINGS, "3-reglages")?;
    let panel = after_keys(machine, dir, &OPEN_SECURITY, "4-securite")?;
    let n = panel.changed(&opened).unwrap_or(0);
    check(n > 1_000, || {
        format!("le panneau Sécurité n'a changé que {n} points des réglages")
    })?;
    for key in LOCK_NOW {
        machine.key(key)?;
    }
    machine.wait_for(KEYS_LOCKED_ON_DEMAND, keys_timeout(rig))?;
    machine.wait_for(SETTINGS_FORGOTTEN, keys_timeout(rig))?;
    all_said(
        machine,
        rig,
        &[LOCK_TOLD.to_string(), SHELLS_CLOSED.to_string()],
    )?;
    shell_stopped(machine, "le verrouillage a laissé vivre le shell")?;
    machine.wait_for(RESEAU_FORGOT, keys_timeout(rig))?;
    let asked = changed_from(machine, &panel)?;
    save(dir, "5-verrouille", &asked)?;
    check(asked != panel, || {
        "« Verrouiller maintenant » n'a rien changé à l'écran".to_string()
    })?;
    // La phrase redemandée rouvre le volume ; les réglages sont relus.
    type_text(machine, &phrase)?;
    machine.key("ret")?;
    wait_nth(machine, KEYS_UNLOCKED, 2, keys_timeout(rig))?;
    wait_nth(machine, SETTINGS_REREAD, 2, keys_timeout(rig))?;
    wait_nth(machine, RESEAU_REREAD, 2, keys_timeout(rig))?;
    let again = changed_from(machine, &asked)?;
    save(dir, "6-rouvert", &again)?;
    secret_not_said(machine, &phrase)?;
    ask_power_off(machine)?;
    machine.wait_exit(POWER_OFF_TIMEOUT)
}

/// Verrouillé par « Verrouiller maintenant ».
const KEYS_LOCKED_ON_DEMAND: &str = "bureau: keys: locked on demand, volume closed";
/// `reseau` a vu le volume s'ouvrir, relu son fichier (aucun réseau Wi-Fi
/// sous QEMU) et le garde de nouveau.
const RESEAU_REREAD: &str = "reseau: volume open: 0 saved networks read again, 0 taken back, \
                             saved networks kept on the disk";
/// `reseau` a vu le volume se fermer et oublié ses phrases (aucune sous
/// QEMU, faute de carte Wi-Fi).
const RESEAU_FORGOT: &str =
    "reseau: volume locked: 0 wifi passphrases forgotten, file kept, a connection stays";
/// Le bureau a demandé à `reglagesd` d'oublier.
const LOCK_TOLD: &str = "bureau: keys: lock noted, reglagesd asked to forget the volume";
/// Le bureau a fermé les shells ouverts.
const SHELLS_CLOSED: &str = "bureau: keys: lock noted, open shells closed";
/// `reglagesd` a oublié ce qu'il avait lu du volume.
const SETTINGS_FORGOTTEN: &str =
    "reglages: settings forgotten, the volume locked: schema values until it opens again";

/// La clé de secours a ouvert le volume.
const KEYS_BY_RECOVERY: &str = "bureau: keys: unlocked by the recovery key";

/// L'image chiffrée d'essai, relue après : toujours chiffrée, saine.
fn recovery_on_disk(_: &[u8], after: &[u8]) -> io::Result<()> {
    cut_state_on_disk(after, true, false)
}

/// Une coupure de courant, premier démarrage : « essai.txt » enregistré,
/// une ligne de plus, l'enregistrement redemandé, et QEMU tué aussitôt —
/// sans attendre que l'enregistrement finisse, sans arrêt.
fn cut_written(machine: &mut Machine, dir: &Path, rig: &Rig) -> io::Result<()> {
    let base = desktop_shown(machine, rig)?;
    save(dir, "1-bureau", &base)?;
    all_said(machine, rig, &granted())?;
    write_essai(machine, dir)?;
    for key in ["e", "n", "c", "o", "r", "e", "ret", "ctrl-s", "ret"] {
        machine.key(key)?;
    }
    machine.kill()
}

/// Après la coupure : le volume se monte, sain, sans être reformaté.
fn cut_read(machine: &mut Machine, dir: &Path, rig: &Rig) -> io::Result<()> {
    let base = desktop_shown(machine, rig)?;
    save(dir, "5-apres-coupure", &base)?;
    let mut lines = granted();
    lines.push("fs: Ardoise volume mounted, generation ".to_string());
    all_said(machine, rig, &lines)?;
    check(!machine.log().contains(FORMATTED), || {
        "le volume a été reformaté après la coupure".to_string()
    })
}

/// Après la coupure, « essai.txt » porte l'un des deux contenus entiers :
/// celui qui avait été validé, ou le nouveau ; rien entre les deux.
fn cut_on_disk(_: &[u8], after: &[u8]) -> io::Result<()> {
    let content = disque::spare_file(after, ESSAI_PATH).map_err(refuse)?;
    let longer = [ESSAI_CONTENT, b"encore\n".as_slice()].concat();
    check(content == ESSAI_CONTENT || content == longer, || {
        format!(
            "{ESSAI_PATH} porte {:?} après la coupure",
            String::from_utf8_lossy(&content)
        )
    })?;
    println!(
        "coupure : {ESSAI_PATH} porte {}",
        if content == longer {
            "le second enregistrement, validé avant la coupure"
        } else {
            "le premier enregistrement ; le second n'était pas validé"
        }
    );
    Ok(())
}

/// La partition d'essai porte un volume ext4 : le relais l'accorde (bon
/// type, bon identifiant), le service de fichiers la refuse sans y écrire
/// et s'arrête pour de bon, le bureau prend le volume en mémoire et
/// l'explorateur le dit. [`run`] vérifie que le disque n'a pas changé.
fn foreign_refused(machine: &mut Machine, dir: &Path, rig: &Rig) -> io::Result<()> {
    let base = desktop_shown(machine, rig)?;
    save(dir, "1-bureau", &base)?;
    let lines = [
        granted()[0].clone(),
        "fs: partition holds ".to_string(),
        FOREIGN.to_string(),
        "init: fs exited (3), not restarted".to_string(),
        MEMORY_SERVING.to_string(),
        IN_MEMORY.to_string(),
        "bureau: files volume: test partition refused, told by a band".to_string(),
    ];
    all_said(machine, rig, &lines)?;
    // Une partition là mais refusée : le bandeau le dit dès la première
    // image, avant tout enregistrement.
    let share = band_share(&base);
    check(share > 500, || {
        format!("pas de bandeau pour la partition refusée ({share} ‰ des dernières lignes)")
    })?;
    let log = machine.log();
    check(log.matches(FOREIGN).count() == 1, || {
        format!("le service de fichiers a été relancé devant la partition étrangère :\n{log}")
    })?;
    check(!log.contains(ON_PARTITION), || {
        "le bureau dit se servir de la partition étrangère".to_string()
    })?;
    let explorer = after_keys(machine, dir, &OPEN_FILES, "2-fichiers-en-memoire")?;
    let n = explorer.changed(&base).unwrap_or(u64::MAX);
    check(n > 10_000, || {
        format!("le lanceur a changé {n} points : pas la fenêtre de l'explorateur")
    })?;
    Ok(())
}

/// Délai pour que `racine` ait lu la racine, après la première image.
const DISK_TIMEOUT: Duration = Duration::from_secs(60);

/// Grand écran (une image de plus de 16 Mio, que l'ancien tas ne portait
/// pas) : le bureau le couvre en entier, sans bandeau.
fn large_screen(machine: &mut Machine, dir: &Path, rig: &Rig) -> io::Result<()> {
    let shown = desktop_shown(machine, rig)?;
    save(dir, "grand-ecran", &shown)?;
    let log = machine.log();
    check(!log.contains("bureau: desktop reduced"), || {
        "le bureau s'est réduit sur un écran qu'il doit couvrir".to_string()
    })?;
    let share = band_share(&shown);
    check(share == 0, || {
        format!("un bandeau reste à l'écran ({share} ‰ des dernières lignes)")
    })?;
    // Le bureau va jusqu'aux bords : plus de fond d'attente aux coins.
    let (right, bottom) = (rig.width - 3, rig.height - 3);
    for (x, y) in [(2, 2), (right, 2), (2, bottom), (right, bottom)] {
        check(shown.pixel(x, y) != BACKDROP, || {
            format!("le point ({x}, {y}) garde le fond d'attente : bureau absent de ce coin")
        })?;
    }
    let colors = shown.colors(64);
    check(colors >= 64, || {
        format!("l'écran n'a que {colors} couleurs : pas un bureau")
    })
}

/// Le pilote PS/2 meurt (F12, image d'essai) : `init` le relance, le
/// bureau reste affiché, le retrouve seul, et clavier et souris répondent
/// de nouveau.
fn driver_death(machine: &mut Machine, dir: &Path, rig: &Rig) -> io::Result<()> {
    let base = desktop_shown(machine, rig)?;
    let changed = |a: &Picture, b: &Picture| a.changed(b).unwrap_or(u64::MAX);
    let notes = after_keys(machine, dir, &["meta_l", "ret", "a"], "1-avant")?;
    let n = changed(&notes, &base);
    check(n > 10_000, || {
        format!("avant la mort du pilote, le clavier n'a changé que {n} points")
    })?;

    machine.key("f12")?;
    machine.wait_for("init: ps2 exited", Duration::from_secs(20))?;
    // Le pilote relancé remet le contrôleur en service et le dit une
    // seconde fois ; le bureau le relit au plus 200 ms plus tard.
    let deadline = std::time::Instant::now() + Duration::from_secs(20);
    while machine.log().matches("ps2: mouse ready").count() < 2 {
        check(std::time::Instant::now() < deadline, || {
            "le pilote relancé n'a pas remis la souris en service".to_string()
        })?;
        std::thread::sleep(Duration::from_millis(100));
    }
    std::thread::sleep(RESTART_PAUSE);
    let after = still(machine, dir, "2-pilote-relance")?;

    let typed = after_keys(machine, dir, &["b", "o", "n"], "3-frappe")?;
    let n = changed(&typed, &after);
    check(n > 50 && n < 20_000, || {
        format!("après la relance du pilote, la frappe a changé {n} points : clavier perdu")
    })?;
    machine.mouse_move(NUDGE.0, NUDGE.1)?;
    let moved = still(machine, dir, "4-curseur")?;
    let n = changed(&moved, &typed);
    check(n > 0 && n < 2_000, || {
        format!("après la relance du pilote, la souris a changé {n} points : pas un curseur")
    })?;
    // Un seul échec annoncé, celui du pilote tué ; le bureau ne l'a jamais
    // tenu pour muet.
    let log = machine.log();
    let killed = "ps2: FAILED killed by the scenario";
    check(failures(&log, rig) == 1 && log.contains(killed), || {
        format!("échec annoncé dans le journal :\n{log}")
    })?;
    check(
        !log.contains("driver silent") && !log.contains("panic"),
        || format!("le bureau a perdu son pilote ou paniqué :\n{log}"),
    )
}

/// Délai laissé au bureau pour relire le pilote PS/2 relancé.
const RESTART_PAUSE: Duration = Duration::from_secs(1);
/// Délai accordé à la machine pour s'éteindre après la demande.
const POWER_OFF_TIMEOUT: Duration = Duration::from_secs(15);

/// Demande l'arrêt : Silex + Maj + Q (Q d'AZERTY : la touche que le
/// moniteur de QEMU appelle `a`) ouvre la confirmation « Éteindre » de
/// Jaspe 0.71.0, où « Annuler » a le focus ; Tab puis Entrée choisissent
/// « Éteindre ». La confirmation est attendue à l'écran avant Tab.
fn ask_power_off(machine: &mut Machine) -> io::Result<()> {
    let before = machine.settled()?;
    machine.key("meta_l-shift-a")?;
    let asked = changed_from(machine, &before)?;
    check(asked != before, || {
        "Silex + Maj + Q n'a pas ouvert la confirmation d'arrêt".to_string()
    })?;
    machine.key("tab")?;
    machine.key("ret")
}

/// L'arrêt : Silex + Maj + Q puis « Éteindre », comme le bouton d'arrêt du
/// panneau, éteint la machine (QEMU finit de lui-même, par l'arrêt ACPI).
fn power_off(machine: &mut Machine, dir: &Path, rig: &Rig) -> io::Result<()> {
    let shown = desktop_shown(machine, rig)?;
    save(dir, "1-avant-l-arret", &shown)?;
    let log = machine.log();
    check(log.contains("power: off by ACPI S5"), || {
        format!("le noyau n'annonce pas d'arrêt ACPI :\n{log}")
    })?;
    ask_power_off(machine)?;
    machine.wait_exit(POWER_OFF_TIMEOUT)?;
    let log = machine.log();
    check(log.contains("bureau: power off asked"), || {
        format!("la machine s'est arrêtée sans que le bureau l'ait demandé :\n{log}")
    })?;
    // Avant la machine, `arret` fait éteindre la carte Wi-Fi ; ici, pas
    // de carte : le pilote le dit.
    check(log.contains("arret: no wifi card to switch off"), || {
        format!("`arret` n'a pas fait éteindre la carte Wi-Fi :\n{log}")
    })?;
    // Une seule ligne d'arrêt : la demande, sans refus derrière.
    let lines = log.matches("bureau: power off ").count();
    check(lines == 1, || {
        format!("l'arrêt demandé a été refusé :\n{log}")
    })?;
    check(failures(&log, rig) == 0 && !log.contains("panic"), || {
        format!("échec annoncé dans le journal :\n{log}")
    })
}

/// Machine sans contrôleur i8042 : le bureau s'affiche quand même, dans un
/// délai borné, et un bandeau dit que clavier et souris manquent.
fn no_controller(machine: &mut Machine, dir: &Path, rig: &Rig) -> io::Result<()> {
    machine.wait_for("bureau: screen mapped", boot_timeout(rig))?;
    machine.wait_for("bureau: first frame", SILENT_CONTROLLER_TIMEOUT)?;
    let shown = desktop_shown(machine, rig)?;
    save(dir, "bureau-sans-ps2", &shown)?;
    let log = machine.log();
    // Le pilote reste en vie sans contrôleur et dit n'avoir rien trouvé.
    for line in [
        "ps2: no controller (",
        "xhci: no controller, serving no device",
        "bureau: input drivers read",
        "bureau: ps2 driver: no keyboard, no pointer",
        "bureau: usb driver: no keyboard, no pointer",
        "bureau: no keyboard, no pointer",
    ] {
        check(log.contains(line), || {
            format!("« {line} » absent du journal")
        })?;
    }
    let share = band_share(&shown);
    check((500..1000).contains(&share), || {
        format!("pas de bandeau lisible : {share} ‰ des dernières lignes à sa couleur de fond")
    })?;
    let colors = shown.colors(64);
    check(colors >= 64, || {
        format!("l'écran n'a que {colors} couleurs : pas un bureau au-dessus du bandeau")
    })
}

/// Attend que le bureau ait trouvé clavier et souris par le pilote USB,
/// seul pilote à en avoir sur cette machine sans contrôleur i8042.
fn usb_found(machine: &mut Machine, rig: &Rig) -> io::Result<()> {
    machine.wait_for(
        "bureau: usb driver: keyboard and pointer present",
        boot_timeout(rig),
    )?;
    machine.wait_for("bureau: first frame", SILENT_CONTROLLER_TIMEOUT)?;
    let log = machine.log();
    for line in [
        "xhci: controller at ",
        "given to class 0c.03.30",
        "xhci: port ",
        ": keyboard",
        ": mouse",
        "ps2: no controller (",
        "bureau: ps2 driver: no keyboard, no pointer",
    ] {
        check(log.contains(line), || {
            format!("« {line} » absent du journal :\n{log}")
        })?;
    }
    Ok(())
}

/// Souris USB, sans contrôleur PS/2 : le scénario de la souris, tel quel.
fn usb_mouse(machine: &mut Machine, dir: &Path, rig: &Rig) -> io::Result<()> {
    usb_found(machine, rig)?;
    mouse(machine, dir, rig)
}

/// Clavier USB, sans contrôleur PS/2 : le scénario du clavier seul, tel
/// quel.
fn usb_keyboard(machine: &mut Machine, dir: &Path, rig: &Rig) -> io::Result<()> {
    usb_found(machine, rig)?;
    keyboard_only(machine, dir, rig)
}

/// Touche Silex seule : elle ouvre (ou ferme) le lanceur.
const LAUNCHER_KEY: &str = "meta_l";

/// Découpe `keys` après chaque touche Silex seule suivie d'autres touches :
/// le lanceur doit être à l'écran avant que la suite le change.
fn launcher_steps<'a>(keys: &'a [&'a str]) -> Vec<&'a [&'a str]> {
    let mut steps = Vec::new();
    let mut start = 0;
    for (i, key) in keys.iter().enumerate() {
        if *key == LAUNCHER_KEY && i + 1 < keys.len() {
            steps.push(&keys[start..=i]);
            start = i + 1;
        }
    }
    steps.push(&keys[start..]);
    steps
}

/// Capture l'écran au repos après les touches `keys`, et la garde sous
/// `name`. Quand la touche Silex ouvre le lanceur au milieu des touches,
/// chaque morceau attend que l'écran ait changé ([`KEYS_TIMEOUT`] au plus) :
/// sans KVM, en grand écran, le lanceur peut rester immobile plus longtemps
/// que ce que `settled` attend, avant que la touche suivante soit traitée.
fn after_keys(machine: &mut Machine, dir: &Path, keys: &[&str], name: &str) -> io::Result<Picture> {
    let steps = launcher_steps(keys);
    let mut picture = if steps.len() > 1 {
        Some(machine.settled()?)
    } else {
        None
    };
    for step in steps {
        for key in step {
            machine.key(key)?;
        }
        let deadline = std::time::Instant::now() + KEYS_TIMEOUT;
        picture = Some(loop {
            let next = machine.settled()?;
            let moved_on = picture.as_ref().is_none_or(|before| *before != next);
            if moved_on || std::time::Instant::now() >= deadline {
                break next;
            }
        });
    }
    let picture = picture.ok_or_else(|| refuse("aucune touche".into()))?;
    save(dir, name, &picture)?;
    Ok(picture)
}

/// Délai accordé à l'écran pour montrer l'effet de touches : sans KVM, un
/// grand écran se redessine en plusieurs secondes.
const KEYS_TIMEOUT: Duration = Duration::from_secs(30);

/// Comme [`after_keys`], mais capture de nouveau l'écran stable tant que
/// `done` ne le reconnaît pas, [`KEYS_TIMEOUT`] au plus ; rend la dernière
/// capture, que l'appelant juge.
fn after_keys_until(
    machine: &mut Machine,
    dir: &Path,
    keys: &[&str],
    name: &str,
    done: impl Fn(&Picture) -> bool,
) -> io::Result<Picture> {
    for key in keys {
        machine.key(key)?;
    }
    // Une seule échéance, captures comprises.
    let deadline = std::time::Instant::now() + KEYS_TIMEOUT;
    let picture = loop {
        let picture = machine.settled_until(deadline)?;
        if done(&picture) || std::time::Instant::now() >= deadline {
            break picture;
        }
    };
    save(dir, name, &picture)?;
    Ok(picture)
}

/// Palier b : la touche Silex ouvre le lanceur, Échap le ferme, Entrée
/// lance Notes, la frappe arrive dans son champ, la flèche choisit
/// « À propos ».
fn keyboard(machine: &mut Machine, dir: &Path, rig: &Rig) -> io::Result<()> {
    let base = desktop_shown(machine, rig)?;
    save(dir, "1-bureau", &base)?;
    let total = u64::from(base.width) * u64::from(base.height);
    let changed = |a: &Picture, b: &Picture| a.changed(b).unwrap_or(u64::MAX);

    let launcher = after_keys(machine, dir, &["meta_l"], "2-lanceur")?;
    let n = changed(&launcher, &base);
    check(n > total / 4, || {
        format!("la touche Silex n'a changé que {n} points : pas de lanceur plein écran")
    })?;

    let closed = after_keys(machine, dir, &["esc"], "3-lanceur-ferme")?;
    let n = changed(&closed, &base);
    check(n == 0, || format!("Échap laisse {n} points du lanceur"))?;

    let notes = after_keys(machine, dir, &["meta_l", "ret"], "4-notes")?;
    let n = changed(&notes, &base);
    check(n > 10_000 && n < total / 2, || {
        format!("Entrée dans le lanceur a changé {n} points : pas une fenêtre")
    })?;

    let typed = after_keys(
        machine,
        dir,
        &["b", "o", "n", "j", "o", "u", "r"],
        "5-frappe",
    )?;
    let n = changed(&typed, &notes);
    let k = u64::from(scale(rig));
    check(n > 100 && n < 20_000 * k * k, || {
        format!("la frappe a changé {n} points : pas un mot dans un champ")
    })?;

    let about = after_keys(machine, dir, &["meta_l", "right", "ret"], "6-a-propos")?;
    let n = changed(&about, &typed);
    check(n > 10_000 && n < total / 2, || {
        format!("la seconde application a changé {n} points : pas une fenêtre de plus")
    })?;
    let log = machine.log();
    check(failures(&log, rig) == 0 && !log.contains("panic"), || {
        format!("échec annoncé dans le journal :\n{log}")
    })
}

/// Notes enregistre dans un fichier : une ligne écrite, Ctrl + S, un nom ;
/// la fenêtre fermée, le fichier est rouvert depuis l'explorateur et la
/// ligne relue est, point pour point, celle qui avait été écrite. Les
/// fenêtres sont agrandies : leur contenu est au même endroit d'une
/// ouverture à l'autre.
fn notes(machine: &mut Machine, dir: &Path, rig: &Rig) -> io::Result<()> {
    let base = desktop_shown(machine, rig)?;
    save(dir, "1-bureau", &base)?;
    check(machine.log().contains(MEMORY_SERVING), || {
        format!("« {MEMORY_SERVING} » absent du journal")
    })?;
    let empty = after_keys(machine, dir, &["meta_l", "ret", "meta_l-ret"], "2-notes")?;
    let written = after_keys(
        machine,
        dir,
        &["b", "o", "n", "j", "o", "u", "r", "ret"],
        "3-ligne-ecrite",
    )?;
    // Le nom du document (« Sans titre (modifié) ») et la ligne ajoutée.
    let area = written
        .changed_box(&empty)
        .ok_or_else(|| refuse("écrire une ligne n'a rien changé".into()))?;
    let inside = |a: &Picture, b: &Picture| a.changed_in(b, area).unwrap_or(u64::MAX);
    // Ctrl + S, « essai.txt », Entrée.
    machine.key("ctrl-s")?;
    let saved = after_keys(machine, dir, &ESSAI_TXT, "4-enregistre")?;
    let n = inside(&saved, &written);
    check(n > 20, || {
        format!("enregistrer n'a changé que {n} points du nom du document")
    })?;
    // Notes fermée ; l'explorateur, dernière entrée : le fichier (les
    // dossiers d'abord, « Bienvenue.txt » avant « essai.txt »).
    machine.key("meta_l-a")?;
    let mut list = OPEN_FILES.to_vec();
    list.push("end");
    let listed = after_keys(machine, dir, &list, "5-explorateur")?;
    let n = listed.changed(&base).unwrap_or(u64::MAX);
    check(n > 10_000, || {
        format!("le lanceur a changé {n} points : pas la fenêtre de l'explorateur")
    })?;
    let reopened = after_keys(machine, dir, &["ret", "meta_l-ret"], "6-rouvert")?;
    let n = inside(&reopened, &saved);
    check(n == 0, || {
        format!("le document rouvert diffère de {n} points de celui qui a été enregistré")
    })?;
    let n = inside(&reopened, &empty);
    check(n > 100, || {
        format!("le document rouvert ne diffère que de {n} points d'un document vide")
    })?;
    let log = machine.log();
    check(failures(&log, rig) == 0 && !log.contains("panic"), || {
        format!("échec annoncé dans le journal :\n{log}")
    })
}

/// « essai.txt » sur un clavier lu en AZERTY (la touche Q donne « a », Maj +
/// virgule le point), puis Entrée.
const ESSAI_TXT: [&str; 10] = ["e", "s", "s", "q", "i", "shift-comma", "t", "x", "t", "ret"];

/// Notes ne perd pas un texte sans le demander, et l'arrêt attend la
/// réponse : Silex + Maj + Q devant un texte modifié pose la question, la
/// machine reste allumée et le bureau ne demande pas l'arrêt ; « Ne pas
/// enregistrer » (Tab, Entrée) ferme Notes, et l'arrêt redemandé éteint.
fn notes_question(machine: &mut Machine, dir: &Path, rig: &Rig) -> io::Result<()> {
    let base = desktop_shown(machine, rig)?;
    save(dir, "1-bureau", &base)?;
    let changed = |a: &Picture, b: &Picture| a.changed(b).unwrap_or(u64::MAX);
    let written = after_keys(
        machine,
        dir,
        &["meta_l", "ret", "b", "o", "n", "j", "o", "u", "r", "ret"],
        "2-texte-modifie",
    )?;
    ask_power_off(machine)?;
    let asked = changed_from(machine, &written)?;
    save(dir, "3-question", &asked)?;
    let n = changed(&asked, &written);
    check(n > 100, || {
        format!("demander l'arrêt n'a changé que {n} points : pas de question")
    })?;
    check(machine.wait_exit(QUESTION_HOLD).is_err(), || {
        "la machine s'est éteinte devant un texte modifié".to_string()
    })?;
    let log = machine.log();
    check(!log.contains("bureau: power off "), || {
        format!("le bureau a demandé l'arrêt malgré la question :\n{log}")
    })?;
    // « Ne pas enregistrer » : la fenêtre se ferme, rien ne s'éteint seul.
    let closed = after_keys(machine, dir, &["tab", "ret"], "4-notes-fermee")?;
    let n = changed(&closed, &asked);
    check(n > 10_000, || {
        format!("répondre n'a changé que {n} points : la fenêtre est restée")
    })?;
    check(machine.wait_exit(QUESTION_HOLD).is_err(), || {
        "l'arrêt a repris seul après la réponse".to_string()
    })?;
    ask_power_off(machine)?;
    machine.wait_exit(POWER_OFF_TIMEOUT)?;
    let log = machine.log();
    let lines = log.matches("bureau: power off ").count();
    check(
        lines == 1 && log.contains("bureau: power off asked"),
        || format!("l'arrêt redemandé n'a pas été demandé une fois au noyau :\n{log}"),
    )?;
    check(failures(&log, rig) == 0 && !log.contains("panic"), || {
        format!("échec annoncé dans le journal :\n{log}")
    })
}

/// Temps laissé à une machine pour s'éteindre à tort.
const QUESTION_HOLD: Duration = Duration::from_secs(3);
/// Délai accordé au bureau d'essai pour remplir le volume de fichiers.
const FILL_TIMEOUT: Duration = Duration::from_secs(120);

/// Volume plein pendant un enregistrement (image d'essai : créer le dossier
/// « essai-plein » remplit le volume) : Notes dit que rien n'est enregistré,
/// le texte reste « modifié », et le fichier rouvert depuis l'explorateur
/// porte l'ancien texte, au point près.
fn notes_full(machine: &mut Machine, dir: &Path, rig: &Rig) -> io::Result<()> {
    let base = desktop_shown(machine, rig)?;
    save(dir, "1-bureau", &base)?;
    let changed = |a: &Picture, b: &Picture| a.changed(b).unwrap_or(u64::MAX);
    let line = "bureau: TEST BUILD: bureau essai-plein";
    check(machine.log().contains(line), || {
        format!("« {line} » absent du journal : pas l'image d'essai")
    })?;
    let empty = after_keys(machine, dir, &["meta_l", "ret", "meta_l-ret"], "2-notes")?;
    let written = after_keys(
        machine,
        dir,
        &["b", "o", "n", "j", "o", "u", "r", "ret"],
        "3-ligne-ecrite",
    )?;
    let area = written
        .changed_box(&empty)
        .ok_or_else(|| refuse("écrire une ligne n'a rien changé".into()))?;
    let inside = |a: &Picture, b: &Picture| a.changed_in(b, area).unwrap_or(u64::MAX);
    machine.key("ctrl-s")?;
    let saved = after_keys(machine, dir, &ESSAI_TXT, "4-enregistre")?;
    let n = inside(&saved, &written);
    check(n > 20, || {
        format!("enregistrer n'a changé que {n} points du nom du document")
    })?;

    // L'explorateur, Ctrl + Maj + N, « essai-plein » (6 donne « - ») : le
    // bureau d'essai remplit le volume, puis le dossier est refusé.
    for key in OPEN_FILES {
        machine.key(key)?;
    }
    let name = [
        "ctrl-shift-n",
        "e",
        "s",
        "s",
        "q",
        "i",
        "6",
        "p",
        "l",
        "e",
        "i",
        "n",
    ];
    let named = after_keys(machine, dir, &name, "5-nom-du-dossier")?;
    machine.key("ret")?;
    let end = std::time::Instant::now() + FILL_TIMEOUT;
    let full = loop {
        let now = machine.settled()?;
        if changed(&now, &named) > 20 {
            break now;
        }
        check(std::time::Instant::now() < end, || {
            "le volume n'est pas plein après deux minutes : rien n'a changé à l'écran".to_string()
        })?;
        std::thread::sleep(Duration::from_secs(1));
    };
    save(dir, "6-volume-plein", &full)?;

    // L'explorateur fermé, Notes a le clavier : une ligne de plus, Ctrl + S.
    let modified = after_keys(
        machine,
        dir,
        &["meta_l-a", "p", "l", "u", "s", "ret"],
        "7-ligne-de-plus",
    )?;
    let n = inside(&modified, &saved);
    check(n > 20, || {
        format!("une ligne de plus n'a changé que {n} points du nom du document")
    })?;
    let refused = after_keys(machine, dir, &["ctrl-s"], "8-pas-enregistre")?;
    let n = inside(&refused, &modified);
    check(n == 0, || {
        format!("après l'enregistrement refusé, le document n'est plus dit modifié ({n} points)")
    })?;
    let n = changed(&refused, &modified);
    check(n > 20, || {
        format!("l'enregistrement refusé n'a changé que {n} points : rien n'est dit")
    })?;
    // Fermer : la question ; « Ne pas enregistrer » (Tab, Entrée).
    let asked = after_keys(machine, dir, &["meta_l-a"], "9-question")?;
    let n = changed(&asked, &refused);
    check(n > 100, || {
        format!("fermer un texte modifié n'a changé que {n} points : pas de question")
    })?;
    machine.key("tab")?;
    machine.key("ret")?;
    // Le fichier rouvert depuis l'explorateur : l'ancien texte.
    let mut list = OPEN_FILES.to_vec();
    list.extend(["end", "ret", "meta_l-ret"]);
    let reopened = after_keys(machine, dir, &list, "10-rouvert")?;
    let n = inside(&reopened, &saved);
    check(n == 0, || {
        format!("le fichier rouvert diffère de {n} points du premier enregistrement")
    })?;
    let n = changed(&reopened, &refused);
    check(n > 100, || {
        format!("le fichier rouvert ne diffère que de {n} points du texte refusé")
    })?;
    let log = machine.log();
    check(failures(&log, rig) == 0 && !log.contains("panic"), || {
        format!("échec annoncé dans le journal :\n{log}")
    })
}

/// Touches qui ouvrent « Fichiers », troisième application du lanceur.
const OPEN_FILES: [&str; 4] = ["meta_l", "right", "right", "ret"];
/// Touches qui ouvrent « Matériel », quatrième application du lanceur.
const OPEN_HARDWARE: [&str; 5] = ["meta_l", "right", "right", "right", "ret"];

/// L'explorateur au clavier, sur le service de fichiers d'Ardoise : un
/// dossier créé, un fichier créé dedans, le dossier personnel relu auprès
/// du service, un fichier d'accueil lu.
fn files(machine: &mut Machine, dir: &Path, rig: &Rig) -> io::Result<()> {
    let base = desktop_shown(machine, rig)?;
    save(dir, "1-bureau", &base)?;
    let total = u64::from(base.width) * u64::from(base.height);
    let changed = |a: &Picture, b: &Picture| a.changed(b).unwrap_or(u64::MAX);
    check(machine.log().contains(MEMORY_SERVING), || {
        format!("« {MEMORY_SERVING} » absent du journal")
    })?;

    let explorer = after_keys(machine, dir, &OPEN_FILES, "2-fichiers")?;
    let n = changed(&explorer, &base);
    check(n > 10_000 && n < total / 2, || {
        format!("le lanceur a changé {n} points : pas la fenêtre de l'explorateur")
    })?;

    // Ctrl + Maj + N, « essai » (clavier lu en AZERTY : la touche Q donne
    // « a »), Entrée : le dossier paraît dans la liste, choisi.
    let folder = ["ctrl-shift-n", "e", "s", "s", "q", "i", "ret"];
    let created = after_keys(machine, dir, &folder, "3-dossier-cree")?;
    let n = changed(&created, &explorer);
    check(n > 100 && n < total / 4, || {
        format!("créer un dossier a changé {n} points : pas une ligne de plus")
    })?;

    let inside = after_keys(machine, dir, &["ret"], "4-dans-le-dossier")?;
    let n = changed(&inside, &created);
    check(n > 100, || {
        format!("ouvrir le dossier créé a changé {n} points : la liste n'a pas changé")
    })?;

    let file = after_keys(
        machine,
        dir,
        &["ctrl-n", "n", "o", "t", "e", "ret"],
        "5-fichier-cree",
    )?;
    let n = changed(&file, &inside);
    check(n > 100, || {
        format!("créer un fichier a changé {n} points : pas une ligne de plus")
    })?;

    // Retour au dossier personnel, première entrée choisie ; puis un aller
    // et retour dans « Documents » : le dossier personnel est redemandé au
    // service, et il porte toujours le dossier créé.
    let up = after_keys(machine, dir, &["backspace", "home"], "6-remonte")?;
    let n = changed(&up, &explorer);
    check(n > 100, || {
        format!("le dossier personnel n'a changé que de {n} points : le dossier créé n'y est pas")
    })?;
    let again = after_keys(machine, dir, &["ret", "backspace", "home"], "7-relu")?;
    let n = changed(&again, &up);
    check(n == 0, || {
        format!("le dossier personnel relu diffère de {n} points")
    })?;

    let read = after_keys(machine, dir, &["end", "ret"], "8-fichier-lu")?;
    let n = changed(&read, &again);
    check(n > 1_000, || {
        format!("lire le fichier d'accueil a changé {n} points : pas un texte")
    })?;
    let log = machine.log();
    check(failures(&log, rig) == 0 && !log.contains("panic"), || {
        format!("échec annoncé dans le journal :\n{log}")
    })
}

/// Une copie qui dépasse la part de place du client (image d'essai :
/// créer le dossier « essai-quota » l'épuise, `FillOnDemand`) : l'explorateur
/// dit le refus (la phrase du quota, Jaspe 0.68.0), défait ce qu'il avait
/// commencé, ne panique pas et répond encore au clavier.
fn copy_quota(machine: &mut Machine, dir: &Path, rig: &Rig) -> io::Result<()> {
    let base = desktop_shown(machine, rig)?;
    save(dir, "1-bureau", &base)?;
    let changed = |a: &Picture, b: &Picture| a.changed(b).unwrap_or(u64::MAX);
    let line = "bureau: TEST BUILD: bureau essai-plein";
    check(machine.log().contains(line), || {
        format!("« {line} » absent du journal : pas l'image d'essai")
    })?;
    let explorer = after_keys(machine, dir, &OPEN_FILES, "2-fichiers")?;
    // Ctrl + Maj + N, « essai-quota » (clavier lu en AZERTY : « a » est sur
    // la touche Q, « q » sur la touche A, « - » sur la touche 6), Entrée :
    // le dossier est créé, et la part de place est épuisée.
    let name = [
        "ctrl-shift-n",
        "e",
        "s",
        "s",
        "q",
        "i",
        "6",
        "a",
        "u",
        "o",
        "t",
        "q",
    ];
    let named = after_keys(machine, dir, &name, "3-nom-du-dossier")?;
    let created = after_keys(machine, dir, &["ret"], "4-dossier-cree")?;
    let n = changed(&created, &named);
    check(n > 20, || {
        format!("créer le dossier d'essai n'a changé que {n} points : pas dans la liste")
    })?;
    let n = changed(&created, &explorer);
    check(n > 100, || {
        format!("le dossier d'essai n'a changé que {n} points de la liste")
    })?;
    // Le premier dossier choisi (Documents) : copier, coller. La copie crée
    // « Documents (copie) » ; le service dit que la part est épuisée.
    let first = after_keys(machine, dir, &["home"], "5-premier")?;
    machine.key("ctrl-c")?;
    let pasted = after_keys(machine, dir, &["ctrl-v"], "6-refus")?;
    let n = changed(&pasted, &first);
    check(n > 20, || {
        format!("coller au-delà du quota n'a changé que {n} points : rien n'est dit")
    })?;
    // Rien n'est resté de la copie : relire le dossier personnel (entrer
    // dans le premier dossier, en sortir) rend la liste d'avant.
    let again = after_keys(machine, dir, &["ret", "backspace", "home"], "7-relu")?;
    let n = changed(&again, &first);
    check(n == 0, || {
        format!("le dossier relu diffère de {n} points : la copie refusée a laissé quelque chose")
    })?;
    // L'explorateur répond encore.
    let alive = after_keys(machine, dir, &["down"], "8-repond")?;
    let n = changed(&alive, &again);
    check(n > 0, || {
        "l'explorateur ne répond plus après le refus".to_string()
    })?;
    let log = machine.log();
    check(failures(&log, rig) == 0 && !log.contains("panic"), || {
        format!("échec annoncé dans le journal :\n{log}")
    })
}

/// « Matériel » au clavier : la fenêtre, sa liste qui défile, et le
/// service d'inventaire de Quartz qui dit avoir des lignes.
fn hardware(machine: &mut Machine, dir: &Path, rig: &Rig) -> io::Result<()> {
    let base = desktop_shown(machine, rig)?;
    save(dir, "1-bureau", &base)?;
    let total = u64::from(base.width) * u64::from(base.height);
    let changed = |a: &Picture, b: &Picture| a.changed(b).unwrap_or(u64::MAX);
    let log = machine.log();
    check(
        log.contains("inventory: ") && log.contains(" lines"),
        || format!("le service d'inventaire n'a pas dit ses lignes :\n{log}"),
    )?;

    let shown = after_keys(machine, dir, &OPEN_HARDWARE, "2-materiel")?;
    let n = changed(&shown, &base);
    check(n > 10_000 && n < total / 2, || {
        format!("le lanceur a changé {n} points : pas la fenêtre de l'inventaire")
    })?;
    let end = after_keys(machine, dir, &["end"], "3-fin-de-liste")?;
    let n = changed(&end, &shown);
    check(n > 1_000, || {
        format!("Fin a changé {n} points : la liste ne tient pas plus que la fenêtre")
    })?;
    let log = machine.log();
    check(failures(&log, rig) == 0 && !log.contains("panic"), || {
        format!("échec annoncé dans le journal :\n{log}")
    })
}

/// Matériel sur une machine à disque NVMe, clavier et souris USB : ses
/// sections Disques, Périphériques USB et Micrologiciel sont remplies. Le
/// bureau dit au journal combien de lignes chacune a reçues, jamais leur
/// contenu ; les numéros de série du disque et de la machine de QEMU ne sont
/// dans aucune ligne du journal ([`discret::journal`]).
fn hardware_filled(machine: &mut Machine, dir: &Path, rig: &Rig) -> io::Result<()> {
    let base = desktop_shown(machine, rig)?;
    save(dir, "1-bureau", &base)?;
    usb_found(machine, rig)?;
    machine.wait_for(FIRMWARE_READ, boot_timeout(rig))?;
    after_keys(machine, dir, &OPEN_HARDWARE, "2-materiel")?;
    machine.wait_for(HARDWARE_FILLED, keys_timeout(rig))?;
    after_keys(machine, dir, &["end"], "3-fin-de-liste")?;
    let log = machine.log();
    check(!failed(&log, rig) && !panicked(&log), || {
        format!("échec annoncé dans le journal :\n{log}")
    })
}

/// `materiel` a lu le fabricant et la version du micrologiciel (OVMF).
const FIRMWARE_READ: &str = "materiel: firmware vendor and version read, nothing else kept";
/// Un disque, le clavier et la souris USB de la machine, et les deux lignes
/// du micrologiciel.
const HARDWARE_FILLED: &str = "bureau: hardware shown: disk lines 1, usb lines 2, firmware lines 2";

/// Mort du service de fichiers (image d'essai) : il meurt quand
/// l'explorateur lit le fichier `essai-mort`, `init` le relance avec un
/// volume neuf, le bureau reste et l'explorateur retrouve le dossier
/// personnel d'origine.
fn files_death(machine: &mut Machine, dir: &Path, rig: &Rig) -> io::Result<()> {
    let base = desktop_shown(machine, rig)?;
    let changed = |a: &Picture, b: &Picture| a.changed(b).unwrap_or(u64::MAX);
    for key in OPEN_FILES {
        machine.key(key)?;
    }
    // Référence : le dossier personnel relu après un aller et retour.
    let home = after_keys(machine, dir, &["ret", "backspace", "home"], "1-fichiers")?;
    let n = changed(&home, &base);
    check(n > 10_000, || {
        format!("le lanceur a changé {n} points : pas la fenêtre de l'explorateur")
    })?;

    // « essai-mort » sur un clavier lu en AZERTY : Q pour « a », 6 pour
    // « - », la touche à droite de L pour « m ».
    let name = [
        "ctrl-n",
        "e",
        "s",
        "s",
        "q",
        "i",
        "6",
        "semicolon",
        "o",
        "r",
        "t",
        "ret",
    ];
    let created = after_keys(machine, dir, &name, "2-fichier-cree")?;
    let n = changed(&created, &home);
    check(n > 100, || {
        format!("créer le fichier a changé {n} points : pas une ligne de plus")
    })?;

    // Le lire demande ses métadonnées : le service meurt, `init` le relance.
    machine.key("ret")?;
    machine.wait_for("init: memoire exited", Duration::from_secs(20))?;
    let deadline = std::time::Instant::now() + Duration::from_secs(20);
    while machine.log().matches(MEMORY_SERVING).count() < 2 {
        check(std::time::Instant::now() < deadline, || {
            "le service de fichiers relancé ne sert pas".to_string()
        })?;
        std::thread::sleep(Duration::from_millis(100));
    }
    let after = still(machine, dir, "3-service-relance")?;
    check(after.colors(64) >= 64, || {
        "après la mort du service, l'écran n'est plus un bureau".to_string()
    })?;

    // Le volume est neuf : le dossier personnel relu est celui du début.
    let again = after_keys(
        machine,
        dir,
        &["backspace", "home", "ret", "backspace", "home"],
        "4-relu",
    )?;
    let n = changed(&again, &home);
    check(n == 0, || {
        format!("après la relance, le dossier personnel diffère de {n} points de celui du début")
    })?;
    let log = machine.log();
    let killed = "memoire: FAILED killed by the scenario";
    check(failures(&log, rig) == 1 && log.contains(killed), || {
        format!("un autre échec que celui du service tué :\n{log}")
    })?;
    check(!log.contains("panic"), || format!("panique :\n{log}"))
}

/// Pas d'un déplacement au clavier (`jaspe_desktop::KEY_STEP`), en points.
const KEY_STEP: u32 = 32;
/// Déplacements joués par le scénario `clavier-seul` : vers la droite,
/// puis vers le bas.
const KEY_MOVES: (u32, u32) = (3, 2);

/// Vrai si `(x, y)` est sous le dessin du pointeur, posé au milieu de
/// l'écran tant qu'aucune souris n'a bougé.
fn under_cursor(rig: &Rig, x: u32, y: u32) -> bool {
    let (cx, cy) = (rig.width / 2, rig.height / 2);
    let k = scale(rig);
    (cx..cx + CURSOR.0 * k).contains(&x) && (cy..cy + CURSOR.1 * k).contains(&y)
}

/// Points de la fenêtre de `window` qui ne sont pas, dans `moved`, à la
/// place où les déplacements de `clavier-seul` doivent l'avoir mise.
fn misplaced(rig: &Rig, window: &Picture, moved: &Picture) -> u32 {
    let k = scale(rig);
    let (dx, dy) = (KEY_MOVES.0 * KEY_STEP * k, KEY_MOVES.1 * KEY_STEP * k);
    let (x0, y0, x1, y1) = window_inside(rig);
    let mut wrong = 0u32;
    for y in y0..y1 {
        for x in x0..x1 {
            if under_cursor(rig, x, y) || under_cursor(rig, x + dx, y + dy) {
                continue;
            }
            wrong += u32::from(moved.pixel(x + dx, y + dy) != window.pixel(x, y));
        }
    }
    wrong
}

/// Le bureau sans souris : la touche Silex tenue, les flèches déplacent la
/// fenêtre qui a le clavier et Q la ferme ; la touche Silex relâchée après
/// un accord n'ouvre pas le lanceur. Aucun événement de souris n'est
/// envoyé.
fn keyboard_only(machine: &mut Machine, dir: &Path, rig: &Rig) -> io::Result<()> {
    let base = desktop_shown(machine, rig)?;
    let changed = |a: &Picture, b: &Picture| a.changed(b).unwrap_or(u64::MAX);
    // Chaque pas attend l'écran qu'il doit produire : sans KVM, en grand
    // écran, le lanceur peut rester immobile plus longtemps que ce que
    // `settled` attend avant qu'Entrée soit traitée.
    let launcher = after_keys_until(machine, dir, &["meta_l"], "1-lanceur", |p| {
        changed(p, &base) > 10_000
    })?;
    let window = after_keys_until(machine, dir, &["ret"], "1-fenetre", |p| {
        changed(p, &launcher) > 10_000 && changed(p, &base) > 10_000
    })?;
    let n = changed(&window, &base);
    check(n > 10_000, || {
        format!("Entrée dans le lanceur a changé {n} points : pas une fenêtre")
    })?;

    let mut keys = vec!["meta_l-right"; KEY_MOVES.0 as usize];
    keys.extend(vec!["meta_l-down"; KEY_MOVES.1 as usize]);
    let moved = after_keys_until(machine, dir, &keys, "2-fenetre-deplacee", |p| {
        misplaced(rig, &window, p) == 0
    })?;
    let wrong = misplaced(rig, &window, &moved);
    let k = scale(rig);
    let (dx, dy) = (KEY_MOVES.0 * KEY_STEP * k, KEY_MOVES.1 * KEY_STEP * k);
    check(wrong == 0, || {
        format!("{wrong} points de la fenêtre ne sont pas ({dx}, {dy}) plus loin après les flèches")
    })?;
    // L'ancienne place n'est pas comparée au bureau d'avant : la fenêtre
    // « À propos » qui s'y trouve n'a plus le clavier et se dessine
    // autrement. La fermeture, plus bas, rend l'écran d'avant au point près.
    // Le bureau lit le clavier en AZERTY : sa touche Q est celle que le
    // moniteur de QEMU, qui nomme les touches à l'américaine, appelle `a`.
    let closed = after_keys_until(machine, dir, &["meta_l-a"], "3-fenetre-fermee", |p| {
        changed(p, &base) == 0
    })?;
    let n = changed(&closed, &base);
    check(n == 0, || {
        format!("après Silex + Q, {n} points diffèrent du bureau d'avant la fenêtre")
    })?;
    let log = machine.log();
    check(failures(&log, rig) == 0 && !log.contains("panic"), || {
        format!("échec annoncé dans le journal :\n{log}")
    })
}

/// Glisser de la fenêtre, en unités de l'interface, et nombre de déplacements qui le font.
const DRAG: (i32, i32) = (200, 160);
const DRAG_STEPS: i32 = 4;
/// Intérieur de la fenêtre de Notes à son ouverture, hors du curseur
/// avant comme après le glisser : `(x0, y0, x1, y1)`.
const WINDOW_INSIDE: (u32, u32, u32, u32) = (132, 132, 512, 432);

/// [`WINDOW_INSIDE`] en points de l'écran, à l'échelle du bureau.
fn window_inside(rig: &Rig) -> (u32, u32, u32, u32) {
    let k = scale(rig);
    let (x0, y0, x1, y1) = WINDOW_INSIDE;
    (x0 * k, y0 * k, x1 * k, y1 * k)
}

/// Premier déplacement de la souris, en unités de l'interface (droite, bas).
const NUDGE: (i32, i32) = (50, 30);
/// Largeur et hauteur du dessin du pointeur.
const CURSOR: (u32, u32) = (12, 19);
/// Un point de la barre de titre de la fenêtre de Notes à son ouverture :
/// la seconde fenêtre, « À propos » étant ouverte au démarrage (elle
/// s'ouvre au même endroit dans tous les modes éprouvés).
const TITLE_BAR: (i32, i32) = (332, 82);

/// Capture l'écran au repos et la garde sous `name`.
fn still(machine: &mut Machine, dir: &Path, name: &str) -> io::Result<Picture> {
    let picture = machine.settled()?;
    save(dir, name, &picture)?;
    Ok(picture)
}

/// Palier c : le curseur suit la souris, un glisser de la barre de titre
/// déplace la fenêtre, un clic sur son bouton la ferme.
fn mouse(machine: &mut Machine, dir: &Path, rig: &Rig) -> io::Result<()> {
    let base = desktop_shown(machine, rig)?;
    let changed = |a: &Picture, b: &Picture| a.changed(b).unwrap_or(u64::MAX);
    let window = after_keys(machine, dir, &["meta_l", "ret"], "1-fenetre")?;

    // Le pointeur part du milieu de l'écran.
    // La souris compte en unités de l'interface : un pas vaut `k` points.
    let k = scale(rig);
    let (ki, kk) = (k.cast_signed(), u64::from(k * k));
    let (cx, cy) = (rig.width / 2, rig.height / 2);
    machine.mouse_move(NUDGE.0, NUDGE.1)?;
    let moved = still(machine, dir, "2-curseur")?;
    let n = changed(&moved, &window);
    check(n > 0 && n < 2_000 * kk, || {
        format!("le déplacement de la souris a changé {n} points : pas un curseur")
    })?;
    let expected = (
        cx,
        cy,
        cx + (NUDGE.0.unsigned_abs() + CURSOR.0) * k,
        cy + (NUDGE.1.unsigned_abs() + CURSOR.1) * k,
    );
    check(moved.changed_box(&window) == Some(expected), || {
        format!(
            "curseur ailleurs qu'attendu (du milieu, {NUDGE:?} plus loin, soit {expected:?}) : {:?}",
            moved.changed_box(&window)
        )
    })?;

    // De là à la barre de titre de la fenêtre, puis glisser.
    let here = (
        cx.cast_signed() / ki + NUDGE.0,
        cy.cast_signed() / ki + NUDGE.1,
    );
    machine.mouse_move(TITLE_BAR.0 - here.0, TITLE_BAR.1 - here.1)?;
    let before = still(machine, dir, "3-sur-la-barre")?;
    machine.mouse_left(true)?;
    for _ in 0..DRAG_STEPS {
        machine.mouse_move(DRAG.0 / DRAG_STEPS, DRAG.1 / DRAG_STEPS)?;
    }
    machine.mouse_left(false)?;
    let dragged = still(machine, dir, "4-fenetre-deplacee")?;
    let (x0, y0, x1, y1) = window_inside(rig);
    let mut wrong = 0u32;
    for y in y0..y1 {
        for x in x0..x1 {
            let there = dragged.pixel(x + DRAG.0.unsigned_abs() * k, y + DRAG.1.unsigned_abs() * k);
            wrong += u32::from(there != before.pixel(x, y));
        }
    }
    check(wrong == 0, || {
        format!("{wrong} points de la fenêtre ne sont pas {DRAG:?} plus loin après le glisser")
    })?;
    let left = dragged.changed_in(&base, (x0, y0, x0 + 100 * k, y0 + 100 * k));
    check(left == Some(0), || {
        format!("l'ancienne place de la fenêtre n'est pas rendue au fond : {left:?} points")
    })?;

    // Clic sur le bouton de fermeture, 190 points à droite sur la barre.
    machine.mouse_move(190, 0)?;
    machine.mouse_left(true)?;
    machine.mouse_left(false)?;
    let closed = still(machine, dir, "5-fenetre-fermee")?;
    let n = changed(&closed, &base);
    check(n < 2_000 * kk, || {
        format!("après le clic de fermeture, {n} points diffèrent du bureau vide")
    })?;
    let log = machine.log();
    check(failures(&log, rig) == 0 && !log.contains("panic"), || {
        format!("échec annoncé dans le journal :\n{log}")
    })
}

/// Joue chaque démarrage du scénario sur le même disque (le journal de
/// chacun gardé sous `serial-<n>.log`), puis juge le disque.
/// Délai accordé au réseau, du bureau à l'écho vérifié : DHCP, nom, TCP.
fn network_timeout(rig: &Rig) -> Duration {
    Duration::from_secs(if rig.kvm { 60 } else { 180 })
}

/// Les serveurs d'essai de l'hôte du scénario du réseau : l'écho TCP et
/// les quatre serveurs HTTPS.
struct TestServers {
    echo: EchoServer,
    https: HttpsServers,
}

impl TestServers {
    fn start() -> io::Result<Self> {
        Ok(Self {
            echo: EchoServer::start()?,
            https: HttpsServers::start()?,
        })
    }

    fn ports(&self) -> NetPorts {
        NetPorts {
            echo: self.echo.port(),
            https: self.https.ports(),
        }
    }

    /// Les deux bouts jugés : ce que les serveurs ont reçu, et la page de
    /// la partie (son jeton) lue par la sonde, dite au journal du premier
    /// démarrage, quand la page doit être servie ; sinon le jugement
    /// `judge` des serveurs HTTPS seul (aucun appelé, ou tous refusés).
    fn check(&self, dir: &Path, judge: Judge) -> io::Result<()> {
        self.echo.check()?;
        self.https.judge(judge)?;
        if judge != Judge::Served {
            return Ok(());
        }
        let log = fs::read_to_string(dir.join("serial-1.log"))?;
        let page = format!("{BODY_PREFIX}{}", self.https.token());
        let line = format!("{HTTPS_PAGE}{} bytes: {page}", page.len() + 1);
        check(log.contains(&line), || {
            format!("« {line} » absent du journal : la page de la partie n'a pas été lue")
        })
    }
}

/// Attente, au plus, de ce que les serveurs de l'hôte doivent avoir vu une
/// fois le scénario fini.
const JUDGED_TIMEOUT: Duration = Duration::from_secs(30);

/// Ce que la sonde écrit quand la page est lue, avant sa taille et sa
/// première ligne.
const HTTPS_PAGE: &str = "reseau: https 10.0.2.100:443 (essai.silex): answer 200, ";
/// Écart toléré entre l'heure de l'hôte et celle que voit Silex.
const CLOCK_SLACK_SECS: u64 = 600;

/// L'heure de Silex dite par la sonde est-elle celle de l'hôte ?
fn clock_checked(log: &str) -> io::Result<()> {
    let host = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let guest = log
        .lines()
        .find_map(|line| line.split("reseau: clock utc ").nth(1))
        .and_then(|rest| rest.trim().parse::<u64>().ok());
    match guest {
        Some(guest) if guest.abs_diff(host) <= CLOCK_SLACK_SECS => Ok(()),
        Some(guest) => Err(refuse(format!(
            "Silex est à {guest} s, l'hôte à {host} s : écart de plus de {CLOCK_SLACK_SECS} s"
        ))),
        None => Err(refuse(format!(
            "heure de Silex absente du journal :\n{log}"
        ))),
    }
}

/// Ce que dit le gestionnaire de réseau sur une machine sans carte virtio.
const NO_NETWORK_CARD: &str = "reseau: no network card";
/// Ce que la sonde dit une fois l'écho revenu, octet pour octet.
const ECHOED: &str = "reseau: tcp echo of 4096 bytes from 10.0.2.100:7 checked";

/// Le réseau : le pilote virtio-net trouve sa carte, le gestionnaire de
/// réseau obtient son adresse du DHCP de l'émulateur, résout `localhost`
/// par son DNS et fait passer 4 096 octets par le serveur d'écho de l'hôte,
/// que l'émulateur fait suivre de 10.0.2.100:7. Le bureau, lui, est là.
fn network(machine: &mut Machine, dir: &Path, rig: &Rig) -> io::Result<()> {
    let shown = desktop_shown(machine, rig)?;
    save(dir, "bureau", &shown)?;
    machine.wait_for(ECHOED, network_timeout(rig))?;
    let log = machine.log();
    for line in [
        "net: virtio-net at ",
        "given to class 02.00.00",
        ", address 52:54:00:xx:xx:xx, link up",
        "reseau: network card 52:54:00:xx:xx:xx",
        "reseau: address 10.0.2.15/24, gateway 10.0.2.2, dns 10.0.2.3",
        "reseau: localhost is 127.0.0.1",
        "reseau: tcp connected to 10.0.2.100:7",
    ] {
        check(log.contains(line), || {
            format!("« {line} » absent du journal :\n{log}")
        })?;
    }
    check(!log.contains("reseau: probe FAILED"), || {
        format!("la sonde a échoué :\n{log}")
    })?;
    // HTTPS : l'heure de l'hôte, la racine d'essai seule, la page lue après
    // la poignée de main, l'expiré, l'autre autorité et le révoqué refusés.
    machine.wait_for("reseau: https probe done", network_timeout(rig))?;
    let log = machine.log();
    clock_checked(&log)?;
    for line in [
        "reseau: https trusts the test root only (",
        "reseau: https 10.0.2.100:443 (essai.silex): handshake done, TLS 1.3, certificate accepted",
        HTTPS_PAGE,
        "reseau: https 10.0.2.100:444 (essai.silex): refused (CertificateExpired)",
        "reseau: https 10.0.2.100:445 (essai.silex): refused (UnknownIssuer)",
        "reseau: https 10.0.2.100:446 (essai.silex): refused (Revoked)",
    ] {
        check(log.contains(line), || {
            format!("« {line} » absent du journal :\n{log}")
        })?;
    }
    check(
        !log.contains("https probe FAILED") && !log.contains(": probe FAILED"),
        || format!("la sonde HTTPS a échoué :\n{log}"),
    )?;
    // Réglages, panneau Réseau (premier de la barre, touche Début) : connecté,
    // l'adresse montrée ; le service l'écrit au journal. Sans disque, réseaux
    // enregistrés et réglages vivent en mémoire, et chacun le dit.
    let opened = after_keys(machine, dir, &OPEN_SETTINGS, "reglages")?;
    let panel = after_keys(machine, dir, &["home"], "reglages-reseau")?;
    let n = panel.changed(&opened).unwrap_or(0);
    check(n > 1_000, || {
        format!("le panneau Réseau n'a changé que {n} points des réglages")
    })?;
    machine.wait_for(PANEL_CONNECTED, network_timeout(rig))?;
    all_said(
        machine,
        rig,
        &[
            "reseau: saved networks kept in memory, lost at shutdown".to_string(),
            "reglages: settings kept in memory, lost at shutdown".to_string(),
            "bureau: settings served by reglagesd".to_string(),
        ],
    )
}

/// Ce que le service réseau écrit quand le panneau Réseau de Réglages
/// montre l'état connecté et l'adresse.
const PANEL_CONNECTED: &str = "reseau: settings panel shown Connected, address 10.0.2.15/24";

/// « Réglages » ouvert du lanceur, cherché par son nom.
const OPEN_SETTINGS: [&str; 5] = ["meta_l", "r", "e", "g", "ret"];

/// Ouvre « Terminal » depuis le lanceur : « nal » ne se trouve que dans
/// son nom (« ter » est aussi dans « Matériel », la recherche ignorant les
/// accents) ; clavier lu en AZERTY, la touche Q donne « a ».
const OPEN_TERMINAL: [&str; 5] = ["meta_l", "n", "q", "l", "ret"];

/// « Terminal » (Jaspe 0.69.0) branché au journal du noyau (capacité
/// `log-read` du bureau, Basalte 0.31.0), ouvert du lanceur dans l'image
/// d'essai. La fenêtre est celle de 80 × 24 cellules ; la session est en
/// lecture seule : une touche tapée ne change pas un point tant que le
/// journal n'a rien écrit de neuf ; puis F12 tue le pilote PS/2, `init` le
/// relance, et les lignes que cela écrit au journal paraissent dans la
/// fenêtre, qui change. Une relecture refusée n'écrirait qu'une phrase, une
/// fois : la fenêtre ne changerait plus.
fn terminal_journal(machine: &mut Machine, dir: &Path, rig: &Rig) -> io::Result<()> {
    let base = desktop_shown(machine, rig)?;
    save(dir, "1-bureau", &base)?;
    // Le réseau fini (sans carte, il le dit vite), plus rien n'écrit au
    // journal de lui-même.
    machine.wait_for("init: reseau ended", network_timeout(rig))?;
    let open = after_keys(machine, dir, &OPEN_TERMINAL, "2-terminal")?;
    machine.wait_for(TERMINAL_JOURNAL, Duration::from_secs(10))?;
    let window = open
        .changed_box(&base)
        .ok_or_else(|| refuse("ouvrir Terminal n'a rien changé".into()))?;
    let (s, (w, h)) = (scale(rig), TERMINAL_CELL);
    let (w, h) = (w * s, h * s);
    check(
        window.2 - window.0 > 80 * w && window.3 - window.1 > 24 * h,
        || format!("fenêtre {window:?} : pas une fenêtre de 80 × 24 cellules de {w} × {h}"),
    )?;
    // Lecture seule : rien ne bouge à la frappe, journal inchangé.
    let mut quiet = None;
    for attempt in 0..3 {
        let before = still(machine, dir, &format!("3-avant-{attempt}"))?;
        let said = machine.log().len();
        let typed = after_keys(machine, dir, &["s"], &format!("4-frappe-{attempt}"))?;
        if machine.log().len() == said {
            quiet = Some(typed.changed_in(&before, window).unwrap_or(u64::MAX));
            break;
        }
    }
    let n = quiet.ok_or_else(|| refuse("le journal écrit sans cesse : frappe non jugée".into()))?;
    check(n == 0, || {
        format!("une touche a changé {n} points d'un terminal en lecture seule")
    })?;
    let before = still(machine, dir, "5-avant-f12")?;
    machine.key("f12")?;
    machine.wait_for("init: ps2 exited", Duration::from_secs(20))?;
    let deadline = std::time::Instant::now() + Duration::from_secs(20);
    while machine.log().matches("ps2: mouse ready").count() < 2 {
        check(std::time::Instant::now() < deadline, || {
            "le pilote relancé n'a pas remis la souris en service".to_string()
        })?;
        std::thread::sleep(Duration::from_millis(100));
    }
    std::thread::sleep(RESTART_PAUSE);
    let after = still(machine, dir, "6-journal-neuf")?;
    let n = after.changed_in(&before, window).unwrap_or(0);
    check(n > 200, || {
        format!("les lignes neuves du journal n'ont changé que {n} points du terminal")
    })?;
    let outside = after.changed(&before).unwrap_or(u64::MAX) - n;
    check(outside == 0, || {
        format!("{outside} points ont changé hors de la fenêtre du terminal")
    })?;
    let log = machine.log();
    let killed = "ps2: FAILED killed by the scenario";
    check(failures(&log, rig) == 1 && log.contains(killed), || {
        format!("échec annoncé dans le journal :\n{log}")
    })?;
    check(!log.contains("panic"), || format!("panique :\n{log}"))
}

/// Une fenêtre de « Terminal » a son shell.
const TERMINAL_SHELL: &str = "bureau: terminal runs a shell";
/// Elle n'en a pas, et montre le journal.
const TERMINAL_NO_SHELL: &str = "bureau: terminal has no shell, it reads the kernel journal";
/// Shells qui ne sont plus, d'après le journal : finis au raccrochage, ou
/// tués.
fn shells_gone(machine: &Machine) -> usize {
    let log = machine.log();
    ["terminal: shell ended", "terminal: shell killed"]
        .iter()
        .map(|line| log.matches(line).count())
        .sum()
}

/// Attend qu'un shell ne soit plus ; `why` sinon.
fn shell_stopped(machine: &Machine, why: &str) -> io::Result<()> {
    let deadline = std::time::Instant::now() + Duration::from_secs(20);
    while shells_gone(machine) == 0 {
        check(std::time::Instant::now() < deadline, || why.to_string())?;
        std::thread::sleep(Duration::from_millis(100));
    }
    Ok(())
}

/// Longueur de « silex$ echo », avec son espace, en cellules.
const TYPED_AT: u32 = 12;

/// Attend que `line` soit `count` fois au journal.
fn said_times(machine: &Machine, line: &str, count: usize) -> io::Result<()> {
    let deadline = std::time::Instant::now() + Duration::from_secs(20);
    while machine.log().matches(line).count() < count {
        check(std::time::Instant::now() < deadline, || {
            format!("« {line} » attendu {count} fois :\n{}", machine.log())
        })?;
        std::thread::sleep(Duration::from_millis(100));
    }
    Ok(())
}

/// Un « 42 » tapé après « silex$ echo », et de quoi lire à l'écran la ligne
/// que la commande affiche sous lui.
struct Typed {
    /// Colonne du bord gauche de la fenêtre et ligne de la commande, en
    /// points.
    left: u32,
    top: u32,
    /// Une cellule.
    cell: (u32, u32),
    /// Les points des deux chiffres tapés.
    digits: Vec<u32>,
}

impl Typed {
    /// Tape « echo 42 » (sans l'espace final) à l'invite.
    fn echo_42(machine: &mut Machine, dir: &Path, rig: &Rig, name: &str) -> io::Result<Self> {
        let cell = (TERMINAL_CELL.0 * scale(rig), TERMINAL_CELL.1 * scale(rig));
        let (w, h) = cell;
        let echo = ["e", "c", "h", "o", "spc"];
        let prompt = after_keys(machine, dir, &echo, &format!("{name}-echo"))?;
        let picture = after_keys(
            machine,
            dir,
            &["shift-4", "shift-2"],
            &format!("{name}-tape"),
        )?;
        let at = picture
            .changed_box(&prompt)
            .ok_or_else(|| refuse(format!("{name} : rien ne s'affiche à la frappe")))?;
        check((at.2 - at.0, at.3 - at.1) == (3 * w, h), || {
            format!("{name} : {at:?}, pas deux chiffres et le curseur")
        })?;
        let left = at.0.checked_sub(TYPED_AT * w);
        let left = left.ok_or_else(|| refuse(format!("{name} : invite trop courte : {at:?}")))?;
        let digits = two_cells(&picture, cell, at.0, at.1);
        check(digits.iter().any(|p| *p != digits[0]), || {
            format!("{name} : les chiffres tapés ne se voient pas")
        })?;
        Ok(Self {
            left,
            top: at.1,
            cell,
            digits,
        })
    }

    /// « 42 » est-il à la colonne `column` de la ligne suivante ?
    fn answered(&self, picture: &Picture, column: u32) -> bool {
        let (x, y) = (self.left + column * self.cell.0, self.top + self.cell.1);
        two_cells(picture, self.cell, x, y) == self.digits
    }
}

/// Les points de deux cellules, depuis (`x`, `y`).
fn two_cells(picture: &Picture, (w, h): (u32, u32), x: u32, y: u32) -> Vec<u32> {
    (y..y + h)
        .flat_map(|y| (x..x + 2 * w).map(move |x| (x, y)))
        .map(|(x, y)| picture.pixel(x, y))
        .collect()
}

/// Le shell publié, dans l'image livrée, à une fenêtre de « Terminal ».
/// `echo 42 $((6*7))` : la ligne de sortie, lue cellule par cellule à
/// l'écran, porte deux fois le « 42 » tapé, le second étant calculé par le
/// shell. La flèche haut rappelle la ligne, `^C` l'abandonne. `^C` arrête
/// aussi une boucle sans fin : l'invite revient, et un tube entre commandes
/// intégrées, `echo 42|(read x;echo $x)`, affiche « 42 ». Une commande écrit
/// « essai.txt » dans les fichiers partagés ([`kept_on_disk`]). Une
/// troisième fenêtre, au-delà des deux shells permis, montre le journal ;
/// fermer une fenêtre, même pendant une sortie sans fin, arrête son shell et
/// rend sa place.
fn shell(machine: &mut Machine, dir: &Path, rig: &Rig) -> io::Result<()> {
    let base = desktop_shown(machine, rig)?;
    save(dir, "1-bureau", &base)?;
    machine.wait_for("init: reseau ended", network_timeout(rig))?;
    after_keys(machine, dir, &OPEN_TERMINAL, "2-terminal")?;
    said_times(machine, TERMINAL_SHELL, 1)?;

    let typed = Typed::echo_42(machine, dir, rig, "3")?;
    let sum = [
        "spc",
        "bracket_right",
        "5",
        "5",
        "shift-6",
        "backslash",
        "shift-7",
        "minus",
        "minus",
        "ret",
    ];
    let shown = after_keys(machine, dir, &sum, "5-sortie")?;
    for (what, column) in [("recopié", 0), ("calculé", 3)] {
        check(typed.answered(&shown, column), || {
            format!("sortie de echo : « 42 » {what} absent de la ligne suivante")
        })?;
    }

    let recalled = after_keys(machine, dir, &["up"], "6-rappel")?;
    let (left, top, (w, h)) = (typed.left, typed.top, typed.cell);
    check(
        (left..left + 21 * w)
            .all(|x| (0..h).all(|y| recalled.pixel(x, top + 2 * h + y) == shown.pixel(x, top + y))),
        || "la flèche haut n'a pas rappelé la commande".to_string(),
    )?;
    after_keys(machine, dir, &["ctrl-c"], "7-abandonne")?;

    // while true;do true;done
    let endless = [
        "z", "h", "i", "l", "e", "spc", "t", "r", "u", "e", "comma", "d", "o", "spc", "t", "r",
        "u", "e", "comma", "d", "o", "n", "e", "ret",
    ];
    after_keys(machine, dir, &endless, "8-boucle")?;
    after_keys(machine, dir, &["ctrl-c"], "8-interrompue")?;
    let typed = Typed::echo_42(machine, dir, rig, "9")?;
    // |(read x;echo $x)
    let pipe = [
        "alt_r-6",
        "5",
        "r",
        "e",
        "q",
        "d",
        "spc",
        "x",
        "comma",
        "e",
        "c",
        "h",
        "o",
        "spc",
        "bracket_right",
        "x",
        "minus",
        "ret",
    ];
    let shown = after_keys(machine, dir, &pipe, "9-tube")?;
    check(typed.answered(&shown, 0), || {
        "après ^C, le tube n'a pas affiché « 42 »".to_string()
    })?;

    let mut write = vec!["e", "c", "h", "o", "spc", "b", "o", "n", "j", "o", "u", "r"];
    write.push("shift-less");
    write.extend(ESSAI_TXT);
    after_keys(machine, dir, &write, "10-ecrit")?;

    after_keys(machine, dir, &OPEN_TERMINAL, "11-deuxieme")?;
    said_times(machine, TERMINAL_SHELL, 2)?;
    after_keys(machine, dir, &OPEN_TERMINAL, "12-troisieme")?;
    said_times(machine, TERMINAL_NO_SHELL, 1)?;
    // La troisième, puis la deuxième.
    after_keys(machine, dir, &["meta_l-a"], "13-ferme")?;
    // while true;do echo 42;done, sans fin : le bureau lit, reste vivant, et
    // fermer la fenêtre arrête quand même le shell.
    let flood = [
        "z", "h", "i", "l", "e", "spc", "t", "r", "u", "e", "comma", "d", "o", "spc", "e", "c",
        "h", "o", "spc", "shift-4", "shift-2", "comma", "d", "o", "n", "e", "ret",
    ];
    for key in flood {
        machine.key(key)?;
    }
    std::thread::sleep(Duration::from_secs(2));
    save(dir, "14-flot", &machine.screenshot()?)?;
    check(shells_gone(machine) == 0, || {
        "le shell a fini avant la fermeture de sa fenêtre".to_string()
    })?;
    after_keys(machine, dir, &["meta_l-a"], "14-ferme")?;
    shell_stopped(machine, "la fenêtre fermée a gardé son shell")?;
    after_keys(machine, dir, &OPEN_TERMINAL, "15-quatrieme")?;
    said_times(machine, TERMINAL_SHELL, 3)?;
    all_said(machine, rig, &[])?;
    ask_power_off(machine)?;
    machine.wait_exit(POWER_OFF_TIMEOUT)
}

const TERMINAL_JOURNAL: &str = TERMINAL_NO_SHELL;

/// Une cellule du Terminal, en points à l'échelle 1 (Jaspe 0.67.0 :
/// JetBrains Mono 13/20, avance de 8 points).
const TERMINAL_CELL: (u32, u32) = (8, 20);

/// Ouvre « Moniteur » depuis le lanceur : « mon » ne se trouve que dans son
/// nom ; clavier lu en AZERTY, la touche `;` donne « m ».
const OPEN_MONITOR: [&str; 5] = ["meta_l", "semicolon", "o", "n", "ret"];

/// Les services que la liste des processus de « Moniteur » doit montrer,
/// par leur nom de section du manifeste (Basalte 0.33.0) : ceux qui
/// vivent sur la machine sans disque ni réseau (les services de fichiers
/// du disque, `racine` et `reseau` y finissent, et un mort n'est pas
/// montré).
const MONITORED: [&str; 10] = [
    "init",
    "ps2",
    "devmgr",
    "inventory",
    "memoire",
    "arret",
    "gpu",
    "wifi",
    "reglages",
    "bureau",
];

/// « Moniteur » ouvert du lanceur, sur les mesures du noyau (capacité
/// `stats` du bureau) : la fenêtre s'ouvre et change d'une seconde à
/// l'autre ; le bureau dit ses trois premières mesures, dont le compte des
/// appels croît, et la liste des processus porte les services attendus ;
/// ce que le noyau ne mesure pas est dit au journal, jamais inventé.
fn monitor(machine: &mut Machine, dir: &Path, rig: &Rig) -> io::Result<()> {
    let base = desktop_shown(machine, rig)?;
    save(dir, "1-bureau", &base)?;
    let open = after_keys(machine, dir, &OPEN_MONITOR, "2-moniteur")?;
    let window = open
        .changed_box(&base)
        .ok_or_else(|| refuse("ouvrir Moniteur n'a rien changé".into()))?;
    let s = scale(rig);
    check(
        window.2 - window.0 > 400 * s && window.3 - window.1 > 300 * s,
        || format!("fenêtre {window:?} : pas une fenêtre de Moniteur"),
    )?;
    machine.wait_for("bureau: monitor sample 3: ", monitor_timeout(rig))?;
    let later = still(machine, dir, "3-trois-mesures")?;
    let n = later.changed_in(&open, window).unwrap_or(0);
    check(n > 0, || {
        "Moniteur n'a pas bougé en trois mesures".to_string()
    })?;
    let log = machine.log();
    for line in [
        "bureau: monitor reads the kernel statistics",
        "bureau: monitor: network bytes, disk bytes, file buffers and per-process IPC are not measured, and said so",
        "bureau: monitor sample 1: 1 cores busy ",
    ] {
        check(log.contains(line), || {
            format!("« {line} » absent du journal :\n{log}")
        })?;
    }
    let kernel = log
        .split("bureau: monitor sample 1: kernel memory ")
        .nth(1)
        .and_then(|rest| rest.split(" KiB").next()?.parse::<u64>().ok());
    check(kernel.is_some_and(|kib| kib > 0), || {
        format!("mémoire du noyau non mesurée :\n{log}")
    })?;
    let calls: Vec<u64> = (1..=3)
        .map(|n| monitor_calls(&log, n))
        .collect::<io::Result<_>>()?;
    check(
        calls[0] > 0 && calls[0] < calls[1] && calls[1] < calls[2],
        || format!("appels comptés {calls:?} : pas des mesures qui croissent"),
    )?;
    let names: Vec<&str> = log
        .lines()
        .filter_map(|l| l.split("bureau: monitor processes:").nth(1))
        .flat_map(str::split_whitespace)
        .collect();
    for service in MONITORED {
        check(names.contains(&service), || {
            format!("{service} absent de la liste des processus : {names:?}")
        })?;
    }
    check(!names.contains(&"aiguillage"), || {
        "un processus supprimé est montré".to_string()
    })?;
    check(failures(&log, rig) == 0 && !panicked(&log), || {
        format!("échec annoncé dans le journal :\n{log}")
    })
}

/// Un réseau Wi-Fi enregistré sur le volume ([`disque::LEGACY_RESEAU`]) est
/// repris au démarrage : le journal dit la longueur de son nom, jamais le
/// nom ([`discret::journal`], joué après chaque démarrage de tout scénario).
fn saved_network_not_named(machine: &mut Machine, dir: &Path, rig: &Rig) -> io::Result<()> {
    let shown = desktop_shown(machine, rig)?;
    save(dir, "bureau", &shown)?;
    machine.wait_for("reseau: saved wifi network", network_timeout(rig))?;
    let (ssid, _) = discret::test_network();
    all_said(
        machine,
        rig,
        &[
            format!("reseau: saved wifi network, name of {} bytes", ssid.len()),
            "reseau: saved networks kept on the disk".to_string(),
            "reseau: network card 52:54:00:xx:xx:xx".to_string(),
        ],
    )
}

/// Part d'un cœur, au plus, que `reseau` prend au repos (bail obtenu,
/// sondes finies, aucune demande) : mesurée par Moniteur entre ses
/// première et troisième mesures.
const RESEAU_AT_REST_MAX: f64 = 0.05;

/// Le coût de `reseau` au repos : une fois le bail pris et les sondes
/// finies, Moniteur (image d'essai) dit le temps processeur de chaque
/// processus à chaque mesure ; celui de `reseau` entre la première et la
/// troisième, rapporté au temps écoulé, est écrit au dossier du scénario
/// (`repos.txt`) et doit rester sous [`RESEAU_AT_REST_MAX`].
fn network_at_rest(machine: &mut Machine, dir: &Path, rig: &Rig) -> io::Result<()> {
    let base = desktop_shown(machine, rig)?;
    save(dir, "1-bureau", &base)?;
    machine.wait_for("reseau: https probe done", network_timeout(rig))?;
    after_keys(machine, dir, &OPEN_MONITOR, "2-moniteur")?;
    // Le bureau, lancé le dernier, est dit le dernier de chaque mesure.
    machine.wait_for("bureau: monitor cpu 3: bureau ", monitor_timeout(rig))?;
    let log = machine.log();
    let (first, third) = (cpu_of(&log, 1, "reseau")?, cpu_of(&log, 3, "reseau")?);
    let busy_ns = third.0.saturating_sub(first.0);
    let wall_ms = third.1.saturating_sub(first.1);
    check(wall_ms >= 1000, || {
        format!("mesures à {wall_ms} ms d'écart")
    })?;
    #[allow(clippy::cast_precision_loss)]
    let share = busy_ns as f64 / (wall_ms as f64 * 1e6);
    let said = format!(
        "reseau au repos : {busy_ns} ns de processeur en {wall_ms} ms, {:.3} % d'un cœur (une étape toutes les 5 ms, 200 réveils par seconde)\n",
        share * 100.0
    );
    fs::write(dir.join("repos.txt"), &said)?;
    eprint!("{said}");
    check(share < RESEAU_AT_REST_MAX, || said.clone())
}

/// Temps processeur (ns) du processus `name` et heure (ms) de la mesure
/// `n` de Moniteur, tels que l'image d'essai les dit.
fn cpu_of(log: &str, n: u32, name: &str) -> io::Result<(u64, u64)> {
    let head = format!("bureau: monitor cpu {n}: {name} ");
    log.lines()
        .filter_map(|l| l.split(head.as_str()).nth(1))
        .find_map(|rest| {
            let (ns, rest) = rest.split_once(" ns at ")?;
            let ms = rest.strip_suffix(" ms")?;
            Some((ns.parse().ok()?, ms.parse().ok()?))
        })
        .ok_or_else(|| refuse(format!("temps de {name} à la mesure {n} absent :\n{log}")))
}

/// Délai accordé aux trois mesures de « Moniteur » (une par seconde).
fn monitor_timeout(rig: &Rig) -> Duration {
    Duration::from_secs(if rig.kvm { 20 } else { 60 })
}

/// Les appels comptés par la mesure `n` que le bureau a dite.
fn monitor_calls(log: &str, n: u32) -> io::Result<u64> {
    let head = format!("bureau: monitor sample {n}: ");
    log.lines()
        .filter_map(|l| l.split(head.as_str()).nth(1))
        .find_map(|part| part.split(" interrupts and ").nth(1))
        .and_then(|rest| rest.split(' ').next())
        .and_then(|calls| calls.parse().ok())
        .ok_or_else(|| refuse(format!("compte d'appels de la mesure {n} absent :\n{log}")))
}

/// La révocation (Tourmaline 0.8.0) : la sonde HTTPS de l'image d'essai
/// garde la liste de l'autorité d'essai, et refuse le certificat qu'elle
/// révoque (port 446) quand le certificat valable reste accepté ; le
/// serveur voit l'alerte `certificate_revoked` sans poignée de main finie
/// ni demande ([`HttpsServers::check`], jugé après le scénario).
fn revocation(machine: &mut Machine, dir: &Path, rig: &Rig) -> io::Result<()> {
    revocation_judged(machine, dir, rig)
}

/// Les quatre sondes HTTPS jugées sous la politique stricte : la page
/// acceptée, le certificat révoqué refusé ; aucune liste refusée.
fn revocation_judged(machine: &mut Machine, dir: &Path, rig: &Rig) -> io::Result<()> {
    let shown = desktop_shown(machine, rig)?;
    save(dir, "bureau", &shown)?;
    machine.wait_for("reseau: https probe done", network_timeout(rig))?;
    all_said(
        machine,
        rig,
        &[
            LIST_KEPT.to_string(),
            "reseau: https 10.0.2.100:443 (essai.silex): handshake done, TLS 1.3, certificate accepted".to_string(),
            "reseau: https 10.0.2.100:446 (essai.silex): refused (Revoked)".to_string(),
        ],
    )?;
    let log = machine.log();
    check(!log.contains("https probe FAILED"), || {
        format!("la liste de révocation n'a pas été prise :\n{log}")
    })
}

/// La liste de l'image, presque aussi grosse que ce que `reseau` prend
/// (128 Kio, environ 4 800 numéros) : prise et jugée dans le tas de
/// `reseau` (4 Mio), sans manque de mémoire.
fn revocation_large(machine: &mut Machine, dir: &Path, rig: &Rig) -> io::Result<()> {
    revocation_judged(machine, dir, rig)?;
    let log = machine.log();
    check(!log.contains("init: reseau exited"), || {
        format!("reseau est mort avec la grande liste :\n{log}")
    })
}

/// La liste de l'image coupée en son milieu : refusée à l'entrée, la sonde
/// HTTPS échoue en le disant et n'appelle aucun serveur (jugé par
/// `TestServers::check`) ; l'écho, lui, se fait.
fn revocation_truncated(machine: &mut Machine, dir: &Path, rig: &Rig) -> io::Result<()> {
    revocation_refused(
        machine,
        dir,
        rig,
        "reseau: https probe FAILED: revocation list 0 refused (Malformed)",
    )
}

/// Une liste un peu plus grosse que ce que `reseau` prend : refusée avant
/// d'être lue, la sonde échoue en le disant (taille et borne) et n'appelle
/// aucun serveur.
fn revocation_too_large(machine: &mut Machine, dir: &Path, rig: &Rig) -> io::Result<()> {
    let start = build::TestCrl::TooLarge.failure().unwrap_or_default();
    revocation_refused(machine, dir, rig, start)?;
    let log = machine.log();
    let bound = format!(", reseau takes {} at most", silex_reseau::MAX_LISTS_BYTES);
    check(
        log.lines()
            .any(|line| line.contains(start) && line.ends_with(&bound)),
        || format!("« {start}… {bound} » absent du journal :\n{log}"),
    )
}

/// Politique stricte, le cas réel : la liste de l'image est bien formée,
/// mais d'une autre autorité ; prise, elle ne couvre pas l'émetteur des
/// serveurs d'essai, dont les certificats sont tous refusés — la page et
/// le révoqué parce que leur révocation ne peut être jugée
/// (`RevocationUnknown`, alerte `unknown_ca` vue par le serveur), au lieu
/// d'être acceptés.
fn revocation_stranger(machine: &mut Machine, dir: &Path, rig: &Rig) -> io::Result<()> {
    let shown = desktop_shown(machine, rig)?;
    save(dir, "bureau", &shown)?;
    machine.wait_for("reseau: https probe done", network_timeout(rig))?;
    all_said(
        machine,
        rig,
        &[
            LIST_KEPT.to_string(),
            "reseau: https 10.0.2.100:443 (essai.silex): refused (RevocationUnknown)".to_string(),
            "reseau: https 10.0.2.100:446 (essai.silex): refused (RevocationUnknown)".to_string(),
        ],
    )?;
    let log = machine.log();
    for line in ["https probe FAILED", "certificate accepted", "answer 200"] {
        check(!log.contains(line), || {
            format!("« {line} » au journal avec la liste d'une autre autorité :\n{log}")
        })?;
    }
    Ok(())
}

/// Pas de liste dans l'image d'essai : le manifeste la demande à
/// `reseau`, et `init` ne le lance pas sans elle ; rien ne mène HTTPS (le
/// refus de `trusting` sans liste, `Distrust::NoList`, n'est donc joué que
/// par les essais de l'hôte).
fn revocation_absent(machine: &mut Machine, dir: &Path, rig: &Rig) -> io::Result<()> {
    let shown = desktop_shown(machine, rig)?;
    save(dir, "bureau", &shown)?;
    machine.wait_for(RESEAU_WITHOUT_LIST, Duration::from_secs(30))?;
    let log = machine.log();
    for line in ["reseau: network card", "reseau: https", "https trusts"] {
        check(!log.contains(line), || {
            format!("« {line} » au journal sans liste de révocation :\n{log}")
        })?;
    }
    Ok(())
}

/// `init` refuse de lancer `reseau` sans l'entrée de sa liste.
const RESEAU_WITHOUT_LIST: &str = "init: reseau not started (boot entry absent)";

fn revocation_refused(machine: &mut Machine, dir: &Path, rig: &Rig, why: &str) -> io::Result<()> {
    let shown = desktop_shown(machine, rig)?;
    save(dir, "bureau", &shown)?;
    machine.wait_for(why, network_timeout(rig))?;
    machine.wait_for(ECHOED, network_timeout(rig))?;
    let log = machine.log();
    for line in [
        LIST_KEPT,
        "https trusts the test root",
        "reseau: https 10.0.2.100",
    ] {
        check(!log.contains(line), || {
            format!("« {line} » au journal malgré la liste refusée :\n{log}")
        })?;
    }
    Ok(())
}

/// La liste de l'autorité d'essai prise, sous la politique stricte.
const LIST_KEPT: &str = "reseau: https: 1 revocation list kept, strict policy";

/// Les droits par puce (Quartz 0.35.0) : le gestionnaire lit la table de
/// l'image, un droit ; un contrôleur réseau « autre » d'un autre fabricant
/// (leurre `rocker`, classe 02.80.00) n'est confié à personne : le pilote
/// Wi-Fi, qui tient le droit n° 1 de cette classe, dit n'avoir aucune
/// carte, et l'inventaire montre le leurre.
fn chip_rights(machine: &mut Machine, dir: &Path, rig: &Rig) -> io::Result<()> {
    let shown = desktop_shown(machine, rig)?;
    save(dir, "bureau", &shown)?;
    machine.wait_for(
        "wifi: no wireless card, serving none",
        Duration::from_secs(30),
    )?;
    all_said(
        machine,
        rig,
        &[
            "devmgr: chip table read, 2 chip rights".to_string(),
            // Le pilote de la carte Intel, droit n° 3 de la même classe, ne
            // reçoit pas le leurre non plus.
            IWL_NO_CARD.to_string(),
            // Les cinq fonctions de la machine q35 ordinaire, et le leurre :
            // vu du gestionnaire et de l'inventaire.
            "devmgr: 6 PCI functions".to_string(),
            "inventory: 12 lines, 6 PCI functions".to_string(),
        ],
    )?;
    let log = machine.log();
    check(!log.contains("given to class 02.80.00"), || {
        format!("le leurre a été confié au pilote Wi-Fi :\n{log}")
    })?;
    check(
        !log.contains("chip table refused") && !log.contains("no chip table"),
        || format!("table des droits par puce absente ou refusée :\n{log}"),
    )
}

/// `reglagesd` devant un volume fermé : en mémoire, le fichier attend.
const SETTINGS_LOCKED: &str = "reglages: settings in memory, the volume refused them";
/// `reglagesd` relit son fichier quand le bureau a ouvert le volume.
const SETTINGS_REREAD: &str =
    "reglages: settings read again once the volume opened, kept on the test partition";

/// Le pilote de la carte Intel AX211 sans carte s'arrête (Quartz 0.38.2).
const IWL_NO_CARD: &str = "iwl: no AX211 card, stopping";
/// Sa sortie propre, code 0, vue par `init`.
const IWL_ENDED: &str = "init: iwl ended";
/// Le même, sans micrologiciel Intel dans l'image (Silex 0.46.0).
const IWL_NO_FIRMWARE: &str = "iwl: no firmware in the boot image";

/// Carte Intel AX211 absente (toute machine de QEMU) : son pilote dit
/// qu'il n'a pas de micrologiciel dans l'image et pas de carte, ne touche
/// à rien et s'arrête de lui-même, code 0 (Quartz 0.38.2), sans être
/// relancé (`restart = never`) ; le bureau démarre comme sans lui.
fn intel_absent(machine: &mut Machine, dir: &Path, rig: &Rig) -> io::Result<()> {
    let shown = desktop_shown(machine, rig)?;
    save(dir, "bureau", &shown)?;
    machine.wait_for(IWL_ENDED, Duration::from_secs(30))?;
    all_said(
        machine,
        rig,
        &[
            "devmgr: chip table read, 2 chip rights".to_string(),
            IWL_NO_FIRMWARE.to_string(),
            IWL_NO_CARD.to_string(),
            IWL_ENDED.to_string(),
        ],
    )?;
    let log = machine.log();
    for line in [
        "iwl: card at",
        "iwl: FAILED",
        "init: iwl exited",
        "init: iwl failed",
        "iwl: card not identified",
        "iwl: firmware",
        "given to class 02.80.00",
    ] {
        check(!log.contains(line), || {
            format!("« {line} » au journal :\n{log}")
        })?;
    }
    check(log.matches(IWL_NO_CARD).count() == 1, || {
        format!("le pilote de la carte Intel a démarré plus d'une fois :\n{log}")
    })
}

/// Les deux entrées Intel dans l'image (Quartz 0.39.1), avec les fichiers
/// d'essai de Quartz : le pilote les reçoit par ses deux capacités
/// `boot-entry:`, les projette et les lit (PNVM en morceaux, micrologiciel
/// de version 89 compté en pages DMA), puis, sans carte, s'arrête de
/// lui-même, code 0. Le reste (ALIVE, PNVM donné, NVM lue) demande la vraie
/// carte : il n'est prouvé que par le banc de Quartz.
fn intel_test_files(machine: &mut Machine, dir: &Path, rig: &Rig) -> io::Result<()> {
    let shown = desktop_shown(machine, rig)?;
    save(dir, "bureau", &shown)?;
    machine.wait_for(IWL_ENDED, Duration::from_secs(30))?;
    all_said(
        machine,
        rig,
        &[IWL_NO_CARD.to_string(), IWL_ENDED.to_string()],
    )?;
    let log = machine.log();
    let said = |start: &str, middle: &str| {
        log.lines()
            .any(|line| line.starts_with(start) && line.contains(middle))
    };
    check(said("iwl: PNVM file, ", " DMA pages, in pieces"), || {
        format!("le PNVM d'essai n'a pas été lu :\n{log}")
    })?;
    check(said("iwl: firmware file, ", ", version 89, "), || {
        format!("le micrologiciel d'essai n'a pas été lu :\n{log}")
    })?;
    for line in [
        IWL_NO_FIRMWARE,
        "iwl: no PNVM in the boot image",
        "iwl: FAILED",
        "iwl: card at",
        "init: iwl exited",
        "init: iwl failed",
        "init: iwl not started",
        "refused",
        "not loaded",
    ] {
        let iwl_lines: Vec<&str> = log
            .lines()
            .filter(|l| l.starts_with("iwl: ") || l.starts_with("init: iwl"))
            .collect();
        check(!iwl_lines.iter().any(|l| l.contains(line)), || {
            format!(
                "« {line} » au journal du pilote Intel :\n{}",
                iwl_lines.join("\n")
            )
        })?;
    }
    check(log.matches(IWL_NO_CARD).count() == 1, || {
        format!("le pilote de la carte Intel a démarré plus d'une fois :\n{log}")
    })
}

/// Ce que `reglagesd` dit quand le fichier des réglages est sur la
/// partition d'essai.
const SETTINGS_ON_DISK: &str = "reglages: settings kept on the test partition";
/// Le fichier des réglages, dans le dossier personnel.
const SETTINGS_PATH: &str = "prive/reglages/.reglages";

/// Le fond du bureau est-il clair ? Un point loin du panneau et des
/// fenêtres, en bas à droite : chacune de ses composantes au-dessus du
/// milieu (le fond sombre est sous 0x40, le clair au-dessus de 0xC0).
fn light_backdrop(picture: &Picture) -> bool {
    let p = picture.pixel(picture.width - 8, picture.height - 8);
    [p >> 16, p >> 8, p].iter().all(|c| c & 0xFF > 0x80)
}

/// Plus longue attente du thème clair après Espace.
const LIGHT_TIMEOUT: Duration = Duration::from_secs(60);

/// Des réglages qui restent, premier démarrage : `reglagesd` garde leur
/// fichier sur la partition d'essai ; Réglages ouvert du lanceur, Entrée
/// mène au thème, Espace le bascule et tout le bureau passe au clair ; Tab
/// mène au schéma, la flèche choisit Ardoise ; la machine est éteinte.
fn settings_written(machine: &mut Machine, dir: &Path, rig: &Rig) -> io::Result<()> {
    let base = desktop_shown(machine, rig)?;
    save(dir, "1-bureau", &base)?;
    all_said(
        machine,
        rig,
        &[
            SETTINGS_ON_DISK.to_string(),
            "bureau: settings served by reglagesd".to_string(),
        ],
    )?;
    let total = u64::from(base.width) * u64::from(base.height);
    check(!light_backdrop(&base), || {
        "le bureau ne part pas du thème sombre".to_string()
    })?;
    let shown = after_keys(machine, dir, &OPEN_SETTINGS, "2-reglages")?;
    let n = shown.changed(&base).unwrap_or(u64::MAX);
    check(n > 10_000 && n < total / 2, || {
        format!("le lanceur a changé {n} points : pas la fenêtre des réglages")
    })?;
    // Sans KVM, redessiner tout un grand écran prend plusieurs secondes,
    // pendant lesquelles l'image ne bouge pas : attendre le clair.
    for key in ["ret", "spc"] {
        machine.key(key)?;
    }
    let end = std::time::Instant::now() + LIGHT_TIMEOUT;
    let mut light = machine.settled()?;
    while !light_backdrop(&light) && std::time::Instant::now() < end {
        std::thread::sleep(Duration::from_millis(500));
        light = machine.settled()?;
    }
    save(dir, "3-clair", &light)?;
    let n = light.changed(&shown).unwrap_or(0);
    check(n > total / 2 && light_backdrop(&light), || {
        format!("le thème clair n'a changé que {n} points sur {total}")
    })?;
    let accent = after_keys(machine, dir, &["tab", "down"], "4-ardoise")?;
    let n = accent.changed(&light).unwrap_or(0);
    check(n > 100, || {
        format!("le schéma Ardoise n'a changé que {n} points")
    })?;
    ask_power_off(machine)?;
    machine.wait_exit(POWER_OFF_TIMEOUT)?;
    all_said(machine, rig, &["bureau: power off asked".to_string()])
}

/// Second démarrage : le bureau naît clair, sans qu'on touche à rien ; le
/// fichier relu, pas réécrit.
fn settings_read(machine: &mut Machine, dir: &Path, rig: &Rig) -> io::Result<()> {
    let base = desktop_shown(machine, rig)?;
    save(dir, "5-redemarre-clair", &base)?;
    all_said(machine, rig, &[SETTINGS_ON_DISK.to_string()])?;
    check(light_backdrop(&base), || {
        "le bureau a redémarré sombre : le thème n'est pas resté".to_string()
    })
}

/// Un volume de Silex 0.35.0 (`home/.reseau`, `home/.reglages`), servi par
/// Ardoise 0.17.0 : chaque fichier passe dans le dossier privé de son
/// service, et le bureau (image d'essai) cherche celui de `reseau` par
/// chaque chemin d'un client de `home`, sans rien atteindre ; les réglages
/// repris s'appliquent, le bureau naît clair.
fn private_refused(machine: &mut Machine, dir: &Path, rig: &Rig) -> io::Result<()> {
    let base = desktop_shown(machine, rig)?;
    save(dir, "1-bureau", &base)?;
    let table = image::ardoise_clients(image::BUREAU_MANIFEST).map_err(refuse)?;
    let rank = |name: &str| {
        table
            .split(';')
            .map(|entry| entry.split(':').collect::<Vec<_>>())
            .find(|fields| fields.get(1) == Some(&name))
            .and_then(|fields| fields.first().map(|r| (*r).to_string()))
            .unwrap_or_default()
    };
    let mut lines = granted();
    lines.extend([
        "fs: Ardoise volume mounted, generation ".to_string(),
        format!(
            "fs: client {} bureau shares home, private folder by handle",
            rank("bureau")
        ),
        format!(
            "fs: client {} reseau in its private folder only",
            rank("reseau")
        ),
        format!(
            "fs: client {} reglages in its private folder only",
            rank("reglages")
        ),
        "fs: reseau: home/.reseau moved to its private folder".to_string(),
        "fs: reglages: home/.reglages moved to its private folder".to_string(),
        SETTINGS_ON_DISK.to_string(),
        "bureau: private probe: home lists neither prive nor .reseau".to_string(),
    ]);
    all_said(machine, rig, &lines)?;
    // Les comptes de la table (Ardoise 0.18.0) : `home`, partagé par le
    // bureau et le shell, chaque dossier privé de service à part,
    // sa place gardée.
    let log = machine.log();
    for (name, kib, files, kept) in [
        // Compte commun du bureau et du shell : la somme de leurs quotas.
        ("home", (2 << 20) + (256 << 10), 220_000, ""),
        ("reseau", 256, 32, ", room kept"),
        ("reglages", 256, 32, ", room kept"),
    ] {
        let said = log.lines().any(|l| {
            l.contains(&format!("fs: quota of {name}: "))
                && l.contains(&format!(" KiB of {kib} KiB, "))
                && l.trim_end().ends_with(&format!(" of {files} files{kept}"))
        });
        check(said, || {
            format!("compte de {name} ({kib} Kio, {files} fichiers) absent du journal :\n{log}")
        })?;
    }
    // Un refus par chemin de `silex_pilotes::files::PRIVATE_PROBES` ; un
    // chemin qui atteindrait le dossier écrirait `FAILED`, qu'`all_said`
    // refuse.
    let log = machine.log();
    let refused = log
        .lines()
        .filter(|l| l.contains("bureau: private probe: ") && l.contains(" refused ("))
        .count();
    check(refused == PRIVATE_PROBES, || {
        format!("{refused} chemins refusés au lieu de {PRIVATE_PROBES} :\n{log}")
    })?;
    check(light_backdrop(&base), || {
        "le bureau est né sombre : les réglages repris de home ne s'appliquent pas".to_string()
    })
}

/// Chemins que la sonde du bureau essaie (`silex_pilotes::files::PRIVATE_PROBES`).
const PRIVATE_PROBES: usize = 7;

/// Après le démarrage : les deux fichiers sont dans leur dossier privé, à
/// l'octet, et ne sont plus dans `home`.
fn private_on_disk(_: &[u8], after: &[u8]) -> io::Result<()> {
    for (moved, content) in [
        ("reseau/.reseau", disque::LEGACY_RESEAU),
        ("reglages/.reglages", disque::LEGACY_REGLAGES),
    ] {
        let path = format!("prive/{moved}");
        let found = disque::spare_file(after, &path).map_err(refuse)?;
        check(found == content, || format!("{path} a changé : {found:?}"))?;
        let left = moved.rsplit('/').next().unwrap_or(moved);
        check(
            disque::spare_file(after, &format!("home/{left}")).is_err(),
            || format!("home/{left} est resté dans home"),
        )?;
    }
    Ok(())
}

/// Le fichier des réglages est sur la partition, avec ce qui a changé.
fn settings_on_disk(_: &[u8], after: &[u8]) -> io::Result<()> {
    let content = disque::spare_file(after, SETTINGS_PATH).map_err(refuse)?;
    let text = String::from_utf8_lossy(&content);
    check(
        text.starts_with("# reglages 1\n")
            && text.contains("bureau.theme=clair\n")
            && text.contains("bureau.schema=ardoise\n"),
        || format!("{SETTINGS_PATH} porte :\n{text}"),
    )
}

/// Ce que dit le pilote virtio-gpu sans carte.
const NO_GPU_CARD: &str = "gpu: no virtio-gpu card, serving none";
/// La première image composée dans l'image de la carte (suivie de la
/// définition et de ce qui a été présenté).
const ON_CARD: &str = "bureau: first frame on the card";
/// Le curseur matériel montré, suivi de sa place.
const CURSOR_SHOWN: &str = "bureau: hardware cursor 64x64 shown at ";
/// Le bureau perd la carte.
const CARD_LOST: &str = "bureau: card lost, back to the firmware screen";

/// Nombre de fois que `needle` est dans le journal.
fn said(machine: &Machine, needle: &str) -> usize {
    machine.log().matches(needle).count()
}

/// Attend que `needle` soit dit `count` fois au moins.
fn wait_count(
    machine: &mut Machine,
    needle: &str,
    count: usize,
    timeout: Duration,
) -> io::Result<()> {
    let end = std::time::Instant::now() + timeout;
    while said(machine, needle) < count {
        check(std::time::Instant::now() < end, || {
            format!(
                "« {needle} » dit {} fois au lieu de {count} après {} s :\n{}",
                said(machine, needle),
                timeout.as_secs(),
                machine.log()
            )
        })?;
        std::thread::sleep(Duration::from_millis(100));
    }
    Ok(())
}

/// La dernière place du curseur matériel dite au journal.
fn cursor_place(machine: &Machine) -> io::Result<(u32, u32)> {
    let log = machine.log();
    let place = log
        .lines()
        .filter_map(|line| line.split(CURSOR_SHOWN).nth(1))
        .next_back()
        .and_then(|at| {
            let (x, y) = at.trim().split_once(',')?;
            Some((x.parse().ok()?, y.trim().parse().ok()?))
        });
    place.ok_or_else(|| refuse(format!("place du curseur matériel absente :\n{log}")))
}

/// Le bureau sur la carte : sa première image, le curseur matériel montré,
/// puis l'image de la carte au repos, de la définition du mode.
fn card_shown(machine: &mut Machine, rig: &Rig, count: usize) -> io::Result<Picture> {
    // QEMU qui finit avant est dit tel.
    machine.wait_for(ON_CARD, boot_timeout(rig))?;
    wait_count(machine, ON_CARD, count, boot_timeout(rig))?;
    wait_count(machine, CURSOR_SHOWN, count, boot_timeout(rig))?;
    let picture = machine.settled_of(Some(GPU_DEVICE))?;
    check(
        (picture.width, picture.height) == (rig.width, rig.height),
        || {
            format!(
                "carte de {} × {} au lieu de {} × {}",
                picture.width, picture.height, rig.width, rig.height
            )
        },
    )?;
    Ok(picture)
}

/// La forme du curseur que QEMU montre : celle d'une carte, 64 × 64,
/// point actif en haut à gauche, une flèche (quelques centaines de points
/// montrés), pointe montrée.
fn hardware_cursor(vnc: &mut Vnc) -> io::Result<Shape> {
    let shape = vnc.shape()?;
    let shown = shape.shown.iter().filter(|s| **s).count();
    check(
        (shape.hot, shape.width, shape.height) == ((0, 0), 64, 64)
            && shape.shown[0]
            && (100..2_000).contains(&shown),
        || {
            format!(
                "curseur {}x{}, point actif {:?}, {shown} points montrés",
                shape.width, shape.height, shape.hot
            )
        },
    )?;
    Ok(shape)
}

/// L'image de la carte avec le curseur que QEMU montre par-dessus, à sa
/// place : ce que l'écran montre.
fn with_cursor(picture: &Picture, shape: &Shape, (x, y): (u32, u32)) -> Picture {
    let mut shown = picture.clone();
    for (i, (pixel, on)) in shape.pixels.iter().zip(&shape.shown).enumerate() {
        let (dx, dy) = (i % usize::from(shape.width), i / usize::from(shape.width));
        let (px, py) = (x as usize + dx, y as usize + dy);
        if !on || px >= picture.width as usize || py >= picture.height as usize {
            continue;
        }
        let at = (py * picture.width as usize + px) * 3;
        shown.rgb[at..at + 3].copy_from_slice(&pixel.to_be_bytes()[1..]);
    }
    shown
}

/// L'écran du micrologiciel n'a que ce qui précède la première image (le
/// fond uni et, en bas, le bandeau du démarrage) : le bureau n'y a jamais
/// composé (ni panneau ni fenêtre dans les trois quarts du haut).
fn firmware_untouched(machine: &mut Machine, dir: &Path) -> io::Result<Picture> {
    let gop = machine.screenshot()?;
    save(dir, "micrologiciel", &gop)?;
    let ground = gop.pixel(0, 0);
    let top = gop.height / 4 * 3;
    let composed = (0..top)
        .flat_map(|y| (0..gop.width).map(move |x| (x, y)))
        .filter(|&(x, y)| gop.pixel(x, y) != ground)
        .count();
    check(composed == 0, || {
        format!(
            "le tampon du micrologiciel a {composed} points hors du fond : le bureau y a composé"
        )
    })?;
    Ok(gop)
}

/// Aucun échec ni panique au journal, sauf `allowed` échecs attendus.
fn clean(machine: &Machine, rig: &Rig, allowed: usize) -> io::Result<()> {
    let log = machine.log();
    check(failures(&log, rig) == allowed && !panicked(&log), || {
        format!("échec annoncé dans le journal :\n{log}")
    })
}

/// Le bureau sur une carte virtio-gpu : la carte montre, au pixel près,
/// ce que montre le tampon du micrologiciel d'une machine sans carte —
/// l'image composée par le bureau, curseur matériel posé à sa place (sa
/// forme lue par VNC) contre curseur dessiné ; seule l'image entière est
/// présentée au premier tour ; le micrologiciel ne reçoit rien.
fn card(machine: &mut Machine, dir: &Path, rig: &Rig) -> io::Result<()> {
    let picture = card_shown(machine, rig, 1)?;
    save(dir, "1-carte", &picture)?;
    let whole = u64::from(rig.width) * u64::from(rig.height);
    let first = format!(
        "{ON_CARD} {}x{}, presented 1 rects {whole} pixels",
        rig.width, rig.height
    );
    check(machine.log().contains(&first), || {
        format!("« {first} » absent du journal :\n{}", machine.log())
    })?;
    check(machine.log().contains("given to class 03.80.00"), || {
        format!(
            "la carte graphique n'a pas été confiée par sa classe :\n{}",
            machine.log()
        )
    })?;
    let mut vnc = Vnc::connect(&vnc_socket(dir))?;
    let shape = hardware_cursor(&mut vnc)?;
    let shown = with_cursor(&picture, &shape, cursor_place(machine)?);
    save(dir, "2-carte-et-curseur", &shown)?;
    firmware_untouched(machine, dir)?;
    clean(machine, rig, 0)?;
    machine.kill()?;
    // La même machine sans carte : le bureau sur le micrologiciel.
    let gop_dir = dir.join("sans-carte");
    fs::create_dir_all(&gop_dir)?;
    let plain = Rig { gpu: false, ..*rig };
    let mut reference = Machine::start(machine.esp(), &gop_dir, &plain)?;
    let gop = desktop_shown(&mut reference, &plain)?;
    save(dir, "3-micrologiciel", &gop)?;
    check(!reference.log().contains(ON_CARD), || {
        "sans carte, le bureau dit composer sur une carte".to_string()
    })?;
    let differ = shown.changed(&gop).unwrap_or(u64::MAX);
    check(differ == 0, || {
        format!("la carte et le micrologiciel diffèrent en {differ} points")
    })
}

/// Le curseur matériel : sa forme est celle du bureau ; la souris le
/// déplace sans que l'image de la carte change d'un point ni que sa forme
/// soit redonnée ; le micrologiciel ne reçoit rien.
fn card_cursor(machine: &mut Machine, dir: &Path, rig: &Rig) -> io::Result<()> {
    let before = card_shown(machine, rig, 1)?;
    save(dir, "1-carte", &before)?;
    let mut vnc = Vnc::connect(&vnc_socket(dir))?;
    let shape = hardware_cursor(&mut vnc)?;
    let start = cursor_place(machine)?;
    for (dx, dy) in [(40, 30), (-100, 25), (7, -60)] {
        machine.mouse_move(dx, dy)?;
    }
    let after = machine.settled_of(Some(GPU_DEVICE))?;
    save(dir, "2-curseur-deplace", &after)?;
    let differ = after.changed(&before).unwrap_or(u64::MAX);
    check(differ == 0, || {
        format!("le curseur déplacé a changé {differ} points de l'image : pas matériel")
    })?;
    check(vnc.shape()? == shape, || {
        "la forme du curseur a changé en le déplaçant".to_string()
    })?;
    check(said(machine, CURSOR_SHOWN) == 1, || {
        "la forme du curseur a été redonnée à chaque mouvement".to_string()
    })?;
    save(dir, "3-curseur", &with_cursor(&after, &shape, start))?;
    firmware_untouched(machine, dir)?;
    clean(machine, rig, 0)
}

/// La définition change sans redémarrer : un client VNC demande
/// 2560 × 1600 (`SetDesktopSize`, que QEMU fait suivre à la carte) ; le
/// pilote montre une nouvelle image, le bureau la reprend, s'y recompose
/// à l'échelle 2 et remontre le curseur (deux fois plus grand) ; ni le
/// pilote ni le bureau ne redémarrent.
fn card_size(machine: &mut Machine, dir: &Path, rig: &Rig) -> io::Result<()> {
    let small = card_shown(machine, rig, 1)?;
    save(dir, "1-1360x768", &small)?;
    let mut vnc = Vnc::connect(&vnc_socket(dir))?;
    let small_cursor = hardware_cursor(&mut vnc)?;
    let (width, height) = (2560, 1600);
    vnc.resize(width as u16, height as u16)?;
    vnc.drain(Duration::from_secs(1))?;
    machine.wait_for("gpu: display changed", boot_timeout(rig))?;
    let large_rig = Rig {
        width,
        height,
        ..*rig
    };
    let large = card_shown(machine, &large_rig, 2)?;
    save(dir, "2-2560x1600", &large)?;
    let first = format!(
        "{ON_CARD} {width}x{height}, presented 1 rects {} pixels",
        width * height
    );
    let log = machine.log();
    check(
        log.contains(&format!("bureau: card {width}x{height} taken again")) && log.contains(&first),
        || format!("image de {width} × {height} non reprise :\n{log}"),
    )?;
    let colors = large.colors(64);
    check(colors >= 64, || {
        format!("la grande image n'a que {colors} couleurs : pas un bureau")
    })?;
    let large_cursor = hardware_cursor(&mut vnc)?;
    let count = |s: &Shape| s.shown.iter().filter(|x| **x).count();
    let (a, b) = (count(&small_cursor), count(&large_cursor));
    check(b >= 3 * a, || {
        format!("curseur de {a} points puis {b} : pas à l'échelle 2")
    })?;
    for line in ["gpu: virtio-gpu at", "bureau: screen mapped"] {
        let n = said(machine, line);
        check(n == 1, || {
            format!("« {line} » {n} fois : quelque chose a redémarré")
        })?;
    }
    clean(machine, rig, 0)
}

/// Le pilote meurt (`quartz-gpud/essai-mort` : à sa deuxième
/// présentation, sans répondre) : le bureau revient au tampon du
/// micrologiciel et y compose tout, curseur dessiné ; `init` relance le
/// pilote, le bureau reprend la carte, y recompose tout et remontre le
/// curseur. Le micrologiciel garde l'image composée pendant la mort ; la
/// carte reprise, curseur posé, la montre au point près.
fn card_death(machine: &mut Machine, dir: &Path, rig: &Rig) -> io::Result<()> {
    let first = card_shown(machine, rig, 1)?;
    save(dir, "1-carte", &first)?;
    // Le lanceur s'ouvre : la deuxième présentation, où le pilote meurt.
    machine.key("meta_l")?;
    machine.wait_for("gpu: FAILED killed by the scenario", boot_timeout(rig))?;
    machine.wait_for(CARD_LOST, boot_timeout(rig))?;
    wait_count(machine, "gpu: virtio-gpu at", 2, boot_timeout(rig))?;
    let again = card_shown(machine, rig, 2)?;
    save(dir, "3-carte-reprise", &again)?;
    let log = machine.log();
    let retaken = format!("bureau: card {}x{} taken again", rig.width, rig.height);
    check(log.contains(&retaken), || {
        format!("« {retaken} » absent du journal :\n{log}")
    })?;
    let gop = machine.screenshot()?;
    save(dir, "2-micrologiciel", &gop)?;
    let colors = gop.colors(64);
    check(colors >= 64, || {
        format!("pendant la mort du pilote, le micrologiciel n'a que {colors} couleurs")
    })?;
    let changed = again.changed(&first).unwrap_or(0);
    check(changed > 10_000, || {
        format!("le lanceur n'a changé que {changed} points de la carte")
    })?;
    let mut vnc = Vnc::connect(&vnc_socket(dir))?;
    let shape = hardware_cursor(&mut vnc)?;
    let shown = with_cursor(&again, &shape, cursor_place(machine)?);
    save(dir, "4-carte-et-curseur", &shown)?;
    let differ = shown.changed(&gop).unwrap_or(u64::MAX);
    check(differ == 0, || {
        format!("la carte reprise et le micrologiciel diffèrent en {differ} points")
    })?;
    check(said(machine, "gpu: FAILED") == 1, || {
        "le pilote relancé a échoué".to_string()
    })?;
    clean(machine, rig, 1)
}

fn play(
    scenario: &Scenario,
    esp: &Path,
    dir: &Path,
    rig: &Rig,
    before: Option<&[u8]>,
    servers: Option<&TestServers>,
) -> io::Result<()> {
    let boots = std::iter::once(scenario.play).chain(scenario.then.iter().copied());
    for (n, boot) in boots.enumerate() {
        let mut machine = Machine::start(esp, dir, rig)?;
        let result = boot(&mut machine, dir, rig);
        // Ce que Silex a envoyé aux serveurs de l'hôte avant la fin du
        // scénario leur arrive encore : l'émulateur vit jusque-là
        // (jugement après, dans `run`).
        let judge = scenario.crl.judge();
        if let (Ok(()), Some(servers), true) = (&result, servers, judge != Judge::Untouched) {
            servers.https.wait_judged(JUDGED_TIMEOUT, judge);
        }
        // QEMU fini, son image du disque est complète.
        drop(machine);
        let serial = dir.join("serial.log");
        let mut log = String::new();
        if serial.exists() {
            log = String::from_utf8_lossy(&fs::read(&serial)?).into_owned();
            fs::rename(&serial, dir.join(format!("serial-{}.log", n + 1)))?;
        }
        result
            .and_then(|()| discret::journal(&log))
            .and_then(|()| ardoise_quiet(&log, scenario.disk == Some(Spare::Unbound)))
            .map_err(|e| refuse(format!("démarrage {} : {e}", n + 1)))?;
    }
    let Some(before) = before else {
        return Ok(());
    };
    let after = fs::read(dir.join(DISK_IMAGE))?;
    if scenario.disk == Some(Spare::Foreign) {
        check(after == before, || {
            "la partition étrangère, ou le disque, a changé : Silex y a écrit".to_string()
        })?;
    } else {
        if let Some(at) = disque::changed_outside_spare(before, &after) {
            return Err(refuse(format!(
                "le disque a changé hors de la partition d'essai, à l'octet {at}"
            )));
        }
        // `system/version` est en clair sur tout volume, chiffré compris
        // (Ardoise 0.21.3 le pose dès l'étape `construit`).
        // Celui d'Ardoise 0.21.6, fait par son essai, n'en a pas : il est
        // relu sain et toujours chiffré.
        if scenario.disk == Some(Spare::Unbound) {
            let (sealed, _) = disque::spare_state(&after, &[]).map_err(refuse)?;
            check(sealed, || "le volume n'est plus chiffré".to_string())?;
        } else {
            disque::spare_file(&after, "system/version").map_err(refuse)?;
        }
    }
    match scenario.verify {
        Some(verify) => verify(before, &after),
        None => Ok(()),
    }
}

/// Une sorte d'image : essai de relance, coupure, liste de révocation,
/// fichiers Intel d'essai.
type ImageKind<'a> = (bool, Option<&'a str>, build::TestCrl, bool);

/// Joue sur chaque machine de `rigs` les scénarios nommés (tous si
/// `names` est vide), une machine neuve pour chacun ; s'arrête au premier
/// échec. `esp` construit l'ESP ordinaire (`false`) ou celle du scénario
/// de relance (`true`) ; chacune n'est construite qu'au besoin, une fois.
pub fn run(
    esp: &dyn Fn(bool, Option<build::Cut>, build::TestCrl, bool) -> io::Result<PathBuf>,
    rigs: &[Rig],
    names: &[String],
) -> io::Result<()> {
    for name in names {
        check(SCENARIOS.iter().any(|s| s.name == name), || {
            format!("scénario inconnu : {name}")
        })?;
    }
    // Les ESP des scénarios, construites une fois par sorte d'image.
    let mut built: Vec<(ImageKind<'_>, PathBuf)> = Vec::new();
    // Les disques des scénarios, fabriqués une fois ; chaque machine reçoit
    // une copie.
    let mut disks: Option<[PathBuf; 7]> = None;
    for (i, rig) in rigs.iter().enumerate() {
        for scenario in &SCENARIOS {
            let name = scenario.name;
            if !names.is_empty() && !names.iter().any(|n| n == name) {
                continue;
            }
            // Chaque scénario dit s'il veut un contrôleur PS/2 ; celui
            // qui impose son mode n'est joué qu'une fois.
            let (width, height) = match scenario.mode {
                Some(_) if i > 0 => continue,
                Some(mode) => mode,
                None => (rig.width, rig.height),
            };
            let rig = &Rig {
                i8042: scenario.i8042,
                safe: scenario.safe,
                usb: scenario.usb,
                nvme: scenario.disk.is_some(),
                foreign: scenario.disk == Some(Spare::Foreign),
                net: None,
                gpu: scenario.gpu,
                decoy: scenario.decoy,
                rdrand: scenario.rdrand,
                https_failure: scenario.crl.failure(),
                width,
                height,
                ..*rig
            };
            let kind = (scenario.death, scenario.cut, scenario.crl, scenario.intel);
            let esp = if let Some((_, dir)) = built.iter().find(|(k, _)| *k == kind) {
                dir.clone()
            } else {
                let cut = match scenario.cut {
                    Some(step) => Some(
                        build::cut_of(step)
                            .ok_or_else(|| refuse(format!("étape de coupure inconnue : {step}")))?,
                    ),
                    None => None,
                };
                let dir = esp(scenario.death, cut, scenario.crl, scenario.intel)?;
                built.push((kind, dir.clone()));
                dir
            };
            let title = format!("{name} ({})", rig.label());
            let dir = build::work_dir()
                .join("scenarios")
                .join(format!("{name}-{}", rig.label()));
            if dir.exists() {
                fs::remove_dir_all(&dir)?;
            }
            fs::create_dir_all(&dir)?;
            let before = match scenario.disk {
                Some(spare) => {
                    let made = match &disks {
                        Some(made) => made.clone(),
                        None => disks
                            .insert(disque::make(&build::work_dir().join("disque"))?)
                            .clone(),
                    };
                    let pristine = &made[spare.index()];
                    fs::copy(pristine, dir.join(DISK_IMAGE))?;
                    Some(fs::read(pristine)?)
                }
                None => None,
            };
            let servers = if scenario.net {
                Some(TestServers::start()?)
            } else {
                None
            };
            let rig = &Rig {
                net: servers.as_ref().map(TestServers::ports),
                ..*rig
            };
            let mut result = play(
                scenario,
                &esp,
                &dir,
                rig,
                before.as_deref(),
                servers.as_ref(),
            );
            // Seule l'image d'essai (`death`) porte la sonde qui les appelle.
            if let (Ok(()), Some(servers), true) = (&result, &servers, scenario.death) {
                result = servers.check(&dir, scenario.crl.judge());
            }
            match result {
                Ok(()) => println!("{title} : ok"),
                Err(e) => return Err(refuse(format!("{title} : ÉCHEC — {e}"))),
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{
        ARDOISE_ALARMS, CLOCK_SLACK_SECS, Rig, UNBOUND_ACCOUNTS, announced_screen, ardoise_quiet,
        clock_checked, failed, failures, launcher_steps, panicked,
    };

    /// Les cinq lignes neuves d'Ardoise 0.21.8 : celle d'un volume non lié
    /// n'est admise, et exigée, que devant un tel volume ; les autres jamais.
    #[test]
    fn the_new_lines_of_ardoise_are_judged() {
        let unbound = format!("fs: x\r\n{UNBOUND_ACCOUNTS} to their application\r\n");
        assert!(ardoise_quiet("fs: x\r\n", false).is_ok());
        assert!(ardoise_quiet(&unbound, true).is_ok());
        assert!(ardoise_quiet(&unbound, false).is_err());
        assert!(ardoise_quiet("fs: x\r\n", true).is_err());
        for alarm in ARDOISE_ALARMS {
            assert!(ardoise_quiet(&format!("fs: {alarm}\r\n"), false).is_err());
        }
    }

    fn host_now() -> u64 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs()
    }

    #[test]
    fn the_clock_of_silex_must_be_the_one_of_the_host() {
        let now = host_now();
        assert!(clock_checked(&format!("x\nreseau: clock utc {now}\n")).is_ok());
        let late = now - CLOCK_SLACK_SECS - 60;
        let err = clock_checked(&format!("reseau: clock utc {late}\n")).unwrap_err();
        assert!(err.to_string().contains("écart"), "{err}");
        assert!(clock_checked("reseau: clock utc unknown\n").is_err());
        assert!(clock_checked("").is_err());
    }

    #[test]
    fn keys_are_cut_after_the_launcher_key_when_more_follow() {
        assert_eq!(launcher_steps(&["meta_l"]), [&["meta_l"][..]]);
        assert_eq!(launcher_steps(&["a", "b"]), [&["a", "b"][..]]);
        assert_eq!(
            launcher_steps(&["meta_l", "right", "ret"]),
            [&["meta_l"][..], &["right", "ret"][..]]
        );
        assert_eq!(
            launcher_steps(&["ret", "meta_l", "ret", "meta_l-ret"]),
            [&["ret", "meta_l"][..], &["ret", "meta_l-ret"][..]]
        );
        assert_eq!(launcher_steps(&[]), [&[][..] as &[&str]]);
    }

    #[test]
    fn without_a_disk_the_ext4_service_may_say_it_has_none() {
        let log = "ext4: FAILED no disk\r\ninit: ext4 exited (5), restarting\r\next4: FAILED no disk\r\nfs: FAILED no partition granted, nothing written\r\n";
        let disk = Rig {
            nvme: true,
            ..Rig::DEFAULT
        };
        assert_eq!(failures(log, &Rig::DEFAULT), 0);
        assert!(!failed(log, &Rig::DEFAULT));
        assert_eq!(failures(log, &disk), 3);
        assert!(failed(log, &disk));
        let other = format!("{log}ps2: FAILED killed by the scenario\r\n");
        assert_eq!(failures(&other, &Rig::DEFAULT), 1);
        assert!(failed(&other, &Rig::DEFAULT));
    }

    #[test]
    fn a_foreign_partition_is_refused_only_where_it_is_expected() {
        let log = "fs: FAILED foreign partition refused, nothing written\r\n";
        let disk = Rig {
            nvme: true,
            ..Rig::DEFAULT
        };
        let foreign = Rig {
            foreign: true,
            ..disk
        };
        assert_eq!(failures(log, &foreign), 0);
        assert_eq!(failures(log, &disk), 1);
        assert_eq!(failures(log, &Rig::DEFAULT), 1);
    }

    #[test]
    fn the_diagnostic_announcement_is_not_a_panic() {
        let said = "boot: diagnostic boot: the kernel reboots the machine 10 s after rest, at once after a panic\r\ndiagnostic: on, warm reboot 10 s after rest, at once after a panic\r\n";
        assert!(!panicked(said));
        assert!(panicked("boot: panic: selftest\r\n"));
        assert!(panicked(&format!("{said}kernel panic at main.rs\r\n")));
    }

    #[test]
    fn the_loader_line_gives_the_screen_size() {
        let log = "dmesg: none\r\nboot: screen: 640x480 BGR at 0x80000000, mode chosen by hand in the menu, firmware had 1280x800\r\nboot: gop: 2 handles, using #0\r\n";
        assert_eq!(announced_screen(log), Some((640, 480)));
    }

    #[test]
    fn a_log_without_the_loader_line_gives_no_size() {
        assert_eq!(announced_screen("boot: gop: 2 handles, using #0\r\n"), None);
        assert_eq!(announced_screen("boot: screen: none\r\n"), None);
    }
}
