//! Ce que le service `materiel` dit au bureau pour l'application
//! « Matériel » : les disques et le micrologiciel (0.48.1).
//!
//! Le bureau ne tient ni le point d'appel d'un disque (lire tout le disque)
//! ni la copie des tables SMBIOS (numéros de série, identifiants de la
//! machine). `materiel` les tient pour lui et n'en rend que des lignes
//! montrables :
//!
//! - les disques, par la demande d'inventaire que le relais de lecture
//!   seule de Quartz transmet au pilote NVMe (`quartz_wire::inventory`,
//!   modèle et taille, jamais le numéro de série) ; `materiel` ne lui
//!   demande aucun bloc ;
//! - le fabricant et la version du micrologiciel ([`firmware`], structure
//!   SMBIOS de type 0), rien d'autre des tables.
//!
//! | Demande ([`LABEL`]) | Réponse |
//! |---|---|
//! | un octet : le rang d'une ligne, de 0 | numéro de section, libellé, tabulation, valeur ; vide après la dernière ligne ou pour toute autre demande |
//!
//! La ligne 0 relit les disques. Chaque côté borne et vérifie ce qu'il
//! reçoit.

use alloc::string::String;
use alloc::vec::Vec;

use jaspe_bureau::Section;
use quartz_wire::inventory::{self, Link};

use crate::inventory::NONE;
use crate::octets::Wire;

/// Étiquette des messages du service `materiel` : « SM », version 1.
pub const LABEL: u32 = 0x534D_0001;
/// Ce que `materiel` attend le relais du disque, au plus, pour toute une
/// lecture (ns) : un relais muet ou lent ne fige pas le bureau.
pub const DISK_DEADLINE_NS: u64 = 1_000_000_000;
/// Lignes servies, au plus.
pub const LINES: u8 = 16;
/// Disques décrits, au plus.
const DISKS: usize = 8;
/// Caractères gardés d'une chaîne SMBIOS.
const TEXT: usize = 64;

/// Signature, en-tête et place de la table dans la copie que Basalte remet
/// (`basalte_acpi::smbios` : `COPY_MAGIC`, longueur de la table à l'octet
/// 8, table après l'en-tête et le point d'entrée).
const COPY_MAGIC: &[u8] = b"SMB1";
const COPY_LENGTH: usize = 8;
const COPY_TABLE: usize = 64;

/// Une ligne servie.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    /// Sa section : [`Section::Storage`] ou [`Section::Firmware`].
    pub section: Section,
    /// Son libellé.
    pub label: String,
    /// Sa valeur.
    pub value: String,
}

/// Fabricant et version du micrologiciel.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Firmware {
    /// Le fabricant ; vide s'il n'est pas dit.
    pub vendor: String,
    /// La version ; vide si elle n'est pas dite.
    pub version: String,
}

/// Longueur, au moins, d'une structure de type 0 (norme SMBIOS 2.0).
const BIOS_LEN: usize = 0x12;

/// Lit la copie SMBIOS de Basalte et n'en rend que le fabricant et la
/// version du micrologiciel (première structure de type 0). Une copie ou
/// une structure malformée avant elle : `None`. Les autres structures sont
/// sautées sans qu'aucun de leurs octets ne sorte d'ici.
#[must_use]
pub fn firmware(copy: &[u8]) -> Option<Firmware> {
    if !copy.starts_with(COPY_MAGIC) {
        return None;
    }
    let length = copy.get(COPY_LENGTH..COPY_LENGTH + 4)?.try_into().ok()?;
    let length = usize::try_from(u32::from_le_bytes(length)).ok()?;
    let mut table = copy.get(COPY_TABLE..)?.get(..length)?;
    loop {
        let [kind, len, ..] = *table else {
            return None;
        };
        let (formatted, rest) = table.split_at_checked(usize::from(len))?;
        if formatted.len() < 4 {
            return None;
        }
        // La zone des chaînes finit par deux octets nuls.
        let end = rest.windows(2).position(|two| two == [0, 0])?;
        if kind == 0 {
            // Plus courte que la norme : une lecture décalée, dont les
            // chaînes pourraient être un numéro de série.
            if formatted.len() < BIOS_LEN {
                return None;
            }
            let strings = rest.get(..end)?;
            let firmware = Firmware {
                vendor: string(strings, *formatted.get(4)?),
                version: string(strings, *formatted.get(5)?),
            };
            let said = !firmware.vendor.is_empty() || !firmware.version.is_empty();
            return said.then_some(firmware);
        }
        // Type 127 : fin de la table.
        if kind == 127 {
            return None;
        }
        table = rest.get(end + 2..)?;
    }
}

/// La chaîne numéro `index` (à partir de 1 ; 0 : aucune), en ASCII
/// imprimable, [`TEXT`] caractères au plus.
fn string(strings: &[u8], index: u8) -> String {
    let Some(rank) = usize::from(index).checked_sub(1) else {
        return String::new();
    };
    let bytes = strings.split(|b| *b == 0).nth(rank).unwrap_or_default();
    bytes
        .trim_ascii()
        .iter()
        .take(TEXT)
        .map(|b| {
            if matches!(b, 0x20..=0x7E) {
                char::from(*b)
            } else {
                '?'
            }
        })
        .collect()
}

/// Les lignes à servir : les disques que `disk` décrit, puis le
/// micrologiciel. Un relais qui ne répond pas ne retire que les disques ;
/// au premier appel sans réponse, on ne lui demande plus rien.
pub fn lines<L: Link>(disk: &mut L, firmware: Option<&Firmware>) -> Vec<Line> {
    let mut out = Vec::new();
    let count = inventory::count(disk);
    let mut answered = count.is_ok();
    for index in 0..count.unwrap_or(0).min(DISKS) {
        match inventory::line(disk, index) {
            Ok(line) if line.section == inventory::Section::Storage => out.push(Line {
                section: Section::Storage,
                label: String::from(line.label()),
                value: String::from(line.value()),
            }),
            Err(inventory::Error::Link(_)) => {
                answered = false;
                break;
            }
            Ok(_) | Err(_) => {}
        }
    }
    // Un relais présent sans disque le dit ; muet, il ne prouve rien.
    if answered && out.is_empty() {
        out.push(Line {
            section: Section::Storage,
            label: String::new(),
            value: String::from(NONE),
        });
    }
    if let Some(firmware) = firmware {
        for (label, value) in [("vendor", &firmware.vendor), ("version", &firmware.version)] {
            if !value.is_empty() {
                out.push(Line {
                    section: Section::Firmware,
                    label: String::from(label),
                    value: value.clone(),
                });
            }
        }
    }
    out
}

/// Sert `request` ; `held` garde les lignes d'une demande à l'autre, et la
/// demande de la ligne 0 les refait par `read`.
pub fn serve(request: &[u8], held: &mut Vec<Line>, read: impl FnOnce() -> Vec<Line>) -> Vec<u8> {
    let [rank] = *request else {
        return Vec::new();
    };
    if rank == 0 {
        *held = read();
    }
    held.get(usize::from(rank))
        .filter(|_| rank < LINES)
        .map_or_else(Vec::new, |line| {
            let mut out = Vec::new();
            out.push(line.section.number());
            out.extend_from_slice(line.label.as_bytes());
            out.push(b'\t');
            out.extend_from_slice(line.value.as_bytes());
            out
        })
}

/// Une réponse de `materiel` : une ligne de disque ou de micrologiciel, en
/// ASCII imprimable ; `None` pour tout le reste.
fn decode(reply: &[u8]) -> Option<(Section, &str, &str)> {
    let (number, text) = reply.split_first()?;
    let section = Section::from_number(*number)
        .filter(|s| matches!(s, Section::Storage | Section::Firmware))?;
    let (label, value) = core::str::from_utf8(text).ok()?.split_once('\t')?;
    let printable = |text: &str| text.bytes().all(|b| matches!(b, 0x20..=0x7E));
    (printable(label) && printable(value)).then_some((section, label, value))
}

/// Côté bureau : appelle `line` pour chaque ligne servie, [`LINES`] au
/// plus ; un service absent n'en donne aucune.
pub fn read<W: Wire>(wire: &mut W, line: &mut dyn FnMut(Section, &str, &str)) {
    let mut reply = Vec::new();
    for rank in 0..LINES {
        if wire.exchange(LABEL, &[rank], &mut reply).is_err() || reply.is_empty() {
            return;
        }
        if let Some((section, label, value)) = decode(&reply) {
            line(section, label, value);
        }
    }
}

#[cfg(test)]
mod tests {
    extern crate std;

    use super::*;
    use crate::octets::Unanswered;
    use alloc::vec;
    use quartz_wire::inventory::Catalog;
    use quartz_wire::{Call, Words};

    /// Un numéro de série et un nom de produit que rien ne doit rendre.
    const SERIAL: &str = "SN-0123456789";
    const PRODUCT: &str = "Produit-secret";

    fn structure(kind: u8, body: &[u8], strings: &[&str]) -> Vec<u8> {
        let mut out = vec![kind, u8::try_from(4 + body.len()).unwrap(), 0, 0];
        out.extend_from_slice(body);
        for text in strings {
            out.extend_from_slice(text.as_bytes());
            out.push(0);
        }
        if strings.is_empty() {
            out.push(0);
        }
        out.push(0);
        out
    }

    /// Le corps d'une structure de type 0 de 18 octets, la plus courte de
    /// la norme : fabricant et version à ces numéros de chaîne.
    fn bios(vendor: u8, version: u8) -> [u8; 14] {
        let mut body = [0; 14];
        body[0] = vendor;
        body[1] = version;
        body
    }

    fn copy(table: &[u8]) -> Vec<u8> {
        let mut out = vec![0; COPY_TABLE];
        out[..4].copy_from_slice(COPY_MAGIC);
        out[8..12].copy_from_slice(&u32::try_from(table.len()).unwrap().to_le_bytes());
        out.extend_from_slice(table);
        // La mémoire remise finit à une page : des zéros après la table.
        out.extend_from_slice(&[0; 100]);
        out
    }

    fn machine() -> Vec<u8> {
        let mut table = structure(1, &[1, 2, 3, 4], &["Marque", PRODUCT, "1.0", SERIAL]);
        table.extend(structure(
            0,
            &bios(1, 2),
            &["Un Fabricant", " V1.23 ", "01/02/2026"],
        ));
        table.extend(structure(127, &[], &[]));
        table
    }

    #[test]
    fn only_the_vendor_and_the_version_of_the_firmware_are_read() {
        let found = firmware(&copy(&machine())).unwrap();
        assert_eq!(found.vendor, "Un Fabricant");
        assert_eq!(found.version, "V1.23");
        let shown = std::format!("{found:?}");
        assert!(!shown.contains(SERIAL) && !shown.contains(PRODUCT));
        assert!(!shown.contains("2026"), "la date n'est pas demandée");
    }

    #[test]
    fn a_hostile_or_missing_table_gives_nothing() {
        assert_eq!(firmware(&[]), None);
        assert_eq!(firmware(&[0; 200]), None, "pas de signature");
        let whole = copy(&machine());
        // Coupée n'importe où : jamais de panique, et rien avant que la
        // structure de type 0 ne soit entière.
        for len in 0..whole.len() {
            let _ = firmware(&whole[..len]);
        }
        // Une longueur au-delà de la copie, une structure trop courte, sans
        // fin de chaînes, sans type 0, sans fin.
        let mut long = whole.clone();
        long[8..12].copy_from_slice(&u32::MAX.to_le_bytes());
        assert_eq!(firmware(&long), None);
        assert_eq!(firmware(&copy(&[0, 0, 0, 0, 0, 0])), None);
        assert_eq!(firmware(&copy(&[0, 3, 0, 0, 0, 0])), None);
        assert_eq!(firmware(&copy(&[0, 6, 0, 0, 1, 1, b'a', b'b'])), None);
        assert_eq!(firmware(&copy(&structure(127, &[], &[]))), None);
        assert_eq!(firmware(&copy(&structure(2, &[1], &["x"]))), None);
        // Type 0 plus court que la norme ne le permet (18 octets) : pas un
        // type 0, mais une lecture décalée.
        let body = bios(1, 1);
        for len in 0..body.len() {
            let short = structure(0, &body[..len], &["SN-0123456789"]);
            assert_eq!(firmware(&copy(&short)), None, "{len}");
        }
        assert!(firmware(&copy(&structure(0, &body, &["x"]))).is_some());
        // Une chaîne vide au milieu de celles du type 1 décale la suite :
        // ce qui la suit ressemble à un type 0 qui nommerait le numéro de
        // série.
        let mut shifted = structure(1, &[1, 2, 3, 4], &["Marque"]);
        shifted.extend([0, 6, 0, 0, 1, 1]);
        shifted.extend(b"SN-0123456789\0\0");
        assert_eq!(firmware(&copy(&shifted)), None);
        // Rien après la fin annoncée de la table.
        let mut table = structure(127, &[], &[]);
        table.extend(machine());
        assert_eq!(firmware(&copy(&table)), None);
    }

    #[test]
    fn firmware_strings_are_bounded_and_printable() {
        let long = "x".repeat(300);
        let found = firmware(&copy(&structure(0, &bios(2, 1), &["a\x1b[2J\té", &long]))).unwrap();
        assert_eq!(found.vendor.len(), TEXT);
        assert_eq!(found.version, "a?[2J???");
        // Un numéro sans chaîne : vide ; les deux vides : rien.
        let found = firmware(&copy(&structure(0, &bios(1, 9), &["Seul"]))).unwrap();
        assert_eq!(
            (found.vendor.as_str(), found.version.as_str()),
            ("Seul", "")
        );
        assert_eq!(firmware(&copy(&structure(0, &bios(0, 0), &["Seul"]))), None);
    }

    /// Le relais du disque ; `None` : muet. Compte les appels.
    struct Relay(Option<Catalog>, usize);

    impl Link for Relay {
        type Error = ();

        fn call(&mut self, label: u32, words: Words) -> Result<Words, ()> {
            self.1 += 1;
            Ok(self.0.as_ref().ok_or(())?.serve(&Call {
                caller: 1,
                label,
                bytes: 0,
                handles: 0,
                words,
            }))
        }
    }

    fn disk() -> Relay {
        let mut catalog = Catalog::new();
        assert!(catalog.push(
            inventory::Section::Storage,
            b"00:04.0",
            b"QEMU NVMe Ctrl, 64 MiB, driver quartz-nvmed"
        ));
        // Une ligne d'une autre section n'est pas celle d'un disque.
        assert!(catalog.push(inventory::Section::Memory, b"total", b"1 MiB"));
        Relay(Some(catalog), 0)
    }

    fn sample() -> Firmware {
        Firmware {
            vendor: String::from("Un Fabricant"),
            version: String::from("V1.23"),
        }
    }

    /// Un relais présent qui n'a trouvé aucun disque le dit ; un relais muet
    /// ne dit rien (« Non disponible » à l'écran).
    #[test]
    fn no_disk_is_said_and_a_silent_relay_says_nothing() {
        let none = lines(&mut Relay(Some(Catalog::new()), 0), None);
        assert_eq!(none.len(), 1);
        assert_eq!(
            (
                none[0].section,
                none[0].label.as_str(),
                none[0].value.as_str()
            ),
            (Section::Storage, "", "aucun")
        );
        assert!(lines(&mut Relay(None, 0), None).is_empty());
        assert!(lines(&mut disk(), None).iter().all(|l| l.value != "aucun"));
    }

    /// Le service, dans le processus de l'essai.
    struct Service {
        disk: Relay,
        held: Vec<Line>,
    }

    impl Wire for Service {
        fn exchange(
            &mut self,
            label: u32,
            request: &[u8],
            reply: &mut Vec<u8>,
        ) -> Result<(), Unanswered> {
            assert_eq!(label, LABEL);
            let disk = &mut self.disk;
            *reply = serve(request, &mut self.held, || lines(disk, Some(&sample())));
            assert!(reply.len() <= 256, "une ligne tient dans un message");
            Ok(())
        }
    }

    fn shown(wire: &mut impl Wire) -> Vec<(Section, String, String)> {
        let mut out = Vec::new();
        read(wire, &mut |section, label, value| {
            out.push((section, String::from(label), String::from(value)));
        });
        out
    }

    #[test]
    fn the_desktop_reads_the_disks_then_the_firmware() {
        let mut service = Service {
            disk: disk(),
            held: Vec::new(),
        };
        let line =
            |section, label: &str, value: &str| (section, String::from(label), String::from(value));
        let expected = [
            line(
                Section::Storage,
                "00:04.0",
                "QEMU NVMe Ctrl, 64 MiB, driver quartz-nvmed",
            ),
            line(Section::Firmware, "vendor", "Un Fabricant"),
            line(Section::Firmware, "version", "V1.23"),
        ];
        assert_eq!(shown(&mut service), expected);
        // Un disque parti entre deux ouvertures n'est plus montré : aucun.
        service.disk = Relay(Some(Catalog::new()), 0);
        let mut none = expected.clone();
        none[0] = line(Section::Storage, "", NONE);
        assert_eq!(shown(&mut service), none);
        // Un relais muet : un seul appel, le micrologiciel reste.
        service.disk = Relay(None, 0);
        assert_eq!(shown(&mut service), expected[1..]);
        assert_eq!(service.disk.1, 1);
    }

    #[test]
    fn anything_but_a_rank_gets_an_empty_answer() {
        let mut held = Vec::new();
        let none = |request: &[u8], held: &mut Vec<Line>| {
            serve(request, held, || lines(&mut disk(), Some(&sample())))
        };
        assert!(none(&[], &mut held).is_empty());
        assert!(none(&[0, 0], &mut held).is_empty());
        assert!(none(&[1], &mut held).is_empty(), "rien avant la ligne 0");
        assert!(!none(&[0], &mut held).is_empty());
        assert!(none(&[3], &mut held).is_empty());
        assert!(none(&[255], &mut held).is_empty());
    }

    /// Un service hostile : la même réponse à toute demande.
    struct Hostile(Vec<u8>, usize);

    impl Wire for Hostile {
        fn exchange(&mut self, _: u32, _: &[u8], reply: &mut Vec<u8>) -> Result<(), Unanswered> {
            self.1 += 1;
            reply.clone_from(&self.0);
            Ok(())
        }
    }

    #[test]
    fn the_desktop_keeps_only_well_formed_lines_and_stops() {
        for refused in [
            &b"\x07sans tabulation"[..],
            b"\x01vendor\tpas sa section",
            b"\x00a\tb",
            b"\x07a\tb\x1b[2J",
            b"\x07\xff\tb",
        ] {
            let mut hostile = Hostile(refused.to_vec(), 0);
            assert_eq!(shown(&mut hostile), [], "{refused:?}");
            assert_eq!(hostile.1, usize::from(LINES), "borné");
        }
    }
}
