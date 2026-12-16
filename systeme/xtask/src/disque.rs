//! Le disque NVMe des scénarios : une table GPT écrite ici, une partition
//! « système de fichiers Linux » formatée ext4 par `mke2fs -d` dans le
//! fichier même (sans droits d'administrateur), et une partition de type
//! « volume Ardoise » nommée `silex-essai`, vierge — la forme du disque de
//! la machine de l'utilisateur.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use ardoise_disk::ARDOISE_VOLUME;
use ardoise_gpt::{LINUX_FILESYSTEM, SECTOR, crc32};

/// Taille du disque, en secteurs de 512 octets : 32 Mio.
pub const SECTORS: u64 = 65_536;
/// La partition ext4 : du secteur 2 048 (1 Mio), 24 Mio.
pub const EXT4_FIRST: u64 = 2048;
pub const EXT4_SECTORS: u64 = 49_152;
/// La partition `silex-essai`, vierge : 4 Mio, après la partition ext4.
const SPARE_FIRST: u64 = EXT4_FIRST + EXT4_SECTORS;
const SPARE_SECTORS: u64 = 8192;

/// Entrées de la table : 128 de 128 octets, 32 secteurs.
const ENTRIES: u64 = 128;
const ENTRY_BYTES: u64 = 128;
const ENTRY_SECTORS: u64 = ENTRIES * ENTRY_BYTES / SECTOR;

/// Identifiants fixes : deux fabrications donnent les mêmes octets.
const DISK_GUID: [u8; 16] = *b"SILEX-DISQUE-001";
const EXT4_GUID: [u8; 16] = *b"SILEX-PART-EXT4-";
const SPARE_GUID: [u8; 16] = *b"SILEX-PART-ESSAI";
const EXT4_UUID: &str = "5a5a5a5a-0000-4000-8000-0000000051e4";
const HASH_SEED: &str = "5a5a5a5a-0000-4000-8000-0000000051e5";
/// Date de fabrication du volume (2026-12-16), lue par `mke2fs`.
const FAKE_TIME: &str = "1797379200";

/// Ce que porte la racine du volume, dans l'ordre où `racine` l'écrit
/// (ordre des octets du nom) ; `lost+found` est fait par `mke2fs`.
pub const ROOT: [(&str, &str); 5] = [
    ("Documents", "directory"),
    ("Images", "directory"),
    ("bonjour.txt", "file"),
    ("lisezmoi.txt", "file"),
    ("lost+found", "directory"),
];

/// Une partition de la table.
struct Part {
    type_guid: [u8; 16],
    guid: [u8; 16],
    first: u64,
    sectors: u64,
    name: &'static str,
}

fn put(disk: &mut [u8], at: u64, bytes: &[u8]) {
    let at = usize::try_from(at).expect("décalage dans le disque");
    disk[at..at + bytes.len()].copy_from_slice(bytes);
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
    let mut disk = vec![0u8; usize::try_from(sectors * SECTOR).expect("taille du disque")];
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
    let mut entries = vec![0u8; usize::try_from(ENTRIES * ENTRY_BYTES).expect("entrées")];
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
            type_guid: LINUX_FILESYSTEM,
            guid: EXT4_GUID,
            first: EXT4_FIRST,
            sectors: EXT4_SECTORS,
            name: "systeme",
        },
        Part {
            type_guid: ARDOISE_VOLUME,
            guid: SPARE_GUID,
            first: SPARE_FIRST,
            sectors: SPARE_SECTORS,
            name: "silex-essai",
        },
    ]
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

/// Fabrique dans `dir` l'arbre de la racine puis `disque.img` ; rend son
/// chemin. Le volume est vérifié par `e2fsck`, sans rien y écrire.
pub fn make(dir: &Path) -> io::Result<PathBuf> {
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
    let image = dir.join("disque.img");
    fs::write(&image, gpt_disk(SECTORS, &parts()))?;
    let path = image.to_str().expect("chemin en UTF-8");
    let offset = EXT4_FIRST * SECTOR;
    let size = format!("{}k", EXT4_SECTORS * SECTOR / 1024);
    let options = format!("offset={offset},hash_seed={HASH_SEED}");
    run(
        "mke2fs",
        &[
            "-q",
            "-F",
            "-t",
            "ext4",
            "-b",
            "4096",
            "-L",
            "systeme",
            "-U",
            EXT4_UUID,
            "-E",
            &options,
            "-d",
            tree.to_str().expect("chemin en UTF-8"),
            path,
            &size,
        ],
    )?;
    run("e2fsck", &["-fn", &format!("{path}?offset={offset}")])?;
    let bytes = fs::metadata(&image)?.len();
    if bytes != SECTORS * SECTOR {
        return Err(io::Error::other(format!(
            "disque.img fait {bytes} octets au lieu de {}",
            SECTORS * SECTOR
        )));
    }
    Ok(image)
}

#[cfg(test)]
mod tests {
    use ardoise_core::MemDevice;

    use super::*;

    #[test]
    fn the_table_is_read_by_ardoise_with_the_linux_partition_first() {
        let disk = gpt_disk(SECTORS, &parts());
        let found = ardoise_gpt::read(&MemDevice::from_bytes(&disk)).unwrap();
        assert_eq!(found.len(), 2);
        assert_eq!(found[0].type_guid, LINUX_FILESYSTEM);
        assert_eq!(found[0].first_byte, EXT4_FIRST * SECTOR);
        assert_eq!(found[0].bytes, EXT4_SECTORS * SECTOR);
        assert_eq!(found[1].type_guid, ARDOISE_VOLUME);
        assert_eq!(found[1].first_byte, SPARE_FIRST * SECTOR);
        let name: String = char::decode_utf16(found[1].name.iter().copied().take(11))
            .map(|c| c.unwrap())
            .collect();
        assert_eq!(name, "silex-essai");
        // La copie de la fin (qu'Ardoise ne lit pas, d'autres outils si) :
        // en-tête scellé, qui se désigne lui-même et désigne le principal,
        // entrées identiques.
        let last = usize::try_from(SECTORS - 1).unwrap() * 512;
        let mut backup = disk[last..last + 92].to_vec();
        assert_eq!(&backup[..8], b"EFI PART");
        let sum = u32::from_le_bytes(backup[16..20].try_into().unwrap());
        backup[16..20].fill(0);
        assert_eq!(sum, crc32(&backup));
        assert_eq!(backup[24..32], (SECTORS - 1).to_le_bytes());
        assert_eq!(backup[32..40], 1u64.to_le_bytes());
        let at = usize::try_from(SECTORS - 1 - ENTRY_SECTORS).unwrap() * 512;
        assert_eq!(disk[at..at + 16384], disk[1024..1024 + 16384]);
    }

    #[test]
    fn the_disk_is_made_without_privileges_and_keeps_its_table() {
        let dir = crate::build::work_dir().join("test-disque");
        let image = make(&dir).unwrap();
        let disk = fs::read(&image).unwrap();
        // `mke2fs` a écrit dans la partition, pas dans la table.
        assert_eq!(disk[..2 * 512], gpt_disk(SECTORS, &parts())[..2 * 512]);
        assert_eq!(
            ardoise_gpt::read(&MemDevice::from_bytes(&disk))
                .unwrap()
                .len(),
            2
        );
        // Signature du superbloc ext4 (0xEF53), à 1 024 octets du début de
        // la partition ; la partition `silex-essai` reste vierge.
        let superblock = usize::try_from(EXT4_FIRST * SECTOR).unwrap() + 1024;
        assert_eq!(disk[superblock + 56..superblock + 58], [0x53, 0xEF]);
        let spare = usize::try_from(SPARE_FIRST * SECTOR).unwrap();
        let spare_end = usize::try_from((SPARE_FIRST + SPARE_SECTORS) * SECTOR).unwrap();
        assert!(disk[spare..spare_end].iter().all(|&b| b == 0));
        fs::remove_dir_all(&dir).unwrap();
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
