//! Le disque NVMe des scénarios : une table GPT écrite ici, une partition
//! « système de fichiers Linux » formatée ext4 par `mke2fs -d` dans le
//! fichier même (sans droits d'administrateur), et la partition d'essai de
//! Silex, `silex-essai`, du type et de l'identifiant que le relais
//! d'écriture de Quartz exige — la forme du disque de la machine de
//! l'utilisateur.
//!
//! La partition d'essai est fabriquée de deux façons ([`Spare`]) : comme
//! celle de l'utilisateur, vidée par `wipefs` d'une ancienne zone d'échange
//! (des restes quelconques, l'en-tête de la zone d'échange sans sa
//! signature), qu'Ardoise doit prendre pour vierge ; ou portant un volume
//! ext4, qu'Ardoise doit refuser sans y écrire.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use ardoise_core::{Budget, CheckLimits, Filesystem, MemDevice, check};
use gres_crc32::crc32;
use gres_gpt::{Guid, LINUX_FILESYSTEM};

/// Octets d'un secteur.
pub const SECTOR: u64 = 512;
/// Taille du disque, en secteurs : 64 Mio.
pub const SECTORS: u64 = 131_072;
/// La partition ext4 : du secteur 2 048 (1 Mio), 24 Mio.
pub const EXT4_FIRST: u64 = 2048;
pub const EXT4_SECTORS: u64 = 49_152;
/// La partition d'essai, juste après : 16 Mio. Le reste du disque, jusqu'à
/// la copie de la table, n'appartient à aucune partition.
pub const SPARE_FIRST: u64 = EXT4_FIRST + EXT4_SECTORS;
pub const SPARE_SECTORS: u64 = 32_768;

/// Type « Silex — essai » (8E0FB31F-03CD-42C8-B7E6-420B8F9DD880), le seul
/// que le relais d'écriture de Quartz accorde.
pub const SPARE_KIND: Guid = Guid::from_fields(
    0x8E0F_B31F,
    0x03CD,
    0x42C8,
    [0xB7, 0xE6, 0x42, 0x0B, 0x8F, 0x9D, 0xD8, 0x80],
);
/// Identifiant unique de la partition d'essai de la machine de
/// l'utilisateur (270F876C-8DDC-4754-B653-9728C30EC9F6), que le relais
/// exige aussi.
pub const SPARE_UNIQUE: Guid = Guid::from_fields(
    0x270F_876C,
    0x8DDC,
    0x4754,
    [0xB6, 0x53, 0x97, 0x28, 0xC3, 0x0E, 0xC9, 0xF6],
);

/// Entrées de la table : 128 de 128 octets, 32 secteurs.
const ENTRIES: u64 = 128;
const ENTRY_BYTES: u64 = 128;
const ENTRY_SECTORS: u64 = ENTRIES * ENTRY_BYTES / SECTOR;

/// Identifiants fixes : deux fabrications donnent les mêmes octets.
const DISK_GUID: [u8; 16] = *b"SILEX-DISQUE-001";
const EXT4_GUID: [u8; 16] = *b"SILEX-PART-EXT4-";
const EXT4_UUID: &str = "5a5a5a5a-0000-4000-8000-0000000051e4";
const HASH_SEED: &str = "5a5a5a5a-0000-4000-8000-0000000051e5";
const FOREIGN_UUID: &str = "5a5a5a5a-0000-4000-8000-0000000051e6";
/// Date de fabrication des volumes (2026-12-16), lue par `mke2fs`.
const FAKE_TIME: &str = "1797379200";
/// Graine des restes de la partition d'essai.
const LEFTOVER_SEED: u64 = 0x5113_C0DE_E55A_0001;

/// Ce que porte la racine du volume ext4, dans l'ordre où `racine`
/// l'écrit (ordre des octets du nom) ; `lost+found` est fait par `mke2fs`.
pub const ROOT: [(&str, &str); 5] = [
    ("Documents", "directory"),
    ("Images", "directory"),
    ("bonjour.txt", "file"),
    ("lisezmoi.txt", "file"),
    ("lost+found", "directory"),
];

/// Ce que porte la partition d'essai à la fabrication.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Spare {
    /// Vidée par `wipefs` d'une ancienne zone d'échange : des restes
    /// quelconques, l'en-tête de la zone sans sa signature.
    Wiped,
    /// Un volume ext4 : la partition de quelqu'un d'autre.
    Foreign,
    /// Un volume d'Ardoise tel que Silex 0.35.0 le laissait : les réseaux
    /// enregistrés ([`LEGACY_RESEAU`]) et les réglages
    /// ([`LEGACY_REGLAGES`]) dans `home`, partagé par tous les clients.
    Legacy,
    /// Un volume d'Ardoise neuf, chiffré sous la phrase d'essai
    /// ([`crate::secrets`]) ; sa clé de secours est gardée à côté d'elle.
    Encrypted,
    /// Le même, laissé comme une coupure juste après l'activation : chiffré,
    /// fermé, sans `home` ni dossiers privés (pas de réadmission).
    EncryptedNoHome,
    /// Le volume d'avant ([`Spare::Legacy`]), marqué par
    /// [`UNREADABLE_MARK`] : le bureau de l'image d'essai rend alors l'état
    /// des clés illisible le temps du démarrage.
    Unreadable,
    /// Un volume chiffré activé par Ardoise 0.21.6 ([`UNBOUND_VOLUME`]) :
    /// ses dossiers privés ne sont liés à aucun client.
    Unbound,
}

impl Spare {
    /// Rang du disque de ce genre dans ce que rend [`make`].
    #[must_use]
    pub const fn index(self) -> usize {
        match self {
            Self::Wiped => 0,
            Self::Foreign => 1,
            Self::Legacy => 2,
            Self::Encrypted => 3,
            Self::EncryptedNoHome => 4,
            Self::Unreadable => 5,
            Self::Unbound => 6,
        }
    }
}

/// Les réseaux enregistrés d'un volume d'avant Ardoise 0.17.0, dans
/// `home/.reseau` : une phrase d'essai, qui ne protège rien. Le nom est
/// assez particulier pour être cherché au journal, qui ne le dit jamais.
pub const LEGACY_RESEAU: &[u8] = b"ssid=Reseau-d-essai-ancien\npsk=phrase-d-essai-ancienne\n";
/// Les réglages du même volume, dans `home/.reglages` : thème clair.
pub const LEGACY_REGLAGES: &[u8] = b"# reglages 1\nbureau.theme=clair\n";

/// La marque du volume du scénario `cles-illisibles`, dans `home`
/// (le bureau la cherche à la racine qu'Ardoise lui donne).
pub const UNREADABLE_MARK: &str = "home/.essai-cles-illisibles";

/// Le volume d'Ardoise de la partition d'essai tel que Silex 0.35.0 le
/// laissait : `home` (avec les deux fichiers des services, à côté de ce
/// qu'`ardoised` pose à la création) et `system/version` ; avec `marked`,
/// `home` porte aussi [`UNREADABLE_MARK`].
fn legacy_volume(marked: bool) -> io::Result<Vec<u8>> {
    use ardoise_core::{BuildOptions, Dir, Entry, build};
    let mut home = Dir::new();
    home.entries.insert(
        b"Bienvenue.txt".to_vec(),
        Entry::File(b"Bienvenue dans Silex.\n".to_vec()),
    );
    home.entries
        .insert(b"Documents".to_vec(), Entry::Dir(Dir::new()));
    home.entries
        .insert(b".reseau".to_vec(), Entry::File(LEGACY_RESEAU.to_vec()));
    home.entries
        .insert(b".reglages".to_vec(), Entry::File(LEGACY_REGLAGES.to_vec()));
    if marked {
        let name = UNREADABLE_MARK.trim_start_matches("home/");
        home.entries.insert(
            name.as_bytes().to_vec(),
            Entry::File(b"image d'essai seulement\n".to_vec()),
        );
    }
    let mut system = Dir::new();
    system
        .entries
        .insert(b"version".to_vec(), Entry::File(b"0.15.0".to_vec()));
    let mut root = Dir::new();
    root.entries.insert(b"home".to_vec(), Entry::Dir(home));
    root.entries.insert(b"system".to_vec(), Entry::Dir(system));
    let blocks = SPARE_SECTORS * SECTOR / 4096;
    let mut device = MemDevice::new(blocks);
    let options = BuildOptions {
        total_blocks: blocks,
        uuid: *b"SILEX-ANCIEN-035",
        time: 1_797_379_200,
        reserved_blocks: None,
    };
    build(&mut device, &root, &options).map_err(|e| io::Error::other(format!("{e:?}")))?;
    let mut volume = vec![0u8; at(SPARE_SECTORS * SECTOR)];
    ardoise_core::read_bytes(&device, 0, &mut volume)
        .map_err(|e| io::Error::other(format!("{e:?}")))?;
    Ok(volume)
}

/// Un volume d'Ardoise de la taille de la partition d'essai, chiffré sous
/// la phrase d'essai comme `ardoised` le laisse : le vrai serveur
/// d'Ardoise admet les clients de la table du bureau, le bureau demande
/// l'activation (protocole des clés, comme sous QEMU), et l'admission est
/// refaite sur le volume reformaté, encore ouvert. L'aléa est celui de
/// l'hôte ([`crate::secrets::HostRandom`]). La clé de secours est mise en
/// texte et gardée dans le dossier des secrets d'essai, jamais ailleurs.
/// Sans `readmit` : le volume tel qu'une coupure le laisse juste après la
/// dernière étape de l'activation, avant que le serveur ne refasse `home`
/// (la clé de secours n'est pas gardée). (Un volume fait par `ardoise mkfs --chiffre`, sans admission avant la
/// fermeture, est servi sans quotas une fois fermé : « quota … not
/// applied ».)
fn encrypted_volume(readmit: bool) -> io::Result<Vec<u8>> {
    use std::cell::RefCell;
    use std::rc::Rc;

    use ardoise_core::{BuildOptions, Dir, Entry, FsWriter, WriteOptions, build};
    use ardoise_proto::{DATA_MAX, Link, Words};
    use ardoise_serve::{ArdoiseVolume, Server, parse_table};
    use jaspe_bureau::Keys;
    use silex_pilotes::keys::ArdoiseKeys;

    type Shared = Rc<RefCell<Server<ArdoiseVolume<MemDevice>>>>;

    /// Le bureau, appelant du protocole, sur le serveur de l'hôte.
    struct Desktop(Shared, u64);

    impl Link for Desktop {
        type Error = ();

        fn call(
            &mut self,
            words: Words,
            data: &[u8],
            reply: &mut [u8; DATA_MAX],
        ) -> Result<(Words, usize), ()> {
            Ok(self.0.borrow_mut().serve(self.1, words, data, 1_000, reply))
        }
    }

    fn failed(e: impl core::fmt::Debug) -> io::Error {
        io::Error::other(format!("image chiffrée d'essai : {e:?}"))
    }

    let table_text =
        crate::image::ardoise_clients(crate::image::BUREAU_MANIFEST).map_err(failed)?;
    let table = parse_table(table_text.as_bytes()).map_err(failed)?;
    let desktop = table
        .iter()
        .find(|c| c.name == b"bureau".as_slice())
        .map(|c| c.caller)
        .ok_or_else(|| failed("pas de bureau dans la table"))?;
    let admit = |server: &Shared| -> io::Result<()> {
        let mut s = server.borrow_mut();
        s.allow_derive(1);
        for client in &table {
            s.admit(client, 5).map_err(failed)?;
        }
        for accounted in s.account(&table, 5) {
            accounted.result.map_err(failed)?;
        }
        s.commit().map(|_| ()).map_err(failed)
    };

    let mut root = Dir::new();
    root.entries
        .insert(b"home".to_vec(), Entry::Dir(Dir::new()));
    let blocks = SPARE_SECTORS * SECTOR / 4096;
    let mut device = MemDevice::new(blocks);
    let options = BuildOptions {
        total_blocks: blocks,
        uuid: *b"SILEX-CHIFFRE-45",
        time: 1_797_379_200,
        reserved_blocks: None,
    };
    build(&mut device, &root, &options).map_err(failed)?;
    let mut writer = FsWriter::mount(device, WriteOptions::default()).map_err(failed)?;
    writer
        .set_entropy(Box::new(crate::secrets::HostRandom::new()))
        .map_err(failed)?;
    // Comme `ardoised` (0.21.3) : le volume neuf porte `system/version` en
    // clair dès sa construction.
    fn clear_tree() -> Dir {
        let mut system = Dir::new();
        system.entries.insert(
            b"version".to_vec(),
            Entry::File(b"image chiffree d'essai".to_vec()),
        );
        let mut root = Dir::new();
        root.entries.insert(b"system".to_vec(), Entry::Dir(system));
        root
    }
    let work = crate::build::work_dir();
    let phrase = crate::secrets::phrase(&work)?;
    if !readmit {
        // Ce que l'activation d'Ardoise laisse sur le disque quand la
        // coupure tombe après sa dernière étape, avant que le serveur ne
        // refasse `home` : le volume neuf, chiffré, son arbre en clair
        // seulement.
        let mut key = writer
            .reformat_encrypted_onto(phrase.as_bytes(), 5, &clear_tree(), &mut |_, _| {})
            .map_err(failed)?;
        key.fill(0);
        let device = writer.into_device();
        let mut volume = vec![0u8; at(SPARE_SECTORS * SECTOR)];
        ardoise_core::read_bytes(&device, 0, &mut volume).map_err(failed)?;
        return Ok(volume);
    }
    let volume = ArdoiseVolume::new(writer).formatting_onto(clear_tree);
    let server: Shared = Rc::new(RefCell::new(Server::new(volume)));
    admit(&server)?;
    let mut text = ArdoiseKeys::new(Desktop(Rc::clone(&server), desktop))
        .activate(phrase.as_bytes())
        .map_err(failed)?;
    crate::secrets::keep_recovery(&work, &text)?;
    text.fill(0);
    if !server.borrow_mut().take_reformatted() {
        return Err(failed("le volume n'a pas été reformaté"));
    }
    admit(&server)?;
    let device = Rc::try_unwrap(server)
        .map_err(|_| failed("serveur encore partagé"))?
        .into_inner()
        .into_volume()
        .into_writer()
        .into_device();
    let mut volume = vec![0u8; at(SPARE_SECTORS * SECTOR)];
    ardoise_core::read_bytes(&device, 0, &mut volume).map_err(failed)?;
    Ok(volume)
}

/// Le volume chiffré qu'Ardoise 0.21.6 a écrit pour les essais d'Ardoise
/// (phrase publique, aléa fixé : aucun secret) : son nombre de blocs, puis
/// chaque bloc non nul, précédé de son numéro.
const UNBOUND_VOLUME: &[u8] =
    include_bytes!("../../../freres/ardoise/crates/ardoise-serve/tests/fixtures/volume-0.21.6.img");
/// Sa phrase, publique.
pub const UNBOUND_PHRASE: &str = "phrase d'essai du service";

/// [`UNBOUND_VOLUME`] déplié.
fn unbound_volume() -> io::Result<Vec<u8>> {
    let bad = || io::Error::other("volume d'Ardoise 0.21.6 mal formé");
    let number = |bytes: &[u8]| -> io::Result<usize> {
        let word = bytes.first_chunk::<4>().ok_or_else(bad)?;
        usize::try_from(u32::from_le_bytes(*word)).map_err(|_| bad())
    };
    let mut volume = vec![0u8; number(UNBOUND_VOLUME)? * 4096];
    for record in UNBOUND_VOLUME[4..].chunks(4 + 4096) {
        let start = number(record)? * 4096;
        volume
            .get_mut(start..start + 4096)
            .ok_or_else(bad)?
            .copy_from_slice(record.get(4..4 + 4096).ok_or_else(bad)?);
    }
    Ok(volume)
}

/// Une partition de la table.
struct Part {
    type_guid: [u8; 16],
    guid: [u8; 16],
    first: u64,
    sectors: u64,
    name: &'static str,
}

fn at(offset: u64) -> usize {
    usize::try_from(offset).expect("décalage dans le disque")
}

fn put(disk: &mut [u8], offset: u64, bytes: &[u8]) {
    let start = at(offset);
    disk[start..start + bytes.len()].copy_from_slice(bytes);
}

/// En-tête GPT de 92 octets, sa somme calculée.
fn header(this: u64, other: u64, entries_at: u64, sectors: u64, entries_crc: u32) -> Vec<u8> {
    let mut h = Vec::with_capacity(92);
    h.extend_from_slice(b"EFI PART");
    h.extend_from_slice(&0x0001_0000u32.to_le_bytes());
    h.extend_from_slice(&92u32.to_le_bytes());
    h.extend_from_slice(&0u32.to_le_bytes()); // somme, plus bas
    h.extend_from_slice(&0u32.to_le_bytes());
    h.extend_from_slice(&this.to_le_bytes());
    h.extend_from_slice(&other.to_le_bytes());
    h.extend_from_slice(&(2 + ENTRY_SECTORS).to_le_bytes());
    h.extend_from_slice(&(sectors - 2 - ENTRY_SECTORS).to_le_bytes());
    h.extend_from_slice(&DISK_GUID);
    h.extend_from_slice(&entries_at.to_le_bytes());
    h.extend_from_slice(&(ENTRIES as u32).to_le_bytes());
    h.extend_from_slice(&(ENTRY_BYTES as u32).to_le_bytes());
    h.extend_from_slice(&entries_crc.to_le_bytes());
    let sum = crc32(&h);
    h[16..20].copy_from_slice(&sum.to_le_bytes());
    h
}

/// Un disque de `sectors` secteurs, vide hors de sa table GPT : amorce
/// protectrice, en-tête et entrées au début, leur copie à la fin.
fn gpt_disk(sectors: u64, parts: &[Part]) -> Vec<u8> {
    let mut disk = vec![0u8; at(sectors * SECTOR)];
    // Amorce protectrice : une partition 0xEE couvre tout le disque.
    let span = u32::try_from(sectors - 1).unwrap_or(u32::MAX);
    let mut mbr = [0u8; 16];
    mbr[1..4].copy_from_slice(&[0x00, 0x02, 0x00]);
    mbr[4] = 0xEE;
    mbr[5..8].copy_from_slice(&[0xFF, 0xFF, 0xFF]);
    mbr[8..12].copy_from_slice(&1u32.to_le_bytes());
    mbr[12..16].copy_from_slice(&span.to_le_bytes());
    put(&mut disk, 446, &mbr);
    put(&mut disk, 510, &[0x55, 0xAA]);
    let mut entries = vec![0u8; at(ENTRIES * ENTRY_BYTES)];
    for (i, part) in parts.iter().enumerate() {
        let e = &mut entries[i * 128..(i + 1) * 128];
        e[0..16].copy_from_slice(&part.type_guid);
        e[16..32].copy_from_slice(&part.guid);
        e[32..40].copy_from_slice(&part.first.to_le_bytes());
        e[40..48].copy_from_slice(&(part.first + part.sectors - 1).to_le_bytes());
        for (j, unit) in part.name.encode_utf16().take(36).enumerate() {
            e[56 + 2 * j..58 + 2 * j].copy_from_slice(&unit.to_le_bytes());
        }
    }
    let entries_crc = crc32(&entries);
    let last = sectors - 1;
    let backup_entries = last - ENTRY_SECTORS;
    put(&mut disk, 2 * SECTOR, &entries);
    put(&mut disk, backup_entries * SECTOR, &entries);
    put(&mut disk, SECTOR, &header(1, last, 2, sectors, entries_crc));
    put(
        &mut disk,
        last * SECTOR,
        &header(last, 1, backup_entries, sectors, entries_crc),
    );
    disk
}

/// La table du disque des scénarios.
fn parts() -> [Part; 2] {
    [
        Part {
            type_guid: LINUX_FILESYSTEM.0,
            guid: EXT4_GUID,
            first: EXT4_FIRST,
            sectors: EXT4_SECTORS,
            name: "systeme",
        },
        Part {
            type_guid: SPARE_KIND.0,
            guid: SPARE_UNIQUE.0,
            first: SPARE_FIRST,
            sectors: SPARE_SECTORS,
            name: "silex-essai",
        },
    ]
}

/// Les restes d'une zone d'échange de `bytes` octets vidée par `wipefs` :
/// la première page porte l'en-tête de `mkswap` (version 1, dernière page,
/// identifiant, étiquette) et des zéros, sa signature `SWAPSPACE2` effacée
/// ; les autres pages, des octets quelconques (une graine fixe : deux
/// fabrications donnent les mêmes).
fn wiped_swap(bytes: usize) -> Vec<u8> {
    const PAGE: usize = 4096;
    let mut area = vec![0u8; bytes];
    let mut state = LEFTOVER_SEED;
    for chunk in area[PAGE..].chunks_mut(8) {
        // xorshift64
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        let word = state.to_le_bytes();
        chunk.copy_from_slice(&word[..chunk.len()]);
    }
    let last_page = u32::try_from(bytes / PAGE - 1).expect("pages de la zone");
    area[1024..1028].copy_from_slice(&1u32.to_le_bytes());
    area[1028..1032].copy_from_slice(&last_page.to_le_bytes());
    area[1036..1052].copy_from_slice(b"ANCIEN-ECHANGE-1");
    area[1052..1058].copy_from_slice(b"echang");
    // `wipefs` n'efface que la signature : dix octets nuls à la fin de la
    // première page, où `mkswap` avait écrit `SWAPSPACE2`.
    area[PAGE - 10..PAGE].fill(0);
    area
}

/// Lance `program` ; refuse s'il échoue, avec sa sortie d'erreur.
fn run(program: &str, args: &[&str]) -> io::Result<()> {
    let out = Command::new(program)
        .args(args)
        .env("E2FSPROGS_FAKE_TIME", FAKE_TIME)
        .stdin(Stdio::null())
        .output()
        .map_err(|e| io::Error::other(format!("{program} : {e} (e2fsprogs est nécessaire)")))?;
    if out.status.success() {
        Ok(())
    } else {
        Err(io::Error::other(format!(
            "{program} a échoué : {}",
            String::from_utf8_lossy(&out.stderr)
        )))
    }
}

/// Un volume ext4 de `sectors` secteurs fait par `mke2fs` dans `path` à
/// partir du secteur `first`, puis vérifié par `e2fsck` sans y écrire.
fn ext4(
    path: &str,
    first: u64,
    sectors: u64,
    label: &str,
    uuid: &str,
    tree: Option<&Path>,
) -> io::Result<()> {
    let offset = first * SECTOR;
    let size = format!("{}k", sectors * SECTOR / 1024);
    let options = format!("offset={offset},hash_seed={HASH_SEED}");
    let mut args = vec![
        "-q", "-F", "-t", "ext4", "-b", "4096", "-L", label, "-U", uuid, "-E", &options,
    ];
    let tree = tree.map(|t| t.to_str().expect("chemin en UTF-8").to_string());
    if let Some(tree) = &tree {
        args.extend(["-d", tree.as_str()]);
    }
    args.extend([path, size.as_str()]);
    run("mke2fs", &args)?;
    run("e2fsck", &["-fn", &format!("{path}?offset={offset}")])
}

/// Fabrique dans `dir` l'arbre de la racine puis les trois disques des
/// scénarios : `vierge.img`, la partition d'essai vidée par `wipefs`,
/// `etrangere.img`, la même où `mke2fs` a fait un volume ext4 dans la
/// partition d'essai, `ancien.img`, la même où la partition porte un
/// volume d'Ardoise de Silex 0.35.0 ([`Spare::Legacy`]), et `chiffre.img`,
/// où elle porte un volume chiffré sous la phrase d'essai
/// ([`Spare::Encrypted`]), et `chiffre-sans-home.img`, le même tel qu'une
/// coupure le laisse juste après l'activation ([`Spare::EncryptedNoHome`]),
/// et `cles-illisibles.img`, le volume d'avant marqué
/// ([`Spare::Unreadable`]), et `chiffre-non-lie.img`, au volume chiffré
/// d'Ardoise 0.21.6 ([`Spare::Unbound`]).
/// Rend leurs chemins, dans l'ordre de
/// [`Spare::index`]. Les volumes ext4 sont vérifiés par `e2fsck`, sans rien
/// y écrire. Des fichiers d'image seulement, jamais un disque réel.
pub fn make(dir: &Path) -> io::Result<[PathBuf; 7]> {
    if dir.exists() {
        fs::remove_dir_all(dir)?;
    }
    let tree = dir.join("arbre");
    fs::create_dir_all(tree.join("Documents"))?;
    fs::create_dir_all(tree.join("Images"))?;
    fs::write(tree.join("bonjour.txt"), "bonjour depuis le disque\n")?;
    fs::write(
        tree.join("lisezmoi.txt"),
        "Volume d'essai de Silex : lu, jamais écrit.\n",
    )?;
    let wiped = dir.join("vierge.img");
    let mut disk = gpt_disk(SECTORS, &parts());
    put(
        &mut disk,
        SPARE_FIRST * SECTOR,
        &wiped_swap(at(SPARE_SECTORS * SECTOR)),
    );
    fs::write(&wiped, disk)?;
    let path = wiped.to_str().expect("chemin en UTF-8");
    ext4(
        path,
        EXT4_FIRST,
        EXT4_SECTORS,
        "systeme",
        EXT4_UUID,
        Some(&tree),
    )?;
    let foreign = dir.join("etrangere.img");
    fs::copy(&wiped, &foreign)?;
    ext4(
        foreign.to_str().expect("chemin en UTF-8"),
        SPARE_FIRST,
        SPARE_SECTORS,
        "etrangere",
        FOREIGN_UUID,
        None,
    )?;
    let legacy = dir.join("ancien.img");
    let mut disk = fs::read(&wiped)?;
    put(&mut disk, SPARE_FIRST * SECTOR, &legacy_volume(false)?);
    fs::write(&legacy, disk)?;
    let unreadable = dir.join("cles-illisibles.img");
    let mut disk = fs::read(&wiped)?;
    put(&mut disk, SPARE_FIRST * SECTOR, &legacy_volume(true)?);
    fs::write(&unreadable, disk)?;
    let encrypted = dir.join("chiffre.img");
    let mut disk = fs::read(&wiped)?;
    put(&mut disk, SPARE_FIRST * SECTOR, &encrypted_volume(true)?);
    fs::write(&encrypted, disk)?;
    let no_home = dir.join("chiffre-sans-home.img");
    let mut disk = fs::read(&wiped)?;
    put(&mut disk, SPARE_FIRST * SECTOR, &encrypted_volume(false)?);
    fs::write(&no_home, disk)?;
    let unbound = dir.join("chiffre-non-lie.img");
    let mut disk = fs::read(&wiped)?;
    put(&mut disk, SPARE_FIRST * SECTOR, &unbound_volume()?);
    fs::write(&unbound, disk)?;
    for image in [
        &wiped,
        &foreign,
        &legacy,
        &encrypted,
        &no_home,
        &unreadable,
        &unbound,
    ] {
        let bytes = fs::metadata(image)?.len();
        if bytes != SECTORS * SECTOR {
            return Err(io::Error::other(format!(
                "{} fait {bytes} octets au lieu de {}",
                image.display(),
                SECTORS * SECTOR
            )));
        }
    }
    Ok([
        wiped, foreign, legacy, encrypted, no_home, unreadable, unbound,
    ])
}

/// Les octets de la partition d'essai.
pub fn spare(disk: &[u8]) -> &[u8] {
    &disk[at(SPARE_FIRST * SECTOR)..at((SPARE_FIRST + SPARE_SECTORS) * SECTOR)]
}

/// Premier octet, hors de la partition d'essai, où `after` diffère de
/// `before` ; `None` : tout ce qui n'est pas la partition est identique.
pub fn changed_outside_spare(before: &[u8], after: &[u8]) -> Option<u64> {
    if before.len() != after.len() {
        return Some(before.len().min(after.len()) as u64);
    }
    let (start, end) = (
        at(SPARE_FIRST * SECTOR),
        at((SPARE_FIRST + SPARE_SECTORS) * SECTOR),
    );
    let differs = |range: std::ops::Range<usize>| {
        let offset = range.start;
        before[range.clone()]
            .iter()
            .zip(&after[range])
            .position(|(a, b)| a != b)
            .map(|i| (offset + i) as u64)
    };
    differs(0..start).or_else(|| differs(end..before.len()))
}

/// Le volume d'Ardoise de la partition d'essai, monté sur l'hôte et vérifié
/// en entier.
fn mounted(disk: &[u8]) -> Result<Filesystem<MemDevice>, String> {
    let fs = Filesystem::mount(MemDevice::from_bytes(spare(disk)))
        .map_err(|e| format!("le volume de la partition d'essai ne se monte pas : {e:?}"))?;
    let report = check(&fs, &CheckLimits::default());
    if !report.errors.is_empty() || report.truncated {
        return Err(format!(
            "le volume de la partition d'essai porte des erreurs : {:?}",
            report.errors
        ));
    }
    Ok(fs)
}

/// Le volume de la partition d'essai, relu sur l'hôte et vérifié : est-il
/// chiffré, et chacun de `paths` y est-il (un volume fermé ne dit rien de
/// ce qu'il chiffre : `false`) ?
pub fn spare_state(disk: &[u8], paths: &[&str]) -> Result<(bool, Vec<bool>), String> {
    let fs = mounted(disk)?;
    let sealed = fs
        .key_state()
        .map_err(|e| format!("état des clés : {e:?}"))?
        != ardoise_core::KeyState::Clear;
    let mut budget = Budget::new(u64::MAX);
    let found = paths
        .iter()
        .map(|p| fs.resolve(p.as_bytes(), &mut budget).is_ok())
        .collect();
    Ok((sealed, found))
}

/// Comme [`spare_file`], le volume ouvert d'abord par la phrase `phrase`
/// (volume chiffré) : ce qu'un fichier porte une fois déchiffré.
pub fn spare_file_opened(disk: &[u8], path: &str, phrase: &[u8]) -> Result<Vec<u8>, String> {
    let mut fs = mounted(disk)?;
    fs.unlock(ardoise_core::Secret::Passphrase(phrase))
        .map_err(|e| format!("le volume ne s'ouvre pas par la phrase : {e:?}"))?;
    read_file(&fs, path)
}

/// Le volume d'Ardoise de la partition d'essai, relu sur l'hôte : vérifié
/// en entier, puis le contenu du fichier `path` (depuis la racine du
/// volume). Refuse un volume qui ne se monte pas ou qui porte une erreur.
pub fn spare_file(disk: &[u8], path: &str) -> Result<Vec<u8>, String> {
    read_file(&mounted(disk)?, path)
}

/// Le contenu du fichier `path` d'un volume monté.
fn read_file(fs: &Filesystem<MemDevice>, path: &str) -> Result<Vec<u8>, String> {
    let mut budget = Budget::new(u64::MAX);
    let (id, _) = fs
        .resolve(path.as_bytes(), &mut budget)
        .map_err(|e| format!("{path} absent du volume : {e:?}"))?;
    let size = fs
        .stat(id, &mut budget)
        .map_err(|e| format!("{path} : {e:?}"))?
        .size;
    let mut content = vec![0u8; usize::try_from(size).map_err(|e| e.to_string())?];
    let read = fs
        .read_at(id, 0, &mut content, &mut budget)
        .map_err(|e| format!("{path} : {e:?}"))?;
    content.truncate(read);
    Ok(content)
}

#[cfg(test)]
mod tests {
    use ardoise_core::{BuildOptions, Dir, Entry, Secret, build};
    use ardoise_disk::{Content, examine};
    use gres_gpt::SectorRead;

    use super::*;

    /// Le disque en mémoire, lu par secteurs comme Grès le demande.
    struct Image<'a>(&'a [u8]);

    impl SectorRead for Image<'_> {
        type Error = ();

        fn sector_size(&self) -> usize {
            512
        }

        fn sector_count(&self) -> u64 {
            self.0.len() as u64 / SECTOR
        }

        fn read_sectors(&mut self, lba: u64, buf: &mut [u8]) -> Result<(), ()> {
            let start = at(lba * SECTOR);
            buf.copy_from_slice(self.0.get(start..start + buf.len()).ok_or(())?);
            Ok(())
        }
    }

    #[test]
    fn the_relay_finds_the_test_partition_by_kind_and_unique_identifier() {
        let disk = gpt_disk(SECTORS, &parts());
        let mut buf = vec![0u8; gres_gpt::TABLE_BYTES_MAX];
        let table = gres_gpt::read(&mut Image(&disk), &mut buf).unwrap();
        let spare = table.find(SPARE_KIND, SPARE_UNIQUE).unwrap();
        assert_eq!((spare.first, spare.sectors), (SPARE_FIRST, SPARE_SECTORS));
        let name: String = char::decode_utf16(spare.name().iter().copied())
            .map(|c| c.unwrap())
            .collect();
        assert_eq!(name, "silex-essai");
        let linux: Vec<_> = table
            .partitions()
            .filter(|p| p.kind == LINUX_FILESYSTEM)
            .collect();
        assert_eq!(linux.len(), 1);
        assert_eq!(
            (linux[0].first, linux[0].sectors),
            (EXT4_FIRST, EXT4_SECTORS)
        );
        // Les identifiants s'écrivent comme l'utilisateur les lit.
        assert_eq!(
            SPARE_KIND.0[..4],
            [0x1F, 0xB3, 0x0F, 0x8E],
            "trois premiers groupes à l'envers sur le disque"
        );
        // La copie de la fin : en-tête scellé, qui se désigne lui-même et
        // désigne le principal, entrées identiques.
        let last = at((SECTORS - 1) * SECTOR);
        let mut backup = disk[last..last + 92].to_vec();
        assert_eq!(&backup[..8], b"EFI PART");
        let sum = u32::from_le_bytes(backup[16..20].try_into().unwrap());
        backup[16..20].fill(0);
        assert_eq!(sum, crc32(&backup));
        assert_eq!(backup[24..32], (SECTORS - 1).to_le_bytes());
        assert_eq!(backup[32..40], 1u64.to_le_bytes());
        let entries = at((SECTORS - 1 - ENTRY_SECTORS) * SECTOR);
        assert_eq!(disk[entries..entries + 16384], disk[1024..1024 + 16384]);
    }

    /// La partition de l'utilisateur : vidée par `wipefs` d'une ancienne
    /// zone d'échange. Ardoise doit la dire vierge — et elle n'est pas
    /// nulle.
    #[test]
    fn a_swap_area_emptied_by_wipefs_is_blank_for_ardoise() {
        let area = wiped_swap(at(SPARE_SECTORS * SECTOR));
        assert!(area.iter().filter(|&&b| b != 0).count() > area.len() / 2);
        assert_eq!(area[1024..1028], 1u32.to_le_bytes());
        assert_eq!(examine(&MemDevice::from_bytes(&area)), Ok(Content::Blank));
        // La même avec sa signature : Ardoise la reconnaît et la refuse.
        let mut swap = area.clone();
        swap[4086..4096].copy_from_slice(b"SWAPSPACE2");
        assert!(matches!(
            examine(&MemDevice::from_bytes(&swap)),
            Ok(Content::Foreign(_))
        ));
    }

    #[test]
    fn the_disk_is_made_without_privileges_and_keeps_its_table() {
        let dir = crate::build::work_dir().join("test-disque");
        let [
            wiped,
            foreign,
            legacy,
            encrypted,
            no_home,
            unreadable,
            unbound,
        ] = make(&dir).unwrap();
        let disk = fs::read(&wiped).unwrap();
        // `mke2fs` a écrit dans la partition, pas dans la table.
        assert_eq!(disk[..2 * 512], gpt_disk(SECTORS, &parts())[..2 * 512]);
        let mut buf = vec![0u8; gres_gpt::TABLE_BYTES_MAX];
        assert_eq!(
            gres_gpt::read(&mut Image(&disk), &mut buf)
                .unwrap()
                .partitions()
                .count(),
            2
        );
        // Signature du superbloc ext4 (0xEF53), à 1 024 octets du début de
        // la partition ; la partition d'essai porte les restes attendus.
        let superblock = at(EXT4_FIRST * SECTOR) + 1024;
        assert_eq!(disk[superblock + 56..superblock + 58], [0x53, 0xEF]);
        assert_eq!(spare(&disk), wiped_swap(at(SPARE_SECTORS * SECTOR)));
        assert_eq!(changed_outside_spare(&disk, &disk), None);

        // Le volume étranger n'a été fait que dans la partition d'essai.
        let foreign = fs::read(&foreign).unwrap();
        assert_eq!(changed_outside_spare(&disk, &foreign), None);
        assert!(matches!(
            examine(&MemDevice::from_bytes(spare(&foreign))),
            Ok(Content::Foreign(_))
        ));
        // Le volume chiffré d'Ardoise 0.21.6 : dans la partition d'essai
        // seulement, reconnu, et ses comptes liés à personne.
        let unbound = fs::read(&unbound).unwrap();
        assert_eq!(changed_outside_spare(&disk, &unbound), None);
        let bound = |disk: &[u8]| {
            let writer = ardoise_core::FsWriter::mount(
                MemDevice::from_bytes(spare(disk)),
                ardoise_core::WriteOptions::default(),
            );
            writer.unwrap().accounts_bound().unwrap()
        };
        assert!(!bound(&unbound));
        assert!(bound(&fs::read(&encrypted).unwrap()));
        // Le volume d'avant : dans la partition d'essai seulement, sain, ses
        // deux fichiers dans `home`.
        let legacy = fs::read(&legacy).unwrap();
        assert_eq!(changed_outside_spare(&disk, &legacy), None);
        assert_eq!(spare_file(&legacy, "home/.reseau").unwrap(), LEGACY_RESEAU);
        assert_eq!(
            spare_file(&legacy, "home/.reglages").unwrap(),
            LEGACY_REGLAGES
        );
        assert_eq!(spare_file(&legacy, "system/version").unwrap(), b"0.15.0");
        assert_eq!(
            spare_state(&legacy, &["home/.reseau", "home/absent"]).unwrap(),
            (false, vec![true, false])
        );
        // Le volume du scénario `cles-illisibles` : celui d'avant, avec la
        // marque que le bureau d'essai lit ; la marque n'est que là.
        let unreadable = fs::read(&unreadable).unwrap();
        assert_eq!(changed_outside_spare(&disk, &unreadable), None);
        assert_eq!(
            spare_state(&unreadable, &[UNREADABLE_MARK, "home/.reseau"]).unwrap(),
            (false, vec![true, true])
        );
        assert_eq!(
            spare_state(&legacy, &[UNREADABLE_MARK]).unwrap(),
            (false, vec![false])
        );
        // Le volume chiffré d'essai : fermé sur l'hôte, dans la partition
        // seulement ; la phrase d'essai et la clé de secours gardée
        // l'ouvrent, une autre phrase non ; ni l'une ni l'autre n'est en
        // clair sur le disque.
        let encrypted = fs::read(&encrypted).unwrap();
        assert_eq!(changed_outside_spare(&disk, &encrypted), None);
        assert!(spare_state(&encrypted, &[]).unwrap().0);
        assert!(spare_file(&encrypted, "system/version").is_ok());
        let work = crate::build::work_dir();
        let phrase = crate::secrets::phrase(&work).unwrap();
        let recovery = crate::secrets::recovery(&work).unwrap();
        assert_eq!(recovery.len(), ardoise_proto::RECOVERY_TEXT_LEN);
        let key = ardoise_proto::parse_recovery(recovery.as_bytes()).unwrap();
        for (secret, opens) in [
            (Secret::Passphrase(phrase.as_bytes()), true),
            (Secret::Recovery(&key), true),
            (Secret::Passphrase(b"pierre de feu"), false),
        ] {
            let mut fs = Filesystem::mount(MemDevice::from_bytes(spare(&encrypted))).unwrap();
            assert_eq!(fs.unlock(secret).is_ok(), opens);
        }
        for secret in [phrase.as_bytes(), recovery.as_bytes()] {
            assert!(!encrypted.windows(secret.len()).any(|w| w == secret));
        }
        // Relu ouvert par la phrase : `home` est là ; une phrase fausse ne
        // lit rien.
        assert_eq!(
            spare_file_opened(&encrypted, "system/version", phrase.as_bytes()).map(|_| ()),
            Ok(())
        );
        assert!(spare_file_opened(&encrypted, "home/absent", phrase.as_bytes()).is_err());
        assert!(spare_file_opened(&encrypted, "system/version", b"pierre de feu").is_err());
        // Coupé juste après l'activation : chiffré, `system/version` en
        // clair, pas de `home`, même ouvert.
        let no_home = fs::read(&no_home).unwrap();
        assert_eq!(changed_outside_spare(&disk, &no_home), None);
        assert!(spare_state(&no_home, &[]).unwrap().0);
        assert!(spare_file(&no_home, "system/version").is_ok());
        let opened = spare_file_opened(&no_home, "home", phrase.as_bytes());
        assert!(
            matches!(&opened, Err(e) if e.contains("NotFound")),
            "{opened:?}"
        );
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_change_outside_the_test_partition_is_found() {
        let before = gpt_disk(SECTORS, &parts());
        let mut after = before.clone();
        after[at(SPARE_FIRST * SECTOR) + 7] ^= 1;
        assert_eq!(changed_outside_spare(&before, &after), None);
        let last = at((SPARE_FIRST + SPARE_SECTORS) * SECTOR);
        after[last] ^= 1;
        assert_eq!(changed_outside_spare(&before, &after), Some(last as u64));
        after[last - at(SPARE_SECTORS * SECTOR) - 1] ^= 1;
        assert_eq!(
            changed_outside_spare(&before, &after),
            Some((last - at(SPARE_SECTORS * SECTOR) - 1) as u64)
        );
    }

    #[test]
    fn a_file_of_the_volume_is_read_back_on_the_host() {
        let mut home = Dir::new();
        home.entries
            .insert(b"essai.txt".to_vec(), Entry::File(b"bonjour\n".to_vec()));
        let mut root = Dir::new();
        root.entries.insert(b"home".to_vec(), Entry::Dir(home));
        let blocks = SPARE_SECTORS * SECTOR / 4096;
        let mut device = MemDevice::new(blocks);
        let options = BuildOptions {
            total_blocks: blocks,
            uuid: [7; 16],
            time: 1,
            reserved_blocks: None,
        };
        build(&mut device, &root, &options).unwrap();
        let mut disk = gpt_disk(SECTORS, &parts());
        let mut volume = vec![0u8; at(SPARE_SECTORS * SECTOR)];
        ardoise_core::read_bytes(&device, 0, &mut volume).unwrap();
        put(&mut disk, SPARE_FIRST * SECTOR, &volume);
        assert_eq!(spare_file(&disk, "home/essai.txt").unwrap(), b"bonjour\n");
        assert!(spare_file(&disk, "home/absent.txt").is_err());
        // Une partition qui ne porte pas de volume est refusée.
        let blank = gpt_disk(SECTORS, &parts());
        assert!(spare_file(&blank, "home/essai.txt").is_err());
    }

    #[test]
    fn the_partitions_fit_between_the_two_tables() {
        let first_usable = 2 + ENTRY_SECTORS;
        let last_usable = SECTORS - 2 - ENTRY_SECTORS;
        assert!(EXT4_FIRST >= first_usable);
        assert!(SPARE_FIRST + SPARE_SECTORS - 1 <= last_usable);
        assert!(
            ROOT.windows(2)
                .all(|w| w[0].0.as_bytes() < w[1].0.as_bytes())
        );
    }
}
