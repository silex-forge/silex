//! Image de démarrage de Silex : les programmes et le manifeste du bureau,
//! composés par `basalte-image`.

/// Manifeste du premier bureau.
pub const BUREAU_MANIFEST: &str = include_str!("../../manifestes/bureau.silex");

/// Les clients des services de fichiers d'Ardoise (0.17.0), par leur nom
/// au manifeste : espace (`partage` : `home`, et un dossier privé par
/// poignée ; `prive` : son dossier `prive/<nom>` seulement) et fichiers que
/// le service reprend de `home` dans ce dossier au premier démarrage d'un
/// volume d'avant. Un service qui appelle `fs` ou `memoire` sans être ici
/// est refusé par Ardoise ; les essais du manifeste l'exigent.
pub const FILES_CLIENTS: [(&str, &str, &[&str]); 3] = [
    ("bureau", "partage", &[]),
    ("reseau", "prive", &[".reseau"]),
    ("reglages", "prive", &[".reglages"]),
];

/// La table des clients d'`ardoised` (`ARDOISE_CLIENTS`) : pour chaque
/// client de [`FILES_CLIENTS`], `rang:nom:espace[:fichier,…]`, entrées
/// séparées par `;`. Le rang est la place du service dans le manifeste
/// compris (ordre de lancement, tri de `after`) : l'étiquette qu'`init`
/// pose sur sa poignée `endpoint:fs`, que le client ne peut ni changer ni
/// forger. Jamais écrite à la main : elle suit le manifeste.
pub fn ardoise_clients(text: &str) -> Result<String, String> {
    let manifest = basalte_manifest::text::parse(text).map_err(|e| format!("manifeste : {e:?}"))?;
    let services = manifest.services();
    let mut entries = Vec::new();
    for (name, space, files) in FILES_CLIENTS {
        let rank = services
            .iter()
            .position(|s| s.name() == name)
            .ok_or_else(|| format!("table des clients : service {name} absent du manifeste"))?;
        let mut entry = format!("{rank}:{name}:{space}");
        if !files.is_empty() {
            entry.push(':');
            entry.push_str(&files.join(","));
        }
        entries.push(entry);
    }
    Ok(entries.join(";"))
}

/// Image de démarrage : `programs` (`init` d'abord) puis le manifeste
/// `text` compilé contre eux.
pub fn boot_image(programs: &[(&str, Vec<u8>)], text: &str) -> Result<Vec<u8>, String> {
    let programs: Vec<(&str, &[u8])> = programs.iter().map(|(n, b)| (*n, b.as_slice())).collect();
    basalte_image::boot_image(&programs, text).map_err(|e| format!("image de démarrage : {e}"))
}

/// Comme [`boot_image`], avec des entrées de données (nom, octets) posées
/// telles quelles entre les programmes et le manifeste : le micrologiciel
/// de la carte Wi-Fi, le réseau enregistré. Un service qui tient la
/// capacité `boot-image` les lit ; aucune ne peut être une `source`.
pub fn boot_image_with_data(
    programs: &[(&str, Vec<u8>)],
    data: &[(&str, Vec<u8>)],
    text: &str,
) -> Result<Vec<u8>, String> {
    if data.is_empty() {
        return boot_image(programs, text);
    }
    let fail = |e: &dyn std::fmt::Display| format!("image de démarrage : {e}");
    for (name, bytes) in programs {
        basalte_elf::pie::Pie::parse(bytes).map_err(|e| fail(&format!("{name} : {e:?}")))?;
    }
    let pages = |source: &str| {
        programs
            .iter()
            .find(|(name, _)| *name == source)
            .and_then(|(_, bytes)| basalte_image::program_pages(bytes))
    };
    let table = basalte_image::compile_manifest(text, &pages).map_err(|e| fail(&e))?;
    pack_with_data(programs, data, &table)
}

/// Range les programmes, les données puis la table du manifeste ; un nom
/// pris deux fois est refusé.
fn pack_with_data(
    programs: &[(&str, Vec<u8>)],
    data: &[(&str, Vec<u8>)],
    table: &[u8],
) -> Result<Vec<u8>, String> {
    let mut entries: Vec<(&str, &[u8])> = Vec::new();
    for (name, bytes) in programs.iter().chain(data) {
        if *name == basalte_image::MANIFEST_ENTRY || entries.iter().any(|(n, _)| n == name) {
            return Err(format!("image de démarrage : nom {name} pris deux fois"));
        }
        entries.push((name, bytes.as_slice()));
    }
    entries.push((basalte_image::MANIFEST_ENTRY, table));
    basalte_image::pack(&entries).map_err(|e| format!("image de démarrage : {e}"))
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
        // l'aiguillage (inventaire, réglages, réseau, arrêt), son journal,
        // le pilote de la carte graphique, puis le volume en mémoire : ni
        // port ni interruption, ni périphérique, ni disque, ni l'arrêt
        // lui-même. Ces places sont les poignées 2 à 9 de
        // `systeme/bureau/src/main.rs`.
        assert_eq!(
            bureau.caps(),
            [
                Cap::Framebuffer,
                Cap::Endpoint(index("ps2")),
                Cap::Endpoint(index("xhci")),
                Cap::Endpoint(index("fs")),
                Cap::Endpoint(index("aiguillage")),
                Cap::Log,
                Cap::Endpoint(index("gpu")),
                Cap::Endpoint(index("memoire")),
            ]
        );
        assert_eq!(bureau.band, Band::Session);
        // `arret` : son point d'appel, l'arrêt, le pilote Wi-Fi (poignée 4
        // de `systeme/arret/src/main.rs`) et son journal ; il est seul à
        // tenir l'arrêt, et seul l'aiguillage l'appelle, pour le bureau.
        let arret = service("arret");
        assert_eq!(arret.source(), "arret");
        assert_eq!(
            arret.caps(),
            [
                Cap::Receive,
                Cap::Power,
                Cap::Endpoint(index("wifi")),
                Cap::Log
            ]
        );
        for s in services {
            assert_eq!(
                s.caps().contains(&Cap::Power),
                s.name() == "arret",
                "{}",
                s.name()
            );
            assert_eq!(
                s.caps().contains(&Cap::Endpoint(index("arret"))),
                s.name() == "aiguillage",
                "{}",
                s.name()
            );
        }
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
            // Les fichiers en mémoire : au bureau seul ; ceux de la
            // partition d'essai : au bureau, au magasin des réglages et au
            // gestionnaire de réseau (les réseaux enregistrés).
            assert_eq!(calls(memory), name == "bureau", "{name}");
            assert_eq!(
                calls(files),
                ["bureau", "reglages", "reseau"].contains(&name),
                "{name}"
            );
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

    /// Le réseau : les pilotes virtio-net et Wi-Fi reçoivent leur carte du
    /// gestionnaire (classe réseau, masque 0x4) ; leurs points d'appel, qui
    /// sont le droit d'envoyer des trames, ne vont qu'au gestionnaire de
    /// réseau, qui ne reçoit rien d'autre que son journal et l'image de
    /// démarrage (le réseau enregistré).
    #[test]
    fn only_the_network_manager_may_send_frames() {
        let manifest = text::parse(BUREAU_MANIFEST).unwrap();
        let services = manifest.services();
        let index = by_name(services);
        let [devmgr, net, wifi, reseau] = ["devmgr", "net", "wifi", "reseau"].map(&index);
        let service = |i: u8| &services[usize::from(i)];
        assert_eq!(service(net).source(), "quartz-netd");
        assert_eq!(
            service(net).caps(),
            [Cap::Receive, Cap::Registry(devmgr, 0x4), Cap::Log]
        );
        assert_eq!(service(net).after, 1 << devmgr);
        assert_eq!(service(wifi).source(), "quartz-wifid");
        assert_eq!(
            service(wifi).caps(),
            [
                Cap::Receive,
                Cap::Registry(devmgr, 0x4),
                Cap::Log,
                Cap::BootImage
            ]
        );
        assert_eq!(service(wifi).after, 1 << devmgr);
        assert_eq!(service(reseau).source(), "reseau");
        // Poignées 2 et 3 : les pilotes, 7 : le service de fichiers
        // (`systeme/reseau/src/service.rs`).
        let files = index("fs");
        assert_eq!(
            service(reseau).caps(),
            [
                Cap::Endpoint(net),
                Cap::Endpoint(wifi),
                Cap::Log,
                Cap::BootImage,
                Cap::Receive,
                Cap::Endpoint(files),
            ]
        );
        assert_eq!(
            service(reseau).after,
            (1 << net) | (1 << wifi) | (1 << files)
        );
        assert_eq!(service(reseau).band, Band::Service);
        for s in services {
            let name = s.name();
            // Le réseau : à `reseau` seul ; `arret` n'appelle le pilote
            // Wi-Fi que pour éteindre la carte avant l'arrêt.
            assert_eq!(
                s.caps().contains(&Cap::Endpoint(net)),
                name == "reseau",
                "{name}"
            );
            assert_eq!(
                s.caps().contains(&Cap::Endpoint(wifi)),
                name == "reseau" || name == "arret",
                "{name}"
            );
            let network = s
                .caps()
                .iter()
                .any(|c| matches!(c, Cap::Registry(_, mask) if mask & 0x4 != 0));
            assert_eq!(network, name == "net" || name == "wifi", "{name}");
        }
    }

    /// Les réglages : `reglagesd` n'a que son point de réception, le
    /// service de fichiers de la partition d'essai (poignée 3 de
    /// `systeme/reglages/src/main.rs`) et son journal. L'aiguillage tient
    /// les points d'appel de l'inventaire, de `reglagesd` et de `reseau`
    /// (poignées 3 à 5 de `systeme/aiguillage/src/main.rs`), et lui seul ;
    /// seul le bureau l'appelle.
    #[test]
    fn settings_and_the_switch_hold_the_least() {
        let manifest = text::parse(BUREAU_MANIFEST).unwrap();
        let services = manifest.services();
        let index = by_name(services);
        let [files, inventory, reglages, reseau, aiguillage, arret] = [
            "fs",
            "inventory",
            "reglages",
            "reseau",
            "aiguillage",
            "arret",
        ]
        .map(&index);
        let service = |i: u8| &services[usize::from(i)];
        assert_eq!(service(reglages).source(), "reglagesd");
        assert_eq!(
            service(reglages).caps(),
            [Cap::Receive, Cap::Endpoint(files), Cap::Log]
        );
        assert_eq!(service(reglages).after, 1 << files);
        assert_eq!(service(reglages).band, Band::Service);
        assert_eq!(service(aiguillage).source(), "aiguillage");
        assert_eq!(
            service(aiguillage).caps(),
            [
                Cap::Receive,
                Cap::Endpoint(inventory),
                Cap::Endpoint(reglages),
                Cap::Endpoint(reseau),
                Cap::Log,
                Cap::Endpoint(arret),
            ]
        );
        assert_eq!(
            service(aiguillage).after,
            (1 << inventory) | (1 << reglages) | (1 << arret)
        );
        for s in services {
            let calls = |target: u8| s.caps().contains(&Cap::Endpoint(target));
            let name = s.name();
            for target in [inventory, reglages, reseau, arret] {
                assert_eq!(calls(target), name == "aiguillage", "{name}");
            }
            assert_eq!(calls(aiguillage), name == "bureau", "{name}");
        }
    }

    /// La carte graphique : son pilote la reçoit seul du gestionnaire
    /// (classe 0x03, masque 0x8) — un autre service qui tiendrait
    /// `registry:0x8` pourrait la réclamer avant lui — et seul le bureau,
    /// le compositeur, l'appelle.
    #[test]
    fn only_the_gpu_driver_claims_the_card_and_only_the_desktop_calls_it() {
        let manifest = text::parse(BUREAU_MANIFEST).unwrap();
        let services = manifest.services();
        let index = by_name(services);
        let [gpu, devmgr] = ["gpu", "devmgr"].map(&index);
        let driver = &services[usize::from(gpu)];
        assert_eq!(driver.source(), "quartz-gpud");
        assert_eq!(
            driver.caps(),
            [Cap::Receive, Cap::Registry(devmgr, 0x8), Cap::Log]
        );
        assert_eq!(driver.after, 1 << devmgr);
        assert_eq!(driver.band, Band::Service);
        for s in services {
            let claims = s
                .caps()
                .iter()
                .any(|c| matches!(c, Cap::Registry(_, mask) if mask & 0x8 != 0));
            assert_eq!(claims, s.name() == "gpu", "{}", s.name());
            assert_eq!(
                s.caps().contains(&Cap::Endpoint(gpu)),
                s.name() == "bureau",
                "{}",
                s.name()
            );
        }
    }

    /// La table des clients d'Ardoise suit le manifeste : le rang de chaque
    /// client est sa place dans le manifeste compris ; les deux services de
    /// fichiers posent eux-mêmes ces étiquettes (`receive+tag`) ; tout
    /// service qui les appelle est dans la table, et seulement eux.
    #[test]
    fn the_files_table_follows_the_manifest() {
        let manifest = text::parse(BUREAU_MANIFEST).unwrap();
        let services = manifest.services();
        let index = by_name(services);
        let table = ardoise_clients(BUREAU_MANIFEST).unwrap();
        let [bureau, reseau, reglages] = ["bureau", "reseau", "reglages"].map(&index);
        assert_eq!(
            table,
            format!(
                "{bureau}:bureau:partage;{reseau}:reseau:prive:.reseau;\
                 {reglages}:reglages:prive:.reglages"
            )
        );
        // La valeur calculée à la main par Ardoise pour ce manifeste.
        assert_eq!(
            table,
            "18:bureau:partage;15:reseau:prive:.reseau;16:reglages:prive:.reglages"
        );
        let [files, memory] = ["fs", "memoire"].map(&index);
        for server in [files, memory] {
            let s = &services[usize::from(server)];
            assert!(s.tags(), "{} sans receive+tag", s.name());
        }
        for s in services {
            let calls = |t: u8| s.caps().contains(&Cap::Endpoint(t));
            let listed = FILES_CLIENTS.iter().any(|(name, ..)| *name == s.name());
            assert_eq!(calls(files) || calls(memory), listed, "{}", s.name());
        }
        assert!(ardoise_clients("[a]\nsource = boot:a\n").is_err());
    }

    /// Le bureau n'a aucun moyen d'atteindre `prive/reseau` : Ardoise ne
    /// donne ce dossier qu'à l'étiquette de `reseau`, que seul `init` pose et
    /// qui ne se transmet que par `endpoint:fs+give`, que personne ne tient ;
    /// le bureau a son propre rang, `partage` (`home`) ; et ses autres
    /// chemins vers `reseau` (l'aiguillage) ne portent pas de fichiers :
    /// l'aiguillage n'appelle aucun service de fichiers, et `reseau` ne
    /// donne rien.
    #[test]
    fn the_desktop_has_no_way_to_the_network_private_folder() {
        let manifest = text::parse(BUREAU_MANIFEST).unwrap();
        let services = manifest.services();
        let index = by_name(services);
        let [files, memory, bureau, reseau, aiguillage] =
            ["fs", "memoire", "bureau", "reseau", "aiguillage"].map(&index);
        let table = ardoise_clients(BUREAU_MANIFEST).unwrap();
        let entries: Vec<Vec<&str>> = table.split(';').map(|e| e.split(':').collect()).collect();
        let rank_of = |name: &str| {
            entries
                .iter()
                .find(|e| e[1] == name)
                .map(|e| e[0].parse::<u8>().unwrap())
        };
        // Un rang par client, chacun le sien.
        assert_eq!(rank_of("reseau"), Some(reseau));
        assert_eq!(rank_of("bureau"), Some(bureau));
        assert_ne!(bureau, reseau);
        let space = |name: &str| entries.iter().find(|e| e[1] == name).unwrap()[2];
        assert_eq!(space("reseau"), "prive");
        assert_eq!(space("bureau"), "partage");
        for s in services {
            for server in [files, memory] {
                // L'identité ne se transmet pas : personne ne donne sa
                // poignée d'un service de fichiers.
                assert!(!s.gives(Cap::Endpoint(server)), "{}", s.name());
            }
        }
        // `reseau` ne donne rien ; l'aiguillage n'appelle aucun service de
        // fichiers ; le bureau n'appelle `reseau` que par l'aiguillage.
        let service = |i: u8| &services[usize::from(i)];
        assert!(
            service(reseau)
                .caps()
                .iter()
                .all(|c| !service(reseau).gives(*c)),
            "reseau donne une capacité"
        );
        for server in [files, memory] {
            assert!(!service(aiguillage).caps().contains(&Cap::Endpoint(server)));
        }
        assert!(!service(bureau).caps().contains(&Cap::Endpoint(reseau)));
        assert!(!service(bureau).caps().contains(&Cap::Receive));
    }

    /// Les données (micrologiciel, réseau enregistré) entrent dans l'image
    /// telles quelles, après les programmes ; aucune ne peut être la source
    /// d'un service.
    #[test]
    fn data_entries_are_packed_as_is_and_are_not_programs() {
        let data = [("rtw8851b_fw", vec![1, 2, 3]), ("reseau-wifi", vec![4])];
        let image = pack_with_data(&[("init", vec![0xAA])], &data, b"table").unwrap();
        let parsed = basalte_bootimg::Image::parse(&image).unwrap();
        for (name, bytes) in &data {
            let entry = parsed.find(name).unwrap();
            assert_eq!(parsed.bytes(&entry), bytes.as_slice());
        }
        let manifest = parsed.find(basalte_image::MANIFEST_ENTRY).unwrap();
        assert_eq!(parsed.bytes(&manifest), b"table");
        let err = boot_image_with_data(&[], &data, BUREAU_MANIFEST).unwrap_err();
        assert!(err.starts_with("image de démarrage : "), "{err}");
        let clash = [("init", vec![0])];
        assert!(pack_with_data(&[("init", vec![0xAA])], &clash, b"t").is_err());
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
