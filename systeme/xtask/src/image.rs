//! Image de démarrage de Silex : les programmes et le manifeste du bureau,
//! composés par `basalte-image`.

/// Manifeste du premier bureau.
pub const BUREAU_MANIFEST: &str = include_str!("../../manifestes/bureau.silex");

/// Capacités de `reseau` dans le manifeste du dépôt : l'entrée du réseau
/// enregistré, seule (`boot-entry:`, Basalte 0.29.0).
const RESEAU_ENTRY: &str = "boot-entry:reseau-wifi,";

/// Capacités du pilote Wi-Fi dans le manifeste du dépôt : son micrologiciel
/// par son entrée seule (`boot-entry:`, Quartz 0.34.0), jamais l'image
/// entière.
const WIFI_ENTRY: &str = ", boot-entry:rtw8851b_fw]";

/// La table des droits par puce du gestionnaire de périphériques
/// (Quartz 0.35.0), posée dans chaque image comme entrée `chip_rights`.
pub const CHIP_RIGHTS: &str = include_str!("../../manifestes/puces.txt");

/// Capacités du pilote Intel dans le manifeste du dépôt : son
/// micrologiciel et son PNVM par leurs entrées seules (Quartz 0.39.1).
const IWL_ENTRIES: &str = ", boot-entry:iwl_ucode, boot-entry:iwl_pnvm]";

/// L'entrée du shell dans le manifeste du dépôt, à `terminal` seul.
const SHELL_ENTRIES: &str = ", boot-entry:nacre]";

/// Les micrologiciels et le shell que porte l'image ; chacun donne au
/// service qui le lit
/// la capacité de son entrée, et elle seule.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Firmware {
    /// Celui de la carte Realtek (`rtw8851b_fw`).
    pub wifi: bool,
    /// Celui de la carte Intel AX211 (`iwl_ucode`).
    pub iwl_ucode: bool,
    /// Le PNVM de la carte Intel (`iwl_pnvm`).
    pub iwl_pnvm: bool,
    /// Le shell des fenêtres de « Terminal » (`nacre`).
    pub shell: bool,
}

#[cfg(test)]
impl Firmware {
    /// Tous : le manifeste du dépôt.
    pub const ALL: Self = Self {
        wifi: true,
        iwl_ucode: true,
        iwl_pnvm: true,
        shell: true,
    };
    /// Aucun.
    pub const NONE: Self = Self {
        wifi: false,
        iwl_ucode: false,
        iwl_pnvm: false,
        shell: false,
    };
}

/// Le manifeste de l'image : celui du dépôt, moins les entrées de
/// micrologiciel que l'image ne porte pas ; pour l'image
/// d'essai (`test`), `reseau` reçoit en plus l'entrée de la racine de
/// l'autorité d'essai, que sa sonde HTTPS croit seule, et celle de sa
/// liste de révocation, qui ne sont que dans cette image. Un micrologiciel
/// absent retire au pilote sa capacité d'entrée : `init` ne lance pas un
/// service dont une entrée manque, et le pilote dit au journal qu'il n'a
/// pas de micrologiciel au lieu de lire.
pub fn manifest(test: bool, firmware: Firmware) -> String {
    assert_eq!(BUREAU_MANIFEST.matches(WIFI_ENTRY).count(), 1);
    assert_eq!(BUREAU_MANIFEST.matches(IWL_ENTRIES).count(), 1);
    assert_eq!(BUREAU_MANIFEST.matches(SHELL_ENTRIES).count(), 1);
    let mut text = BUREAU_MANIFEST.to_string();
    if !firmware.wifi {
        text = text.replacen(WIFI_ENTRY, "]", 1);
    }
    let mut intel = String::new();
    if firmware.iwl_ucode {
        intel.push_str(", boot-entry:iwl_ucode");
    }
    if firmware.iwl_pnvm {
        intel.push_str(", boot-entry:iwl_pnvm");
    }
    intel.push(']');
    text = text.replacen(IWL_ENTRIES, &intel, 1);
    if !firmware.shell {
        text = text.replacen(SHELL_ENTRIES, "]", 1);
    }
    if test {
        let with_root = format!(
            "{RESEAU_ENTRY} boot-entry:{}, boot-entry:{},",
            silex_reseau::TEST_ROOT_ENTRY,
            silex_reseau::TEST_CRL_ENTRY
        );
        assert_eq!(text.matches(RESEAU_ENTRY).count(), 1);
        text = text.replacen(RESEAU_ENTRY, &with_root, 1);
    }
    text
}

/// Ce que les images d'essai de la carte graphique Intel (`cargo xtask
/// intel`) ajoutent au manifeste livré, après toutes ses sections : les rangs
/// des autres services, leurs identités, ne bougent pas.
///
/// `retour` garde le journal sur la partition d'essai et redémarre la
/// machine. Avec lui l'arrêt et la relecture du journal ont un second
/// détenteur, dans ces images seulement.
const TRIAL_RETURN: &str = "
[retour]
source = boot:retourd
after = [fs]
caps = [endpoint:fs, power, log-read, log]
quota = 4M
priority = service
restart = 5/30s
";

/// L'examen de la carte Intel et la reprise de l'écran jouée à blanc (Quartz
/// 0.51.1), la seule section que l'image `lecture` a et que l'image `a` n'a pas.
/// Son quota paie l'image qu'il compose (3840 × 2160 au plus).
///
/// Le noyau peint le journal à l'écran jusqu'à ce que le bureau, dont c'est
/// le premier geste, prenne le tampon : les lignes de l'examen doivent venir
/// après. Il part donc après lui ; ce n'est qu'une avance, pas une garantie :
/// l'essai juge l'ordre au journal. Dans la bande des services, pour suivre
/// le balayage de la carte.
const TRIAL_CARD: &str = "
[igd]
source = boot:quartz-igdd
after = [devmgr, bureau]
caps = [registry:0x02030000, log]
quota = 40M
priority = service
restart = never
";

/// La table des droits par puce de ces images, la même dans les deux : les
/// deux cartes d'affichage Intel examinées, et elles seules. Les cartes
/// Wi-Fi n'y sont pas : aucune n'est confiée à son pilote.
pub const TRIAL_CHIP_RIGHTS: &str = "0x02030000 = 8086:7d51, 8086:7d55\n";

/// Les programmes que seules ces images portent.
pub const TRIAL_PROGRAMS: [&str; 2] = ["retourd", "quartz-igdd"];

/// Le client de fichiers de plus de ces images : huit journaux de 128 Kio, le
/// neuvième avant que le plus ancien parte, et son brouillon.
const TRIAL_CLIENT: (&str, &str, &str, &[&str]) = ("retour", "prive", "2M/16", &[]);

/// Ce que ces images portent en plus des programmes : le shell, et aucun
/// micrologiciel.
const TRIAL_ENTRIES: Firmware = Firmware {
    wifi: false,
    iwl_ucode: false,
    iwl_pnvm: false,
    shell: true,
};

/// Le quota du gestionnaire de périphériques dans l'image `lecture` : les deux
/// images de la répétition sont de sa mémoire.
const READING_DEVMGR: &str = "quota = 69M\n";

/// Ce que Quartz marque dans l'image `lecture`, exactement : la répétition à
/// blanc et ce que ses fonctionnalités entraînent.
pub const READING_MARKS: [&str; 5] = [
    "devmgr essai-repetition",
    "devmgr essai-reprise",
    "igd essai-repetition",
    "igd essai-reprise",
    "quartz-igd essai-repetition",
];

/// La ligne de journal de `quartz-devmgr` propre au chemin qui écrit dans la
/// carte, que la répétition ne compile pas : elle est dans le binaire construit
/// avec `essai-reprise` seule, et pas avec `essai-repetition`.
const WRITING_PATH: &[u8] = b"OPENED FOR WRITING";

/// Le manifeste d'une image d'essai de la carte Intel, tiré de celui de
/// l'image livrée `text` : l'image `a`, ou `lecture` avec `card`.
pub fn trial_manifest(text: &str, card: bool) -> String {
    let once = |text: &str, from: &str, to: &str| {
        assert_eq!(text.matches(from).count(), 1, "{from}");
        text.replacen(from, to, 1)
    };
    let mut text = once(text, "reserve = 627M\n", "reserve = 632M\n");
    text.push_str(TRIAL_RETURN);
    if card {
        text = once(&text, "reserve = 632M\n", "reserve = 740M\n");
        // Dans la section du gestionnaire seulement : elle finit à la ligne vide.
        let (before, rest) = text.split_once("\n[devmgr]\n").expect("[devmgr]");
        let (section, after) = rest.split_once("\n\n").expect("fin de [devmgr]");
        let section = once(section, "quota = 1M\n", READING_DEVMGR);
        text = format!("{before}\n[devmgr]\n{section}\n\n{after}");
        text.push_str(TRIAL_CARD);
    }
    text
}

/// Les marques d'essai de Quartz que porte `image`, sans doublon, triées.
pub fn quartz_marks(image: &[u8]) -> Vec<String> {
    const MARK: &[u8] = b"QUARTZ-TEST-BUILD: ";
    let mut marks: Vec<String> = image
        .windows(MARK.len())
        .enumerate()
        .filter(|(_, window)| *window == MARK)
        .map(|(at, _)| {
            let name = &image[at + MARK.len()..];
            let end = name.iter().position(|b| *b == b'\n').unwrap_or(name.len());
            String::from_utf8_lossy(&name[..end.min(64)]).into_owned()
        })
        .collect();
    marks.sort_unstable();
    marks.dedup();
    marks
}

/// Le droit de puce des cartes d'affichage Intel, tel que la table l'écrit.
const TRIAL_RIGHT: &[u8] = b"0x02030000";

/// Refuse une image qui porte quelque chose de l'essai de la carte Intel : un
/// de ses programmes, ou le droit qui ouvre la carte. Jugée ainsi : chaque
/// image livrée ou d'un autre essai à sa construction, et la clé.
pub fn trial_traces(image: &[u8]) -> Result<(), String> {
    let parsed = basalte_bootimg::Image::parse(image)
        .map_err(|e| format!("image de démarrage illisible : {e:?}"))?;
    if let Some(name) = TRIAL_PROGRAMS.iter().find(|n| parsed.find(n).is_some()) {
        return Err(format!("l'image de démarrage porte {name}"));
    }
    let opens = parsed
        .find(crate::build::CHIP_RIGHTS_ENTRY)
        .is_some_and(|e| {
            parsed
                .bytes(&e)
                .windows(TRIAL_RIGHT.len())
                .any(|w| w == TRIAL_RIGHT)
        });
    if opens {
        return Err("l'image de démarrage ouvre la carte d'affichage Intel".to_string());
    }
    Ok(())
}

/// Les images `a` et `lecture` ne diffèrent que par la répétition :
/// `quartz-igdd`, la construction de `quartz-devmgr`, et au manifeste embarqué
/// `[igd]`, le quota de `[devmgr]` et la réserve, tels que
/// [`trial_manifest`] les écrit. `a` ne porte aucune marque d'essai de Quartz,
/// `lecture` porte [`READING_MARKS`] et aucune autre. Sinon, ce qui est en cause.
pub fn differ_by_the_rehearsal_alone(a: &[u8], b: &[u8]) -> Result<(), String> {
    let (of_a, of_b) = (quartz_marks(a), quartz_marks(b));
    if !of_a.is_empty() || of_b != READING_MARKS {
        return Err(format!(
            "marques d'essai de Quartz : [{}] dans a, [{}] dans lecture",
            of_a.join(", "),
            of_b.join(", ")
        ));
    }
    if b.windows(WRITING_PATH.len()).any(|w| w == WRITING_PATH) {
        return Err("lecture porte le code qui peut écrire dans la carte".to_string());
    }
    let read = |image| {
        basalte_bootimg::Image::parse(image)
            .map_err(|e| format!("image de démarrage illisible : {e:?}"))
    };
    let (a, b) = (read(a)?, read(b)?);
    if a.find("quartz-igdd").is_some() || b.find("quartz-igdd").is_none() {
        return Err("quartz-igdd doit être dans l'image lecture seulement".to_string());
    }
    let own = [
        "quartz-igdd",
        "quartz-devmgr",
        basalte_image::MANIFEST_ENTRY,
    ];
    let others = |image: &basalte_bootimg::Image<'_>| {
        (0..image.len())
            .filter_map(|i| image.entry(i))
            .filter(|e| !own.contains(&e.name))
            .map(|e| (e.name.to_string(), image.bytes(&e).to_vec()))
            .collect::<Vec<_>>()
    };
    let embedded = |image: &basalte_bootimg::Image<'_>| {
        let entry = image
            .find(basalte_image::MANIFEST_ENTRY)
            .ok_or("image sans manifeste")?;
        basalte_manifest::Manifest::read(image.bytes(&entry))
            .map_err(|e| format!("manifeste illisible : {e:?}"))
    };
    let (of_a, of_b) = (embedded(&a)?, embedded(&b)?);
    let wanted = |card| {
        let text = trial_manifest(&manifest(false, TRIAL_ENTRIES), card);
        let parsed = basalte_manifest::text::parse(&text);
        parsed.map_err(|e| format!("manifeste d'essai illisible : {e:?}"))
    };
    let (want_a, want_b) = (wanted(false)?, wanted(true)?);
    let same = |x: &basalte_manifest::Manifest, y: &basalte_manifest::Manifest| {
        x.reserve == y.reserve && x.services() == y.services()
    };
    if !same(&of_a, &want_a) || !same(&of_b, &want_b) {
        return Err("les manifestes ne sont pas ceux des deux images d'essai".to_string());
    }
    let (a, b) = (others(&a), others(&b));
    if a.len() != b.len() {
        return Err("les images a et lecture n'ont pas les mêmes entrées".to_string());
    }
    match a.iter().zip(&b).find(|(a, b)| a != b) {
        Some((a, _)) => Err(format!("les images a et lecture diffèrent par {}", a.0)),
        None => Ok(()),
    }
}

/// Les clients des services de fichiers d'Ardoise (0.17.0), par leur nom
/// au manifeste : espace (`partage` : `home`, et un dossier privé par
/// poignée ; `prive` : son dossier `prive/<nom>` seulement), quota (Ardoise
/// 0.18.0 : octets et nombre de fichiers et dossiers) et fichiers que le
/// service reprend de `home` dans ce dossier au premier démarrage d'un
/// volume d'avant. Un service qui appelle `fs` ou `memoire` sans être ici
/// est refusé par Ardoise ; les essais du manifeste l'exigent.
///
/// Le bureau est le seul client des clés (`+cles`, Ardoise 0.19.0) : lui
/// seul lit l'état du chiffrement, active, déverrouille.
///
/// Le dossier privé d'un client `prive` est un compte à lui dont Ardoise
/// garde libre deux fois le quota d'octets : 256 Kio chacun, 1 Mio gardé
/// en tout, que le bureau, qui remplit le reste, ne prend jamais. Un
/// remplacement tient deux fois la place du fichier : `.reseau` et
/// `.reglages`, quelques Kio, en sont loin.
pub const FILES_CLIENTS: [(&str, &str, &str, &[&str]); 4] = [
    ("bureau", "partage+cles", "2G/200000", &[]),
    ("reseau", "prive", "256K/32", &[".reseau"]),
    ("reglages", "prive", "256K/32", &[".reglages"]),
    ("terminal", "partage", "256M/20000", &[]),
];

/// La table des clients d'`ardoised` (`ARDOISE_CLIENTS`) : pour chaque
/// client de [`FILES_CLIENTS`], `rang:nom:espace:quota[:fichier,…]`, entrées
/// séparées par `;`. Le rang est la place du service dans le manifeste
/// compris (ordre de lancement, tri de `after`) : l'étiquette qu'`init`
/// pose sur sa poignée `endpoint:fs`, que le client ne peut ni changer ni
/// forger. Jamais écrite à la main : elle suit le manifeste.
pub fn ardoise_clients(text: &str) -> Result<String, String> {
    let manifest = basalte_manifest::text::parse(text).map_err(|e| format!("manifeste : {e:?}"))?;
    let services = manifest.services();
    let mut entries = Vec::new();
    let trial = services.iter().any(|s| s.name() == TRIAL_CLIENT.0);
    for (name, space, quota, files) in FILES_CLIENTS
        .into_iter()
        .chain(trial.then_some(TRIAL_CLIENT))
    {
        let rank = services
            .iter()
            .position(|s| s.name() == name)
            .ok_or_else(|| format!("table des clients : service {name} absent du manifeste"))?;
        let mut entry = format!("{rank}:{name}:{space}:{quota}");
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
/// de la carte Wi-Fi, le réseau enregistré. Un service les lit par la
/// capacité `boot-entry:` de son entrée ; aucune ne peut être une `source`.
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
    use std::fs;
    use std::path::Path;

    use basalte_manifest::{Band, Cap, Quota, Service, entry_tag, text};
    use quartz_wire::registry::{CLAIMS_MAX, CLAIMS_NS};

    use super::*;
    use crate::build::{
        CHIP_RIGHTS_ENTRY, ENGINE_ENTRY, FIRMWARE_ENTRY, IWL_PNVM_ENTRY, IWL_UCODE_ENTRY,
        SHELL_ENTRY,
    };

    /// Les classes PCI exactes de `registry:` (Quartz 0.33.0) : classe de
    /// base, sous-classe, interface ; `LIST` est le droit de lister.
    const XHCI: u32 = 0x0c_0330;
    const NVME: u32 = 0x01_0802;
    const GPU: u32 = 0x03_8000;
    const ETHERNET: u32 = 0x02_0000;
    /// Le droit par puce n° 1 de la classe réseau « autre » (Quartz
    /// 0.35.0 : `n << 24 | classe`), que la table `chip_rights` ouvre à la
    /// seule puce Wi-Fi RTL8851B (`10ec:b851`).
    const WIFI: u32 = 0x0102_8000;
    /// Le droit par puce n° 3 de la même classe (Quartz 0.37.0), que la
    /// table ouvre à la seule carte Intel AX211 CNVi (`8086:7e40`).
    const IWL: u32 = 0x0302_8000;
    const LIST: u32 = 0x100_0000;

    /// Les services du manifeste, cherchés par leur nom ; leur indice est
    /// celui que donnent `endpoint:` et `registry:`.
    fn by_name(services: &[Service]) -> impl Fn(&str) -> u8 + '_ {
        |name| {
            let at = services.iter().position(|s| s.name() == name);
            u8::try_from(at.unwrap_or_else(|| panic!("service {name} absent"))).unwrap()
        }
    }

    /// Les pilotes de `text` (qui tiennent `registry:`), et ceux que `init`
    /// pourrait démarrer plus de [`CLAIMS_MAX`] fois dans une fenêtre de
    /// [`CLAIMS_NS`] : le premier démarrage, puis `count` relances au plus par
    /// fenêtre de relance entamée.
    fn drivers_and_hasty(text: &str) -> (Vec<String>, Vec<String>) {
        use basalte_manifest::Restart;
        let holds = |s: &&Service| s.caps().iter().any(|c| matches!(c, Cap::Registry(..)));
        let hasty = |s: &&Service| match s.restart {
            Restart::Never => false,
            Restart::Window { count, window_ns } => {
                let starts = 1 + u64::from(count) * CLAIMS_NS.div_ceil(window_ns);
                starts > u64::from(CLAIMS_MAX)
            }
        };
        let manifest = text::parse(text).unwrap();
        let drivers = || manifest.services().iter().filter(holds);
        let name = |s: &Service| s.name().to_string();
        (
            drivers().map(name).collect(),
            drivers().filter(hasty).map(name).collect(),
        )
    }

    /// Le gestionnaire ne laisse réclamer une fonction PCI que [`CLAIMS_MAX`]
    /// fois par droit, dans une fenêtre de [`CLAIMS_NS`] ouverte à la première
    /// réclamation. Un pilote réclame une même fonction au plus une fois par
    /// démarrage : aucun n'est relancé assez vite pour l'atteindre.
    #[test]
    fn no_driver_restarts_often_enough_to_be_refused_its_card() {
        let trial = trial_manifest(BUREAU_MANIFEST, true);
        for text in [BUREAU_MANIFEST, &trial] {
            let (drivers, hasty) = drivers_and_hasty(text);
            assert!(drivers.iter().any(|d| d == "xhci"), "{drivers:?}");
            assert_eq!(hasty, [""; 0]);
        }
        // Le même contrôle, sur le manifeste livré dont un seul service change.
        let with = |service: &str, restart: &str| {
            let at = BUREAU_MANIFEST.find(&format!("\n[{service}]\n")).unwrap();
            let (before, after) = BUREAU_MANIFEST.split_at(at);
            let changed = after.replacen("restart = 5/30s", restart, 1);
            drivers_and_hasty(&format!("{before}{changed}")).1
        };
        assert_eq!(with("xhci", "restart = 16/10s"), ["xhci"]);
        assert_eq!(with("gpu", "restart = 16/10s"), ["gpu"]);
        assert_eq!(with("xhci", "restart = 15/10s"), [""; 0]);
        // `ps2` ne réclame aucune fonction : la borne ne le regarde pas.
        assert_eq!(with("ps2", "restart = 16/10s"), [""; 0]);
    }

    #[test]
    fn the_driver_alone_holds_the_i8042_and_the_desktop_can_only_call_it() {
        let manifest = text::parse(BUREAU_MANIFEST).unwrap();
        let services = manifest.services();
        let index = by_name(services);
        let service = |name: &str| &services[usize::from(index(name))];
        let devmgr_index = index("devmgr");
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
                Cap::Log,
                Cap::BootEntry(entry_tag(CHIP_RIGHTS_ENTRY)),
            ]
        );
        assert_eq!(inventory.source(), "quartz-inventory");
        assert_eq!(
            inventory.caps(),
            [Cap::Receive, Cap::Registry(devmgr_index, LIST), Cap::Log]
        );
        assert_eq!(inventory.after, 1 << devmgr_index);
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
            [Cap::Receive, Cap::Registry(_, XHCI), Cap::Log]
        ));
        assert_eq!(usb.band, Band::Service);
        let bureau = service("bureau");
        assert_eq!(bureau.source(), "bureau");
        // L'écran, son journal, les deux pilotes d'entrées, les deux
        // services de fichiers, le pilote de la carte graphique,
        // l'inventaire, les réglages, le réseau, l'arrêt, `materiel`,
        // `terminal` et le gardien du moteur de rendu : ni port ni
        // interruption, ni périphérique, ni disque, ni l'arrêt lui-même.
        // Les statistiques du système et la relecture du journal du noyau
        // (« Moniteur » et « Terminal »). Seize capacités, lues par leur
        // capacité (`Handles` de `systeme/bureau/src/main.rs`) : l'ordre ne
        // fixe plus rien.
        assert_eq!(
            bureau.caps(),
            [
                Cap::Framebuffer,
                Cap::Log,
                Cap::Endpoint(index("ps2")),
                Cap::Endpoint(index("xhci")),
                Cap::Endpoint(index("fs")),
                Cap::Endpoint(index("memoire")),
                Cap::Endpoint(index("gpu")),
                Cap::Endpoint(index("inventory")),
                Cap::Endpoint(index("reglages")),
                Cap::Endpoint(index("reseau")),
                Cap::Endpoint(index("arret")),
                Cap::Stats,
                Cap::LogRead,
                Cap::Endpoint(index("materiel")),
                Cap::Endpoint(index("terminal")),
                Cap::Endpoint(index("rendu")),
            ]
        );
        assert_eq!(bureau.band, Band::Session);
        // `arret` : son point d'appel, l'arrêt, le pilote Wi-Fi et son
        // journal ; il est seul à tenir l'arrêt, et seul le bureau
        // l'appelle.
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
                s.name() == "bureau",
                "{}",
                s.name()
            );
        }
    }

    /// Le disque : le pilote NVMe reçoit son contrôleur du gestionnaire ;
    /// son point d'appel, qui est le droit d'écrire, ne va qu'aux deux
    /// relais de Quartz — celui de lecture seule, dont le binaire n'envoie
    /// aucune écriture, et celui d'écriture, borné à la partition d'essai.
    /// Le service de fichiers n'appelle que ce dernier ; `ext4d` et
    /// `materiel` que le premier ; le bureau que les services de fichiers. Service par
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
            [Cap::Receive, Cap::Registry(devmgr, NVME), Cap::Log]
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
            // Lire tout le disque : à `ext4d`, et à `materiel`, qui n'en
            // demande que la description (0.48.1).
            assert_eq!(calls(disk), ["ext4", "materiel"].contains(&name), "{name}");
            // Les fichiers en mémoire : au bureau et au shell ; ceux de la
            // partition d'essai : au bureau, au magasin des réglages et au
            // gestionnaire de réseau (les réseaux enregistrés).
            assert_eq!(
                calls(memory),
                ["bureau", "terminal"].contains(&name),
                "{name}"
            );
            assert_eq!(
                calls(files),
                ["bureau", "reglages", "reseau", "terminal"].contains(&name),
                "{name}"
            );
            // Le pilote de stockage du gestionnaire : au pilote NVMe seul.
            let storage = s.caps().iter().any(|c| matches!(c, Cap::Registry(_, NVME)));
            assert_eq!(storage, name == "nvme", "{name}");
            // Ni les racines du matériel, ni la mémoire de transfert hors
            // du gestionnaire (Quartz 0.33.0 : l'inventaire n'en tient
            // plus aucune).
            if name != "devmgr" {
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
    /// gestionnaire (chacun sa classe PCI exacte, Quartz 0.33.0 : Ethernet
    /// 0x020000, réseau « autre » 0x028000) ; leurs points d'appel, qui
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
            [Cap::Receive, Cap::Registry(devmgr, ETHERNET), Cap::Log]
        );
        assert_eq!(service(net).after, 1 << devmgr);
        assert_eq!(service(wifi).source(), "quartz-wifid");
        assert_eq!(
            service(wifi).caps(),
            [
                Cap::Receive,
                Cap::Registry(devmgr, WIFI),
                Cap::Log,
                Cap::BootEntry(entry_tag(FIRMWARE_ENTRY))
            ]
        );
        assert_eq!(service(wifi).after, 1 << devmgr);
        // Le pilote de la carte Intel AX211 (Quartz 0.39.1) : sa puce
        // seule et, au manifeste du dépôt, ses deux entrées de
        // micrologiciel ; après le gestionnaire, jamais relancé, et
        // personne ne l'appelle (il ne sert encore rien).
        let iwl = index("iwl");
        assert_eq!(service(iwl).source(), "quartz-iwld");
        assert_eq!(
            service(iwl).caps(),
            [
                Cap::Receive,
                Cap::Registry(devmgr, IWL),
                Cap::Log,
                Cap::BootEntry(entry_tag(IWL_UCODE_ENTRY)),
                Cap::BootEntry(entry_tag(IWL_PNVM_ENTRY))
            ]
        );
        assert_eq!(service(iwl).after, 1 << devmgr);
        assert!(
            services
                .iter()
                .all(|s| !s.caps().contains(&Cap::Endpoint(iwl)))
        );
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
                Cap::BootEntry(entry_tag(silex_reseau::SAVED_ENTRY)),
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
                .any(|c| matches!(c, Cap::Registry(_, ETHERNET | WIFI)));
            assert_eq!(network, name == "net" || name == "wifi", "{name}");
        }
    }

    /// L'image entière (`boot-image`) : à personne. Le pilote Wi-Fi ne lit
    /// que l'entrée de son micrologiciel (Quartz 0.34.0), `reseau` que celle
    /// du réseau enregistré (Basalte 0.29.0) : ni l'un ni l'autre ne voit la
    /// table de l'image ni les autres entrées ; dans l'image d'essai
    /// seulement, `reseau` lit aussi la racine de l'autorité d'essai de sa
    /// sonde HTTPS. Sans micrologiciel dans l'image, le pilote Wi-Fi ne tient
    /// plus aucune entrée. Joué sur tous les manifestes possibles.
    #[test]
    fn nobody_holds_the_whole_boot_image_and_each_entry_has_one_reader() {
        for (test, firmware) in every_manifest() {
            let text = manifest(test, firmware);
            let parsed = text::parse(&text).unwrap();
            let services = parsed.services();
            let which = format!("essai {test}, micrologiciels {firmware:?}");
            for s in services {
                assert!(
                    !s.caps().contains(&Cap::BootImage),
                    "{} ({which})",
                    s.name()
                );
            }
            let entries_of = |name: &str| -> Vec<Cap> {
                let s = &services[usize::from(by_name(services)(name))];
                s.caps()
                    .iter()
                    .copied()
                    .filter(|c| matches!(c, Cap::BootEntry(_)))
                    .collect()
            };
            let mut wanted = vec![Cap::BootEntry(entry_tag(silex_reseau::SAVED_ENTRY))];
            if test {
                wanted.push(Cap::BootEntry(entry_tag(silex_reseau::TEST_ROOT_ENTRY)));
                wanted.push(Cap::BootEntry(entry_tag(silex_reseau::TEST_CRL_ENTRY)));
            }
            assert_eq!(entries_of("reseau"), wanted, "{which}");
            let firmware_cap = Cap::BootEntry(entry_tag(FIRMWARE_ENTRY));
            assert_eq!(
                entries_of("wifi"),
                if firmware.wifi {
                    vec![firmware_cap]
                } else {
                    vec![]
                },
                "{which}"
            );
            // Le pilote Intel ne lit que les entrées que l'image porte : sans
            // elles, aucun droit (une entrée absente empêche le lancement).
            let mut intel = Vec::new();
            if firmware.iwl_ucode {
                intel.push(Cap::BootEntry(entry_tag(IWL_UCODE_ENTRY)));
            }
            if firmware.iwl_pnvm {
                intel.push(Cap::BootEntry(entry_tag(IWL_PNVM_ENTRY)));
            }
            assert_eq!(entries_of("iwl"), intel, "{which}");
            assert_eq!(
                entries_of("devmgr"),
                [Cap::BootEntry(entry_tag(CHIP_RIGHTS_ENTRY))],
                "{which}"
            );
            for s in services {
                let any = s.caps().iter().any(|c| matches!(c, Cap::BootEntry(_)));
                let reads = ["reseau", "devmgr"].contains(&s.name())
                    || (s.name() == "wifi" && firmware.wifi)
                    || (s.name() == "iwl" && (firmware.iwl_ucode || firmware.iwl_pnvm))
                    || s.name() == "rendu"
                    || (s.name() == "terminal" && firmware.shell);
                assert_eq!(any, reads, "{} ({which})", s.name());
            }
        }
        // Le manifeste du dépôt est celui d'une image qui porte tous les
        // micrologiciels ; la clé publiée n'a jamais ceux d'Intel.
        assert_eq!(manifest(false, Firmware::ALL), BUREAU_MANIFEST);
    }

    /// Les manifestes possibles : essai ou non, chaque micrologiciel
    /// présent ou absent (le PNVM n'entre qu'avec son micrologiciel).
    fn every_manifest() -> Vec<(bool, Firmware)> {
        let mut all = Vec::new();
        for test in [false, true] {
            for wifi in [false, true] {
                for (iwl_ucode, iwl_pnvm) in [(false, false), (true, false), (true, true)] {
                    for shell in [false, true] {
                        all.push((
                            test,
                            Firmware {
                                wifi,
                                iwl_ucode,
                                iwl_pnvm,
                                shell,
                            },
                        ));
                    }
                }
            }
        }
        all
    }

    /// Le manifeste de la clé publiée : le pilote Intel n'y tient que sa
    /// puce et son journal, comme avant la 0.48.0.
    #[test]
    fn without_intel_files_the_intel_driver_holds_its_chip_and_log_only() {
        let firmware = Firmware {
            wifi: true,
            iwl_ucode: false,
            iwl_pnvm: false,
            shell: true,
        };
        let text = manifest(false, firmware);
        assert!(text.contains("caps = [receive, registry:0x03028000, log]\n"));
        assert!(!text.contains("boot-entry:iwl_ucode"));
        assert!(!text.contains("boot-entry:iwl_pnvm"));
        assert!(BUREAU_MANIFEST.contains(
            "caps = [receive, registry:0x03028000, log, boot-entry:iwl_ucode, boot-entry:iwl_pnvm]\n"
        ));
    }

    /// Les deux lectures du noyau qui révèlent toute la machine — les
    /// statistiques du système (`stats` : noms et activité de chaque
    /// processus) et la relecture du journal (`log-read` : tout ce
    /// qu'écrivent le noyau et les services) — ne sont qu'au bureau, qui
    /// les montre (« Moniteur », « Terminal »), sur tous les manifestes.
    #[test]
    fn statistics_and_the_journal_are_read_by_the_desktop_alone() {
        for (test, firmware) in every_manifest() {
            let text = manifest(test, firmware);
            let parsed = text::parse(&text).unwrap();
            for s in parsed.services() {
                for cap in [Cap::Stats, Cap::LogRead] {
                    assert_eq!(
                        s.caps().contains(&cap),
                        s.name() == "bureau",
                        "{} : {cap:?} (essai {test}, micrologiciels {firmware:?})",
                        s.name()
                    );
                }
            }
        }
    }

    /// Le shell : `terminal` seul tient son entrée (jamais l'image entière),
    /// ne redonne que les fichiers, et n'est appelé que par le bureau ; sans
    /// `nacre` dans l'image, il perd cette entrée et rien d'autre.
    #[test]
    fn the_terminal_service_alone_holds_the_shell_and_gives_files_only() {
        for (test, firmware) in every_manifest() {
            let text = manifest(test, firmware);
            let parsed = text::parse(&text).unwrap();
            let services = parsed.services();
            let index = by_name(services);
            let [terminal, fs, memory] = ["terminal", "fs", "memoire"].map(&index);
            let shell = Cap::BootEntry(entry_tag(SHELL_ENTRY));
            for s in services {
                let name = s.name();
                let own = name == "terminal";
                assert_eq!(s.caps().contains(&shell), own && firmware.shell, "{name}");
                assert_eq!(
                    s.caps().contains(&Cap::Endpoint(terminal)),
                    name == "bureau",
                    "{name}"
                );
                assert!(!s.caps().contains(&Cap::BootImage), "{name}");
                assert!(s.tags() || !own, "{name}");
                for cap in s.caps() {
                    // Seul autre don : celui de `rendu` au moteur
                    // (`only_the_named_keeper_reaches_the_accelerated_card`).
                    let to_engine =
                        name == "rendu" && [Cap::Endpoint(index("gpu")), Cap::Log].contains(cap);
                    assert_eq!(
                        s.gives(*cap),
                        to_engine
                            || own && [Cap::Endpoint(fs), Cap::Endpoint(memory)].contains(cap),
                        "{name}"
                    );
                }
            }
            let service = &services[usize::from(terminal)];
            assert_eq!(service.after, 1 << fs);
            // Deux shells de 56 Mio, et de quoi vivre à côté.
            assert!(matches!(service.quota, basalte_manifest::Quota::Pages(p) if p >= 113 << 8));
        }
    }

    /// Aucune classe n'est tenue deux fois : chaque pilote est le seul
    /// demandeur de la sienne (Quartz 0.33.0 : deux services à la même
    /// valeur seraient le même demandeur) ; le droit de lister, lui, n'est
    /// que l'inventaire.
    #[test]
    fn each_pci_class_has_one_driver_and_listing_is_the_inventory() {
        let manifest = text::parse(BUREAU_MANIFEST).unwrap();
        let mut seen: Vec<(u32, &str)> = Vec::new();
        for s in manifest.services() {
            for c in s.caps() {
                if let Cap::Registry(_, class) = c {
                    assert!(
                        seen.iter().all(|(v, _)| v != class),
                        "{} : {class:#x}",
                        s.name()
                    );
                    seen.push((*class, s.name()));
                }
            }
        }
        seen.sort_unstable();
        let mut wanted = [
            (NVME, "nvme"),
            (ETHERNET, "net"),
            (WIFI, "wifi"),
            (IWL, "iwl"),
            (GPU, "gpu"),
            (XHCI, "xhci"),
            (LIST, "inventory"),
        ];
        wanted.sort_unstable();
        assert_eq!(seen, wanted);
    }

    /// Les réglages : `reglagesd` n'a que son point de réception, le
    /// service de fichiers de la partition d'essai et son journal. Le
    /// bureau tient lui-même les points d'appel de l'inventaire, de
    /// `reglagesd`, de `reseau` et d'`arret`, et lui seul : aucun processus
    /// entre lui et ces services.
    #[test]
    fn settings_hold_the_least_and_only_the_desktop_calls_its_services() {
        let manifest = text::parse(BUREAU_MANIFEST).unwrap();
        let services = manifest.services();
        let index = by_name(services);
        let [files, inventory, reglages, reseau, arret, materiel] =
            ["fs", "inventory", "reglages", "reseau", "arret", "materiel"].map(&index);
        let service = |i: u8| &services[usize::from(i)];
        assert_eq!(service(reglages).source(), "reglagesd");
        assert_eq!(
            service(reglages).caps(),
            [Cap::Receive, Cap::Endpoint(files), Cap::Log]
        );
        assert_eq!(service(reglages).after, 1 << files);
        assert_eq!(service(reglages).band, Band::Service);
        // `materiel` décrit disques et micrologiciel : le relais de lecture
        // seule, les tables SMBIOS, et rien d'autre.
        assert_eq!(
            service(materiel).caps(),
            [
                Cap::Receive,
                Cap::Endpoint(index("disk")),
                Cap::Smbios,
                Cap::Log
            ]
        );
        assert_eq!(service(materiel).band, Band::Service);
        assert!(services.iter().all(|s| s.name() != "aiguillage"));
        for s in services {
            let calls = |target: u8| s.caps().contains(&Cap::Endpoint(target));
            let name = s.name();
            for target in [inventory, reglages, reseau, arret, materiel] {
                assert_eq!(calls(target), name == "bureau", "{name}");
            }
        }
    }

    /// Les processus de Silex lisent leurs poignées par leur capacité :
    /// l'indice qu'ils calculent pour chaque service, à la compilation
    /// (`silex_pilotes::manifeste`), est celui que Basalte lui donne.
    #[test]
    fn processes_find_each_service_where_basalte_puts_it() {
        use silex_pilotes::manifeste::{MANIFEST, index_in};
        assert_eq!(MANIFEST, BUREAU_MANIFEST);
        let manifest = text::parse(BUREAU_MANIFEST).unwrap();
        for (at, s) in manifest.services().iter().enumerate() {
            assert_eq!(
                index_in(MANIFEST, s.name()),
                Some(u8::try_from(at).unwrap()),
                "{}",
                s.name()
            );
        }
        assert_eq!(index_in(MANIFEST, "system"), None);
        assert_eq!(index_in(MANIFEST, "aiguillage"), None);
    }

    /// Les capacités qu'un processus de Silex lit dans son bloc de départ,
    /// relevées dans ses sources (commentaires exclus) : `Cap::<genre>`,
    /// `service("<nom>")` pour un point d'appel, et `block.entry(<NOM>)`
    /// ou `boot_entry(bloc, <NOM>, …)` pour une entrée de l'image
    /// (`boot-entry:`), `<NOM>` étant une constante `&str` de ses sources.
    fn caps_read_by(dir: &str, services: &[Service]) -> Vec<Cap> {
        let index = by_name(services);
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join(dir)
            .join("src");
        let mut code = String::new();
        let mut pending = vec![root];
        while let Some(path) = pending.pop() {
            if path.is_dir() {
                pending.extend(fs::read_dir(&path).unwrap().map(|e| e.unwrap().path()));
            } else if path.extension().is_some_and(|e| e == "rs") {
                for line in fs::read_to_string(&path).unwrap().lines() {
                    code.push_str(line.split("//").next().unwrap_or(""));
                    code.push('\n');
                }
            }
        }
        let word = |rest: &str| -> String {
            rest.chars()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                .collect()
        };
        let mut read = Vec::new();
        for (at, _) in code.match_indices("Cap::") {
            let cap = match word(&code[at + 5..]).as_str() {
                // Le point d'appel : relevé par le nom du service.
                "Endpoint" => continue,
                "Receive" => Cap::Receive,
                "Log" => Cap::Log,
                "Framebuffer" => Cap::Framebuffer,
                "Power" => Cap::Power,
                "BootImage" => Cap::BootImage,
                "Stats" => Cap::Stats,
                "LogRead" => Cap::LogRead,
                "Smbios" => Cap::Smbios,
                other => panic!("{dir} : capacité {other} à relever"),
            };
            read.push(cap);
        }
        for (at, _) in code.match_indices("service(\"") {
            let before = code[..at].chars().next_back();
            if before.is_some_and(|c| c.is_ascii_alphanumeric() || c == '_') {
                continue;
            }
            let rest = &code[at + 9..];
            let name = &rest[..rest.find('"').unwrap()];
            read.push(Cap::Endpoint(index(name)));
        }
        // L'entrée nommée : argument de `block.entry(…)`, ou second
        // argument d'un appel `boot_entry(bloc, …)` ; un paramètre (en
        // minuscules) est celui d'une fonction qui transmet, relevée à ses
        // appels.
        let mut entries: Vec<String> = Vec::new();
        for (at, _) in code.match_indices("block.entry(") {
            entries.push(word(&code[at + 12..]));
        }
        for (at, _) in code.match_indices("boot_entry(") {
            if code[..at].ends_with("fn ") {
                continue;
            }
            let rest = &code[at + 11..];
            let after = rest[rest.find(',').unwrap() + 1..].trim_start();
            entries.push(word(after));
        }
        for constant in entries {
            if constant.chars().any(|c| c.is_ascii_lowercase()) {
                continue;
            }
            let declared = format!("const {constant}: &str = \"");
            let start = code.find(&declared).map(|d| d + declared.len());
            let start = start.unwrap_or_else(|| panic!("{dir} : constante {constant} introuvable"));
            let name = &code[start..start + code[start..].find('"').unwrap()];
            read.push(Cap::BootEntry(entry_tag(name)));
        }
        read.sort_by_key(|c| format!("{c:?}"));
        read.dedup();
        read
    }

    /// Les détenteurs de chaque droit sur le matériel ou le noyau, par
    /// droit : (droit, services qui le tiennent, dans l'ordre du manifeste).
    fn holders(services: &[Service]) -> Vec<(String, Vec<String>)> {
        let mut table: Vec<(String, Vec<String>)> = Vec::new();
        for service in services {
            for cap in service.caps() {
                let right = match cap {
                    Cap::Receive | Cap::Endpoint(_) | Cap::Log | Cap::Clock | Cap::BootEntry(_) => {
                        continue;
                    }
                    Cap::Registry(_, class) => format!("registry:{class:#x}"),
                    Cap::Ports(base, count) => format!("ports:{base:#x}+{count}"),
                    Cap::Irq(line) => format!("irq:{line}"),
                    other => format!("{other:?}"),
                };
                match table.iter_mut().find(|(r, _)| *r == right) {
                    Some((_, names)) => names.push(service.name().to_string()),
                    None => table.push((right, vec![service.name().to_string()])),
                }
            }
        }
        table.sort();
        table
    }

    /// Qui tient chaque droit sur le matériel (racines des périphériques,
    /// DMA, interruptions, ports, ACPI, SMBIOS, écran, alimentation, image
    /// de démarrage, classes PCI) ou sur le noyau (journal, statistiques) :
    /// la liste exacte, pour la clé comme pour l'image d'essai et l'image
    /// sans micrologiciel. Un détenteur de plus fait échouer l'essai.
    #[test]
    fn each_hardware_right_has_exactly_its_listed_holders() {
        let one = |right: &str, names: &[&str]| {
            (
                right.to_string(),
                names.iter().map(|n| n.to_string()).collect::<Vec<_>>(),
            )
        };
        let expected = vec![
            one("Acpi", &["devmgr"]),
            one("DeviceRoot", &["devmgr"]),
            one("Dma", &["devmgr"]),
            one("Framebuffer", &["bureau"]),
            one("IrqRoot", &["devmgr"]),
            one("LogRead", &["bureau"]),
            one("Power", &["arret"]),
            one("Smbios", &["materiel"]),
            one("Stats", &["bureau"]),
            one("irq:1", &["ps2"]),
            one("irq:12", &["ps2"]),
            one("ports:0x60+1", &["ps2"]),
            one("ports:0x64+1", &["ps2"]),
            one("registry:0x1000000", &["inventory"]),
            one("registry:0x1028000", &["wifi"]),
            one("registry:0x10802", &["nvme"]),
            one("registry:0x20000", &["net"]),
            one("registry:0x3028000", &["iwl"]),
            one("registry:0x38000", &["gpu"]),
            one("registry:0xc0330", &["xhci"]),
        ];
        for (what, text) in [
            ("clé", BUREAU_MANIFEST.to_string()),
            ("essai", manifest(true, Firmware::ALL)),
            ("sans micrologiciel", manifest(false, Firmware::NONE)),
        ] {
            let parsed = text::parse(&text).unwrap();
            assert_eq!(holders(parsed.services()), expected, "{what}");
        }
    }

    /// Les images d'essai de la carte Intel ajoutent leurs sections et rien
    /// d'autre : chaque service livré garde son rang et ses droits, le pilote
    /// a exactement les siens, et le manifeste de `lecture` ne diffère de celui d'`a`
    /// que par lui et la mémoire de la répétition. Dans l'image, le gestionnaire de
    /// périphériques change aussi de construction : sa variante de répétition.
    #[test]
    fn the_intel_trial_images_only_add_their_sections() {
        let shipped = text::parse(BUREAU_MANIFEST).unwrap();
        let [a, b] = [false, true].map(|card| trial_manifest(BUREAU_MANIFEST, card));
        let parsed_a = text::parse(&a).unwrap();
        let parsed_b = text::parse(&b).unwrap();
        let (a_services, b_services) = (parsed_a.services(), parsed_b.services());
        let count = shipped.services().len();
        assert_eq!(a_services.len(), count + 1);
        assert_eq!(b_services.len(), count + 2);
        assert_eq!(&a_services[..count], shipped.services());
        // En pages.
        const MIB: u64 = 256;
        for (a, b) in a_services.iter().zip(b_services) {
            let mut a = *a;
            if a.name() == "devmgr" {
                assert_eq!(a.quota, Quota::Pages(MIB));
                a.quota = Quota::Pages(69 * MIB);
            }
            assert_eq!(&a, b);
        }
        assert_eq!(parsed_b.reserve, parsed_a.reserve + 108 * MIB);
        let index = by_name(b_services);
        let back = &b_services[count];
        assert_eq!((back.name(), back.source()), ("retour", "retourd"));
        let mut held = back.caps().to_vec();
        held.sort_by_key(|c| format!("{c:?}"));
        assert_eq!(held, caps_read_by("retour", b_services));
        let card = &b_services[count + 1];
        assert_eq!((card.name(), card.source()), ("igd", "quartz-igdd"));
        assert_eq!(
            card.caps(),
            [Cap::Registry(index("devmgr"), 0x0203_0000), Cap::Log]
        );
        assert_eq!(card.after, 1 << index("devmgr") | 1 << index("bureau"));
        assert_eq!(card.restart, basalte_manifest::Restart::Never);
        assert_eq!(card.band, Band::Service);
        assert_eq!(card.quota, Quota::Pages(40 * MIB));
        // Personne ne l'appelle : le bureau ne le connaît pas.
        for s in b_services {
            assert!(!s.caps().contains(&Cap::Endpoint(index("igd"))));
        }
    }

    /// Ardoise ne connaît `retour` que dans ces images, dans son dossier
    /// privé ; les autres clients y sont inchangés.
    #[test]
    fn the_trial_journal_has_its_own_private_folder() {
        let shipped = ardoise_clients(BUREAU_MANIFEST).unwrap();
        assert!(!shipped.contains("retour"));
        let trial = trial_manifest(BUREAU_MANIFEST, false);
        let table = ardoise_clients(&trial).unwrap();
        assert_eq!(table, format!("{shipped};22:retour:prive:2M/16"));
        assert_eq!(
            table,
            ardoise_clients(&trial_manifest(BUREAU_MANIFEST, true)).unwrap()
        );
        ardoise_serve::parse_table(table.as_bytes()).unwrap();
        assert_eq!(silex_pilotes::retour::FOLDER, "prive/retour");
    }

    /// L'image livrée n'a ni section, ni programme, ni droit de puce des
    /// images d'essai ; une image qui en porte un seul est reconnue.
    #[test]
    fn the_shipped_image_carries_nothing_of_the_intel_trial() {
        for (test, firmware) in every_manifest() {
            let text = manifest(test, firmware);
            for word in ["igd", "retour]", "0x02030000"] {
                assert!(!text.contains(word), "{word}");
            }
        }
        assert!(!CHIP_RIGHTS.contains("0x02030000"));
        assert!(!CHIP_RIGHTS.contains("7d55"));
        let image = |entries: &[(&str, &[u8])]| basalte_image::pack(entries).unwrap();
        let rights = (CHIP_RIGHTS_ENTRY, CHIP_RIGHTS.as_bytes());
        assert!(trial_traces(&image(&[("init", b"i"), rights])).is_ok());
        for name in TRIAL_PROGRAMS {
            let error = trial_traces(&image(&[("init", b"i"), rights, (name, b"x")])).unwrap_err();
            assert!(error.ends_with(name), "{error}");
        }
        let other = (CHIP_RIGHTS_ENTRY, TRIAL_CHIP_RIGHTS.as_bytes());
        assert!(trial_traces(&image(&[("init", b"i"), other])).is_err());
    }

    /// `lecture` diffère d'`a` par le gestionnaire de périphériques, le pilote et
    /// le manifeste que la répétition demande ; chacune ne porte de Quartz que
    /// les marques prévues.
    #[test]
    fn the_two_trial_images_are_compared_entry_by_entry() {
        let table = |text: &str| basalte_image::compile_manifest(text, &|_| Some(1)).unwrap();
        let base = manifest(false, TRIAL_ENTRIES);
        let [ta, tb] = [false, true].map(|card| table(&trial_manifest(&base, card)));
        let marked = |marks: &[&str]| {
            let lines = marks.iter().map(|m| format!("..QUARTZ-TEST-BUILD: {m}\n"));
            lines.collect::<String>().into_bytes()
        };
        let image = |bureau: &[u8], devmgr: &[u8], card: Option<&[u8]>, table: &[u8]| {
            let mut all = vec![
                ("init", &b"i"[..]),
                ("bureau", bureau),
                ("quartz-devmgr", devmgr),
            ];
            all.extend(card.map(|bytes| ("quartz-igdd", bytes)));
            all.push((basalte_image::MANIFEST_ENTRY, table));
            basalte_image::pack(&all).unwrap()
        };
        let devmgr = marked(&READING_MARKS[..2]);
        let card = marked(&READING_MARKS[2..]);
        let a = image(b"b", b"d", None, &ta);
        let b = image(b"b", &devmgr, Some(&card), &tb);
        assert_eq!(quartz_marks(&a), [""; 0]);
        assert_eq!(quartz_marks(&b), READING_MARKS);
        assert_eq!(differ_by_the_rehearsal_alone(&a, &b), Ok(()));
        assert!(differ_by_the_rehearsal_alone(&a, &a).is_err());
        assert!(differ_by_the_rehearsal_alone(&b, &b).is_err());
        let refused = |a: &[u8], b: &[u8], why: &str| {
            let error = differ_by_the_rehearsal_alone(a, b).unwrap_err();
            assert!(error.contains(why), "{why} : {error}");
        };
        refused(&a, &image(b"autre", &devmgr, Some(&card), &tb), "bureau");
        // Une marque de plus, une de moins, ou une dans `a`.
        let feigned = marked(&[
            "devmgr essai-repetition",
            "devmgr essai-reprise",
            "devmgr essai-carte-feinte",
        ]);
        refused(
            &a,
            &image(b"b", &feigned, Some(&card), &tb),
            "devmgr essai-carte-feinte",
        );
        refused(&a, &image(b"b", b"d", Some(&card), &tb), "marques");
        refused(&image(b"b", &devmgr, None, &ta), &b, "marques");
        // Le chemin qui écrit dans la carte, même sous les marques prévues.
        let writes = [&devmgr[..], WRITING_PATH].concat();
        refused(
            &a,
            &image(b"b", &writes, Some(&card), &tb),
            "écrire dans la carte",
        );
        // Les manifestes embarqués : sans `[igd]`, ou un autre droit changé.
        let text = trial_manifest(&base, true);
        let changed = [
            text.replacen("quota = 4M", "quota = 5M", 1),
            text.replacen("quota = 40M", "quota = 41M", 1),
            text.replacen("quota = 69M", "quota = 70M", 1),
            text.replacen("reserve = 740M", "reserve = 741M", 1),
            text.replacen("registry:0x02030000, log", "registry:0x02030000", 1),
        ];
        for wrong in changed.iter().map(|text| table(text)).chain([ta.clone()]) {
            refused(&a, &image(b"b", &devmgr, Some(&card), &wrong), "manifestes");
        }
    }

    /// La table des droits de ces images se lit comme Quartz la lit : un
    /// droit, les deux puces, aucune carte Wi-Fi.
    #[test]
    fn the_trial_chip_rights_open_the_two_intel_cards_only() {
        assert_eq!(
            TRIAL_CHIP_RIGHTS.trim(),
            "0x02030000 = 8086:7d51, 8086:7d55"
        );
        assert!(TRIAL_CHIP_RIGHTS.is_ascii());
    }

    /// Chaque service n'a que ce qu'il utilise. Un processus de Silex :
    /// exactement les capacités que son code lit ([`caps_read_by`]). Un
    /// service de Quartz ou d'Ardoise, qui prend ses poignées par leur
    /// rang : celles que son code prend, dites ici une fois. Un service
    /// qui n'est ni l'un ni l'autre, ou une capacité de plus, fait échouer
    /// l'essai ; l'autorité totale est comptée (75 capacités en 19
    /// processus avec l'aiguillage, en 0.38.0 ; 79 en 19 en 0.46.0, avec
    /// le pilote de la carte Intel ; 81 en 0.48.0, avec ses deux entrées de
    /// micrologiciel ; 86 en 20 en 0.48.1, avec `materiel` ; 98 en 22 en 0.51.0, avec le
    /// gardien du moteur de rendu). Relevé sur le manifeste de
    /// l'image d'essai, dont `reseau` lit aussi la racine d'essai de sa
    /// sonde ; celui de la clé n'en diffère que par elle.
    #[test]
    fn each_service_holds_only_what_it_uses() {
        let shipped = text::parse(BUREAU_MANIFEST).unwrap();
        let shipped: usize = shipped.services().iter().map(|s| s.caps().len()).sum();
        assert_eq!(shipped, 96);
        let text = manifest(true, Firmware::ALL);
        let manifest = text::parse(&text).unwrap();
        let services = manifest.services();
        let index = by_name(services);
        let devmgr = index("devmgr");
        let to = |name: &str| Cap::Endpoint(index(name));
        let registry = |mask| Cap::Registry(devmgr, mask);
        let foreign: Vec<(&str, Vec<Cap>)> = vec![
            (
                "ps2",
                vec![
                    Cap::Receive,
                    Cap::Ports(0x60, 1),
                    Cap::Ports(0x64, 1),
                    Cap::Irq(1),
                    Cap::Irq(12),
                    Cap::Log,
                ],
            ),
            (
                "devmgr",
                vec![
                    Cap::Receive,
                    Cap::Acpi,
                    Cap::DeviceRoot,
                    Cap::Dma,
                    Cap::IrqRoot,
                    Cap::Log,
                    Cap::BootEntry(entry_tag(CHIP_RIGHTS_ENTRY)),
                ],
            ),
            ("xhci", vec![Cap::Receive, registry(XHCI), Cap::Log]),
            ("inventory", vec![Cap::Receive, registry(LIST), Cap::Log]),
            ("nvme", vec![Cap::Receive, registry(NVME), Cap::Log]),
            ("disk", vec![Cap::Receive, to("nvme"), Cap::Log]),
            ("partition", vec![Cap::Receive, to("nvme"), Cap::Log]),
            ("fs", vec![Cap::Receive, to("partition"), Cap::Log]),
            ("memoire", vec![Cap::Receive, Cap::Log]),
            ("ext4", vec![Cap::Receive, to("disk"), Cap::Log]),
            // Le dernier ne sert qu'à nommer le client de l'accélération.
            (
                "gpu",
                vec![Cap::Receive, registry(GPU), Cap::Log, to("rendu")],
            ),
            ("net", vec![Cap::Receive, registry(ETHERNET), Cap::Log]),
            // Avec le micrologiciel Intel et son PNVM (0.48.0, Quartz
            // 0.39.1) : ses deux entrées, et rien d'autre.
            (
                "iwl",
                vec![
                    Cap::Receive,
                    registry(IWL),
                    Cap::Log,
                    Cap::BootEntry(entry_tag(IWL_UCODE_ENTRY)),
                    Cap::BootEntry(entry_tag(IWL_PNVM_ENTRY)),
                ],
            ),
            (
                "wifi",
                vec![
                    Cap::Receive,
                    registry(WIFI),
                    Cap::Log,
                    Cap::BootEntry(entry_tag(FIRMWARE_ENTRY)),
                ],
            ),
        ];
        // Service du manifeste, dossier de ses sources.
        let silex = [
            ("bureau", "bureau"),
            ("reseau", "reseau"),
            ("reglages", "reglages"),
            ("arret", "arret"),
            ("racine", "racine"),
            ("materiel", "materiel"),
            ("terminal", "terminal"),
            ("rendu", "rendu"),
        ];
        for s in services {
            let name = s.name();
            if let Some((_, caps)) = foreign.iter().find(|(n, _)| *n == name) {
                assert_eq!(s.caps(), caps.as_slice(), "{name}");
            } else if let Some((_, dir)) = silex.iter().find(|(n, _)| *n == name) {
                let mut held = s.caps().to_vec();
                held.sort_by_key(|c| format!("{c:?}"));
                assert_eq!(held, caps_read_by(dir, services), "{name}");
            } else {
                panic!("{name} : service sans relevé de ce qu'il utilise");
            }
        }
        assert_eq!(services.len(), foreign.len() + silex.len());
        let total: usize = services.iter().map(|s| s.caps().len()).sum();
        assert_eq!((total, services.len()), (98, 22));
    }

    /// Qui atteint la carte graphique, ou pourquoi ce manifeste est refusé :
    /// son pilote la reçoit seul du gestionnaire ; il nomme **un** gardien du
    /// moteur de rendu, `rendu` ; seuls le bureau, qui a l'écran, et ce gardien
    /// l'appellent ; le gardien seul redonne sa poignée, au moteur ; et seul le
    /// bureau appelle le gardien.
    fn card_rights(text: &str) -> Result<(), String> {
        let manifest = text::parse(text).map_err(|e| format!("{e:?}"))?;
        let services = manifest.services();
        let index = by_name(services);
        let [gpu, keeper, devmgr] = ["gpu", "rendu", "devmgr"].map(&index);
        let named: Vec<Cap> = services[usize::from(gpu)]
            .caps()
            .iter()
            .copied()
            .filter(|c| matches!(c, Cap::Endpoint(_)))
            .collect();
        if named != [Cap::Endpoint(keeper)] {
            return Err("le pilote ne nomme pas le seul gardien".into());
        }
        for s in services {
            let name = s.name();
            let holds = |cap| s.caps().contains(&cap);
            for (what, holds, wanted) in [
                ("carte", holds(Cap::Registry(devmgr, GPU)), name == "gpu"),
                (
                    "pilote",
                    holds(Cap::Endpoint(gpu)),
                    ["bureau", "rendu"].contains(&name),
                ),
                (
                    "don du pilote",
                    s.gives(Cap::Endpoint(gpu)),
                    name == "rendu",
                ),
                (
                    "gardien",
                    holds(Cap::Endpoint(keeper)),
                    ["bureau", "gpu"].contains(&name),
                ),
                (
                    "moteur",
                    holds(Cap::BootEntry(entry_tag(ENGINE_ENTRY))),
                    name == "rendu",
                ),
            ] {
                if holds != wanted {
                    return Err(format!("{what} : {name}"));
                }
            }
        }
        Ok(())
    }

    #[test]
    fn only_the_named_keeper_reaches_the_accelerated_card() {
        for (test, firmware) in every_manifest() {
            assert_eq!(card_rights(&manifest(test, firmware)), Ok(()));
        }
        // Chaque écart est pris.
        for (from, to, why) in [
            (
                "log, endpoint:rendu]\nquota = 44M",
                "log]\nquota = 44M",
                "gardien",
            ),
            (
                "log, endpoint:rendu]\nquota = 44M",
                "log, endpoint:rendu, endpoint:terminal]\nquota = 44M",
                "gardien",
            ),
            (
                "endpoint:gpu, endpoint:inventory",
                "endpoint:gpu+give, endpoint:inventory",
                "don du pilote : bureau",
            ),
            (
                "caps = [endpoint:ext4, log]",
                "caps = [endpoint:ext4, log, endpoint:gpu]",
                "pilote : racine",
            ),
            (
                "caps = [endpoint:ext4, log]",
                "caps = [endpoint:ext4, log, endpoint:rendu]",
                "gardien : racine",
            ),
            (
                "caps = [endpoint:ext4, log]",
                "caps = [endpoint:ext4, log, boot-entry:opaled]",
                "moteur : racine",
            ),
        ] {
            assert_eq!(BUREAU_MANIFEST.matches(from).count(), 1, "{from}");
            let refused = card_rights(&BUREAU_MANIFEST.replacen(from, to, 1));
            assert!(
                refused.as_ref().is_err_and(|e| e.contains(why)),
                "{to} : {refused:?}"
            );
        }
        // Le pilote, et de quoi loger un moteur de 48 Mio (demande AS-9).
        let parsed = text::parse(BUREAU_MANIFEST).unwrap();
        let services = parsed.services();
        let index = by_name(services);
        let driver = &services[usize::from(index("gpu"))];
        assert_eq!(driver.source(), "quartz-gpud");
        assert_eq!(driver.band, Band::Service);
        let keeper = &services[usize::from(index("rendu"))];
        assert_eq!(keeper.source(), "rendud");
        assert_eq!(keeper.after, 1 << index("gpu"));
        assert!(matches!(keeper.quota, basalte_manifest::Quota::Pages(p) if p >= 50 << 8));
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
        let [bureau, reseau, reglages, terminal] =
            ["bureau", "reseau", "reglages", "terminal"].map(&index);
        assert_eq!(
            table,
            format!(
                "{bureau}:bureau:partage+cles:2G/200000;{reseau}:reseau:prive:256K/32:.reseau;\
                 {reglages}:reglages:prive:256K/32:.reglages;\
                 {terminal}:terminal:partage:256M/20000"
            )
        );
        // La valeur calculée à la main pour ce manifeste : le bureau, qui
        // suit désormais `reglagesd` et `arret`, est lancé le dernier (17).
        assert_eq!(
            table,
            "17:bureau:partage+cles:2G/200000;15:reseau:prive:256K/32:.reseau;\
             16:reglages:prive:256K/32:.reglages;20:terminal:partage:256M/20000"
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

    /// Le bureau est le seul client des clés d'Ardoise (`+cles` : état,
    /// activer, déverrouiller), et Ardoise le tient pour tel : un seul
    /// client des clés dans la table, jamais un client `prive`.
    #[test]
    fn only_the_desktop_is_the_key_client() {
        let table = ardoise_clients(BUREAU_MANIFEST).unwrap();
        let keyed: Vec<&str> = table
            .split(';')
            .filter(|e| e.split(':').nth(2).is_some_and(|s| s.ends_with("+cles")))
            .map(|e| e.split(':').nth(1).unwrap())
            .collect();
        assert_eq!(keyed, ["bureau"]);
        let parsed = ardoise_serve::parse_table(table.as_bytes()).unwrap();
        let keys: Vec<bool> = parsed.iter().map(|a| a.keys).collect();
        assert_eq!(keys, [true, false, false, false]);
    }

    /// Le bureau n'a aucun moyen d'atteindre `prive/reseau` : Ardoise ne
    /// donne ce dossier qu'à l'étiquette de `reseau`, que seul `init` pose et
    /// qui ne se transmet que par `endpoint:fs+give`, que seul `terminal` tient,
    /// pour la sienne (`partage`), donnée au shell ;
    /// le bureau a son propre rang, `partage` (`home`) ; et son point
    /// d'appel vers `reseau` ne porte pas de fichiers : `reseau` ne donne
    /// rien.
    #[test]
    fn the_desktop_has_no_way_to_the_network_private_folder() {
        let manifest = text::parse(BUREAU_MANIFEST).unwrap();
        let services = manifest.services();
        let index = by_name(services);
        let [files, memory, bureau, reseau] = ["fs", "memoire", "bureau", "reseau"].map(&index);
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
        assert_eq!(space("bureau"), "partage+cles");
        assert_eq!(space("terminal"), "partage");
        for s in services {
            for server in [files, memory] {
                // L'identité ne se transmet pas : personne ne donne sa
                // poignée d'un service de fichiers, sauf `terminal` au shell.
                let gives = s.gives(Cap::Endpoint(server));
                assert_eq!(gives, s.name() == "terminal", "{}", s.name());
            }
        }
        // `reseau` ne donne rien, et le bureau ne reçoit aucun appel.
        let service = |i: u8| &services[usize::from(i)];
        assert!(
            service(reseau)
                .caps()
                .iter()
                .all(|c| !service(reseau).gives(*c)),
            "reseau donne une capacité"
        );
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
