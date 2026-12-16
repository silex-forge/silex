//! Image de démarrage de Silex : les programmes et le manifeste du bureau,
//! composés par `basalte-image`.

/// Manifeste du premier bureau.
pub const BUREAU_MANIFEST: &str = include_str!("../../manifestes/bureau.silex");

/// Image de démarrage : `programs` (`init` d'abord) puis le manifeste
/// `text` compilé contre eux.
pub fn boot_image(programs: &[(&str, Vec<u8>)], text: &str) -> Result<Vec<u8>, String> {
    let programs: Vec<(&str, &[u8])> = programs.iter().map(|(n, b)| (*n, b.as_slice())).collect();
    basalte_image::boot_image(&programs, text).map_err(|e| format!("image de démarrage : {e}"))
}

#[cfg(test)]
mod tests {
    use basalte_manifest::{Band, Cap, text};

    use super::*;

    #[test]
    fn the_driver_alone_holds_the_i8042_and_the_desktop_can_only_call_it() {
        let manifest = text::parse(BUREAU_MANIFEST).unwrap();
        let [ps2, devmgr, usb, inventory, files, bureau, ..] = manifest.services() else {
            panic!("dix services attendus");
        };
        // Le gestionnaire de périphériques tient seul les racines du
        // matériel ; le pilote xHCI n'en tient plus aucune.
        assert_eq!(
            (devmgr.name(), devmgr.source()),
            ("devmgr", "quartz-devmgr")
        );
        assert_eq!(
            devmgr.caps(),
            [
                Cap::Receive,
                Cap::Acpi,
                Cap::DeviceRoot,
                Cap::Dma,
                Cap::IrqRoot,
                Cap::Log
            ]
        );
        // Le service de fichiers ne tient aucun matériel.
        assert_eq!((files.name(), files.source()), ("fs", "ardoised"));
        assert_eq!(files.caps(), [Cap::Receive, Cap::Log]);
        assert_eq!(
            (inventory.name(), inventory.source()),
            ("inventory", "quartz-inventory")
        );
        assert_eq!(
            inventory.caps(),
            [Cap::Receive, Cap::Acpi, Cap::DeviceRoot, Cap::Log]
        );
        // L'ordre fixe les poignées de chaque processus, à partir de 2.
        assert_eq!((ps2.name(), ps2.source()), ("ps2", "quartz-ps2d"));
        assert_eq!(
            ps2.caps(),
            [
                Cap::Receive,
                Cap::Ports(0x60, 1),
                Cap::Ports(0x64, 1),
                Cap::Irq(1),
                Cap::Irq(12),
                Cap::Log,
            ]
        );
        assert_eq!(ps2.band, Band::Service);
        assert_eq!((usb.name(), usb.source()), ("xhci", "quartz-xhcid"));
        assert!(matches!(
            usb.caps(),
            [Cap::Receive, Cap::Registry(_, 0x1000), Cap::Log]
        ));
        assert_eq!(usb.band, Band::Service);
        assert_eq!((bureau.name(), bureau.source()), ("bureau", "bureau"));
        // L'écran, les deux pilotes, son journal, l'arrêt : ni port ni
        // interruption, ni périphérique.
        assert!(matches!(
            bureau.caps(),
            [
                Cap::Framebuffer,
                Cap::Endpoint(_),
                Cap::Endpoint(_),
                Cap::Endpoint(_),
                Cap::Endpoint(_),
                Cap::Log,
                Cap::Power
            ]
        ));
        assert_eq!(bureau.band, Band::Session);
    }

    /// Le disque, en lecture seule : le pilote NVMe reçoit son contrôleur
    /// du gestionnaire ; son point d'appel, qui est le droit d'écrire, ne
    /// va qu'au relais ; `ext4d` n'appelle que le relais, `racine` que
    /// `ext4d`. Le bureau ne tient aucun des trois.
    #[test]
    fn only_the_read_only_relay_may_call_the_disk_driver() {
        let manifest = text::parse(BUREAU_MANIFEST).unwrap();
        let services = manifest.services();
        let index = |name: &str| {
            let at = services.iter().position(|s| s.name() == name);
            u8::try_from(at.unwrap_or_else(|| panic!("service {name} absent"))).unwrap()
        };
        let [devmgr, nvme, disk, ext4] = ["devmgr", "nvme", "disk", "ext4"].map(index);
        let service = |i: u8| &services[usize::from(i)];
        assert_eq!(service(nvme).source(), "quartz-nvmed");
        assert_eq!(
            service(nvme).caps(),
            [Cap::Receive, Cap::Registry(devmgr, 0x2), Cap::Log]
        );
        assert_eq!(service(disk).source(), "quartz-diskd");
        assert_eq!(
            service(disk).caps(),
            [Cap::Receive, Cap::Endpoint(nvme), Cap::Log]
        );
        assert_eq!(service(ext4).source(), "ext4d");
        assert_eq!(
            service(ext4).caps(),
            [Cap::Receive, Cap::Endpoint(disk), Cap::Log]
        );
        assert_eq!(service(ext4).after, 1 << disk);
        let racine = service(index("racine"));
        assert_eq!(racine.source(), "racine");
        assert_eq!(racine.caps(), [Cap::Endpoint(ext4), Cap::Log]);
        for s in services {
            let calls = |target: u8| s.caps().contains(&Cap::Endpoint(target));
            // Le droit d'écrire : au relais seul.
            assert_eq!(calls(nvme), s.name() == "disk", "{}", s.name());
            // Le droit de lire tout le disque : à `ext4d` seul.
            assert_eq!(calls(disk), s.name() == "ext4", "{}", s.name());
            // Le pilote de stockage du gestionnaire : au pilote NVMe seul.
            let storage = s
                .caps()
                .iter()
                .any(|c| matches!(c, Cap::Registry(_, mask) if mask & 0x2 != 0));
            assert_eq!(storage, s.name() == "nvme", "{}", s.name());
        }
    }

    #[test]
    fn a_manifest_naming_a_missing_program_is_refused() {
        let err = boot_image(&[], BUREAU_MANIFEST).unwrap_err();
        assert!(err.starts_with("image de démarrage : "), "{err}");
    }

    #[test]
    fn a_program_that_is_not_a_position_independent_executable_is_refused() {
        let err = boot_image(&[("init", vec![0xAA; 64])], BUREAU_MANIFEST).unwrap_err();
        assert!(
            err.starts_with("image de démarrage : ") && err.contains("init"),
            "{err}"
        );
    }
}
