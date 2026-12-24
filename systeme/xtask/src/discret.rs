//! Ce que le journal d'un scénario ne doit pas dire, quel que soit le
//! service qui l'écrit : le noyau, le chargeur, les pilotes de Quartz,
//! Ardoise ou l'assemblage. « Terminal » montre ce journal et le chargeur
//! le garde d'un démarrage à l'autre.
//!
//! Joué après chaque démarrage de chaque scénario. Le micrologiciel de
//! QEMU écrit sur le même port série, avant Silex, les numéros de série
//! des disques d'essai (lignes `BdsDxe: `) : elles seules sont mises à part.
//!
//! Limite : un nom de réseau inconnu n'est vu que s'il suit un mot de
//! réseau et un guillemet, ou `ssid`. Sans carte Wi-Fi sous QEMU, aucune
//! ligne de balayage n'est jugée ici.

use std::io;

use crate::disque;
use crate::qemu::{DISK_SERIAL, MACHINE_SERIAL};

/// Ligne du micrologiciel de QEMU, pas du journal de Silex.
const FIRMWARE_LINE: &str = "BdsDxe: ";
/// Ligne que tout démarrage de Silex écrit.
const SILEX_LINE: &str = "init: ";
/// Après l'un de ces mots, un guillemet ouvre un nom de réseau.
const NETWORK_WORDS: [&str; 6] = ["network", "wifi", "wi-fi", "reseau", "réseau", "bss"];
const QUOTES: [char; 4] = ['"', '«', '“', '`'];
/// Sorties `Debug` d'une valeur qui porte un nom, une adresse ou un secret.
const DEBUG: [&str; 4] = ["Ssid(", "MacAddress(", "Passphrase(", " { "];
/// Numéro de série annoncé.
const SERIAL_WORDS: [&str; 4] = ["serial", "s/n", "numéro de série", "numero de serie"];

/// Le nom et la phrase du réseau d'essai enregistré sur le volume.
pub fn test_network() -> (&'static str, &'static str) {
    let text = std::str::from_utf8(disque::LEGACY_RESEAU).unwrap_or_default();
    let value = |key: &str| {
        text.lines()
            .find_map(|line| line.strip_prefix(key))
            .unwrap_or_default()
    };
    (value("ssid="), value("psk="))
}

/// Le journal `log` ne dit rien de privé. L'erreur donne la ligne et ce
/// qu'elle porte ; un journal absent, vide ou sans une ligne d'`init` est
/// une erreur : rien n'y serait jugé.
pub fn journal(log: &str) -> io::Result<()> {
    if !log.contains(SILEX_LINE) {
        return Err(io::Error::other(
            "journal absent, vide ou sans ligne de Silex : rien à juger",
        ));
    }
    for line in log.lines().filter(|line| !line.contains(FIRMWARE_LINE)) {
        if let Some(what) = private(line) {
            return Err(io::Error::other(format!(
                "le journal dit ce qu'il doit taire ({what}) : « {} »",
                line.trim()
            )));
        }
    }
    Ok(())
}

/// Ce que `line` porte de privé.
fn private(line: &str) -> Option<&'static str> {
    let lower = line.to_lowercase();
    let (ssid, psk) = test_network();
    let known = |name: &str| {
        let hex: String = name.bytes().map(|b| format!("{b:02x}")).collect();
        let list = format!("{:?}", name.as_bytes());
        lower.contains(&name.to_lowercase()) || lower.contains(&hex) || line.contains(&list)
    };
    let has = |words: &[&str]| words.iter().any(|word| lower.contains(word));
    if known(ssid) || ssid_named(&lower) || quoted_network(&lower) {
        Some("nom de réseau")
    } else if known(psk) {
        Some("phrase secrète")
    } else if separated_address(line) || glued_address(line) || listed_address(line) {
        Some("adresse matérielle entière")
    } else if DEBUG.iter().any(|debug| line.contains(debug)) {
        Some("sortie Debug")
    } else if known(DISK_SERIAL) || known(MACHINE_SERIAL) || has(&SERIAL_WORDS) {
        Some("numéro de série")
    } else {
        None
    }
}

/// `ssid` suivi d'autre chose que sa longueur (`SSID 8 bytes`) ou, pour un
/// `bssid`, qu'une adresse masquée (`BSSID aa:bb:cc:xx:xx:xx`).
fn ssid_named(lower: &str) -> bool {
    lower.match_indices("ssid").any(|(at, word)| {
        let rest = &lower[at + word.len()..];
        let value = rest.strip_prefix(' ').unwrap_or_default();
        let digits = value.bytes().take_while(u8::is_ascii_digit).count();
        let length = digits > 0 && value[digits..].starts_with(" bytes");
        let masked = lower[..at].ends_with('b')
            && value.len() >= 17
            && value.as_bytes()[..9].iter().enumerate().all(|(i, b)| {
                if i % 3 == 2 {
                    *b == b':'
                } else {
                    b.is_ascii_hexdigit()
                }
            })
            && value[9..].starts_with("xx:xx:xx");
        !length && !masked
    })
}

/// Un guillemet après un mot de réseau.
fn quoted_network(lower: &str) -> bool {
    NETWORK_WORDS
        .iter()
        .filter_map(|word| lower.split_once(word))
        .any(|(_, rest)| rest.contains(QUOTES))
}

/// Six octets hexadécimaux séparés par des deux-points ou des tirets.
fn separated_address(text: &str) -> bool {
    text.as_bytes().windows(17).any(|w| {
        w.iter().enumerate().all(|(i, b)| {
            if i % 3 == 2 {
                matches!(b, b':' | b'-')
            } else {
                b.is_ascii_hexdigit()
            }
        })
    })
}

/// Douze chiffres hexadécimaux collés, ni plus ni moins. Mis à part : une
/// adresse de mémoire (`0x…`) et une durée (`… ns`, chiffres seuls).
fn glued_address(text: &str) -> bool {
    let bytes = text.as_bytes();
    let mut at = 0;
    while at < bytes.len() {
        let run = bytes[at..]
            .iter()
            .take_while(|b| b.is_ascii_hexdigit())
            .count();
        let (digits, rest) = bytes[at..].split_at(run);
        let memory = bytes[..at].ends_with(b"0x");
        let duration = digits.iter().all(u8::is_ascii_digit) && rest.starts_with(b" ns");
        if run == 12 && !memory && !duration {
            return true;
        }
        at += run.max(1);
    }
    false
}

/// Six octets en liste (`[2, 170, 187, 204, 221, 238]`).
fn listed_address(text: &str) -> bool {
    text.split('[').skip(1).any(|rest| {
        rest.split_once(']').is_some_and(|(list, _)| {
            let bytes: Vec<_> = list.split(',').map(|n| n.trim().parse::<u8>()).collect();
            bytes.len() == 6 && bytes.iter().all(Result::is_ok)
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Ce que le contrôle du journal refuse, quel que soit le service qui
    /// l'écrit : noms de réseau, phrases, adresses entières sous toute
    /// forme, numéros de série, valeurs en `Debug`.
    #[test]
    fn a_private_journal_line_is_refused_whoever_writes_it() {
        let (ssid, psk) = test_network();
        assert!(ssid.len() > 12 && psk.len() > 12, "trop courts pour juger");
        let hex: String = ssid.bytes().map(|b| format!("{b:02x}")).collect();
        let mut passed = Vec::new();
        for said in [
            format!("saved wifi network {ssid}"),
            format!("read {psk}"),
            format!("name {hex}"),
            format!("name {:?}", ssid.as_bytes()),
            // Un nom que le scénario ne connaît pas.
            "network \"Voisin\" channel 6".to_string(),
            "réseau « Voisin » vu".to_string(),
            "wifi `Voisin` joined".to_string(),
            "ssid=Voisin".to_string(),
            "ssid Voisin".to_string(),
            "SSID: 8 bytes, Voisin".to_string(),
            "Ssid(\"Voisin\")".to_string(),
            "PassphraseRequired(PassphraseRequest { reason: Missing })".to_string(),
            // Une adresse entière.
            "address 52:54:00:12:34:56, link up".to_string(),
            "address 02:AA:BB:CC:DD:EE".to_string(),
            "address 02-aa-bb-cc-dd-ee".to_string(),
            "address 02aabbccddee".to_string(),
            "address 525400123456, link up".to_string(),
            "BSSID 02:aa:bb:cc:dd:ee".to_string(),
            "BSSID 02aabbccddee".to_string(),
            "MacAddress([2, 170, 187, 204, 221, 238])".to_string(),
            "address [2, 170, 187, 204, 221, 238]".to_string(),
            // Un numéro de série.
            format!("disk QEMU NVMe Ctrl {}", DISK_SERIAL),
            format!("machine {}", MACHINE_SERIAL),
            "Serial Number: 1234".to_string(),
            "serial=1234".to_string(),
            "S/N 1234".to_string(),
            "numéro de série 1234".to_string(),
        ] {
            // Assemblage, Quartz, Ardoise, noyau.
            for who in ["reseau", "wifi", "nvme", "fs", "smbios"] {
                let log = format!("init: ready\r\n{who}: {said}\r\n");
                if journal(&log).is_ok() {
                    passed.push(format!("{who}: {said}"));
                }
            }
        }
        assert!(passed.is_empty(), "acceptées : {passed:#?}");
    }

    #[test]
    fn an_absent_or_empty_journal_is_a_failure() {
        for log in [
            "",
            "\r\n \r\n",
            "BdsDxe: loading Boot0002 \"UEFI QEMU HARDDISK\"\r\n",
        ] {
            assert!(journal(log).is_err(), "{log:?}");
        }
    }

    #[test]
    fn a_discreet_journal_is_accepted() {
        let log = format!(
            "BdsDxe: failed to load Boot0002 \"UEFI QEMU NVMe Ctrl {} 1\" from PciRoot(0x0)/NVMe(0x1,00-00-00-00-00-00-00-00): Not Found\r\n\
             init: ready\r\n\
             clock: readable without a system call at 0x7ffff7ff1000 (invariant TSC: no)\r\n\
             bureau: monitor cpu 1: bureau 123456789012 ns at 1000 ms\r\n\
             net: virtio-net at 00:02.0, address 52:54:00:xx:xx:xx, link up\r\n\
             wifi: network, channel 6, -50 dBm, rsn, SSID 8 bytes, BSSID 02:aa:bb:xx:xx:xx\r\n\
             reseau: network card 52:54:00:xx:xx:xx\r\n\
             reseau: network 1: name of 8 bytes, 02:aa:bb:xx:xx:xx, channel 6, -50 dBm, WPA2\r\n\
             reseau: AwaitingPassphrase\r\n\
             boot: revision 0123456789abcdef0123456789abcdef01234567\r\n",
            DISK_SERIAL
        );
        journal(&log).unwrap();
    }
}
