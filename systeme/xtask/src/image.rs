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
    use basalte_manifest::{Band, Cap, Service, text};

    use super::*;

    /// Les services du manifeste, cherchés par leur nom ; leur indice est
    /// celui que donnent `endpoint:` et `registry:`.
    fn by_name(services: &[Service]) -> impl Fn(&str) -> u8 + '_ {
        |name| {
            let at = services.iter().position(|s| s.name() == name);
            u8::try_from(at.unwrap_or_else(|| panic!("service {name} absent"))).unwrap()
        }
    }

    #[test]
    fn the_driver_alone_holds_the_i8042_and_the_desktop_can_only_call_it() {
        let manifest = text::parse(BUREAU_MANIFEST).unwrap();
        let services = manifest.services();
        let index = by_name(services);
        let service = |name: &str| &services[usize::from(index(name))];
        let (ps2, devmgr, usb, inventory) = (
            service("ps2"),
            service("devmgr"),
            service("xhci"),
            service("inventory"),
        );
        // Le gestionnaire de périphériques tient seul les racines du
        // matériel ; le pilote xHCI n'en tient plus aucune.
        assert_eq!(devmgr.source(), "quartz-devmgr");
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
        assert_eq!(inventory.source(), "quartz-inventory");
        assert_eq!(
            inventory.caps(),
            [Cap::Receive, Cap::Acpi, Cap::DeviceRoot, Cap::Log]
        );
        // L'ordre fixe les poignées de chaque processus, à partir de 2.
        assert_eq!(ps2.source(), "quartz-ps2d");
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
        assert_eq!(usb.source(), "quartz-xhcid");
        assert!(matches!(
            usb.caps(),
            [Cap::Receive, Cap::Registry(_, 0x1000), Cap::Log]
        ));
        assert_eq!(usb.band, Band::Service);
        let bureau = service("bureau");
        assert_eq!(bureau.source(), "bureau");
        // L'écran, les deux pilotes d'entrées, le service de fichiers,
        // l'inventaire, son journal, l'arrêt, puis le volume en mémoire :
        // ni port ni interruption, ni périphérique, ni disque. Ces places
        // sont les poignées 2 à 9 de `systeme/bureau/src/main.rs`.
        assert_eq!(
            bureau.caps(),
            [
                Cap::Framebuffer,
                Cap::Endpoint(index("ps2")),
                Cap::Endpoint(index("xhci")),
                Cap::Endpoint(index("fs")),
                Cap::Endpoint(index("inventory")),
                Cap::Log,
                Cap::Power,
                Cap::Endpoint(index("memoire")),
            ]
        );
        assert_eq!(bureau.band, Band::Session);
    }

    /// Le disque : le pilote NVMe reçoit son contrôleur du gestionnaire ;
    /// son point d'appel, qui est le droit d'écrire, ne va qu'aux deux
    /// relais de Quartz — celui de lecture seule, dont le binaire n'envoie
    /// aucune écriture, et celui d'écriture, borné à la partition d'essai.
    /// Le service de fichiers n'appelle que ce dernier ; `ext4d` que le
    /// premier ; le bureau que les services de fichiers. Service par
    /// service, personne d'autre ne peut faire écrire le disque.
    #[test]
    fn only_the_partition_relay_may_have_the_disk_written() {
        let manifest = text::parse(BUREAU_MANIFEST).unwrap();
        let services = manifest.services();
        let index = by_name(services);
        let [devmgr, nvme, disk, partition, files, memory, ext4, bureau] = [
            "devmgr",
            "nvme",
            "disk",
            "partition",
            "fs",
            "memoire",
            "ext4",
            "bureau",
        ]
        .map(&index);
        let service = |i: u8| &services[usize::from(i)];
        assert_eq!(service(nvme).source(), "quartz-nvmed");
        assert_eq!(
            service(nvme).caps(),
            [Cap::Receive, Cap::Registry(devmgr, 0x2), Cap::Log]
        );
        for (relay, source) in [(disk, "quartz-diskd"), (partition, "quartz-partd")] {
            assert_eq!(service(relay).source(), source);
            assert_eq!(
                service(relay).caps(),
                [Cap::Receive, Cap::Endpoint(nvme), Cap::Log]
            );
            assert_eq!(service(relay).after, 1 << nvme);
        }
        assert_eq!(service(files).source(), "ardoised");
        assert_eq!(
            service(files).caps(),
            [Cap::Receive, Cap::Endpoint(partition), Cap::Log]
        );
        assert_eq!(service(files).after, 1 << partition);
        assert_eq!(service(memory).source(), "ardoised-memoire");
        assert_eq!(service(memory).caps(), [Cap::Receive, Cap::Log]);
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
            let name = s.name();
            // Le droit d'écrire le disque : aux deux relais seuls.
            assert_eq!(calls(nvme), ["disk", "partition"].contains(&name), "{name}");
            // Écrire la partition d'essai : au service de fichiers seul.
            assert_eq!(calls(partition), name == "fs", "{name}");
            // Lire tout le disque : à `ext4d` seul.
            assert_eq!(calls(disk), name == "ext4", "{name}");
            // Les fichiers : au bureau seul.
            assert_eq!(calls(files) || calls(memory), name == "bureau", "{name}");
            // Le pilote de stockage du gestionnaire : au pilote NVMe seul.
            let storage = s
                .caps()
                .iter()
                .any(|c| matches!(c, Cap::Registry(_, mask) if mask & 0x2 != 0));
            assert_eq!(storage, name == "nvme", "{name}");
            // Ni les racines du matériel, ni la mémoire de transfert hors
            // du gestionnaire et de l'inventaire.
            if !["devmgr", "inventory"].contains(&name) {
                assert!(
                    !s.caps()
                        .iter()
                        .any(|c| matches!(c, Cap::DeviceRoot | Cap::Dma | Cap::IrqRoot)),
                    "{name}"
                );
            }
        }
        // Le bureau n'atteint le disque que par le service de fichiers.
        assert!(!service(bureau).caps().contains(&Cap::Endpoint(nvme)));
    }

    /// Le réseau : le pilote virtio-net reçoit sa carte du gestionnaire
    /// (classe réseau, masque 0x4) ; son point d'appel, qui est le droit
    /// d'envoyer des trames, ne va qu'au gestionnaire de réseau, qui ne
    /// reçoit rien d'autre que son journal.
    #[test]
    fn only_the_network_manager_may_send_frames() {
        let manifest = text::parse(BUREAU_MANIFEST).unwrap();
        let services = manifest.services();
        let index = by_name(services);
        let [devmgr, net, reseau] = ["devmgr", "net", "reseau"].map(&index);
        let service = |i: u8| &services[usize::from(i)];
        assert_eq!(service(net).source(), "quartz-netd");
        assert_eq!(
            service(net).caps(),
            [Cap::Receive, Cap::Registry(devmgr, 0x4), Cap::Log]
        );
        assert_eq!(service(net).after, 1 << devmgr);
        assert_eq!(service(reseau).source(), "reseau");
        // Poignée 2 : le pilote (`systeme/reseau/src/service.rs`).
        assert_eq!(service(reseau).caps(), [Cap::Endpoint(net), Cap::Log]);
        assert_eq!(service(reseau).after, 1 << net);
        assert_eq!(service(reseau).band, Band::Service);
        for s in services {
            let name = s.name();
            let calls = s.caps().contains(&Cap::Endpoint(net));
            assert_eq!(calls, name == "reseau", "{name}");
            let network = s
                .caps()
                .iter()
                .any(|c| matches!(c, Cap::Registry(_, mask) if mask & 0x4 != 0));
            assert_eq!(network, name == "net", "{name}");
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
