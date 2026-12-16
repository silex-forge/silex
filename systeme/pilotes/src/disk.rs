//! La racine d'un volume servi par le protocole des fichiers d'Ardoise
//! (`SFS1`), écrite au journal : ce que le service `racine` montre du
//! volume ext4 que sert `ext4d` depuis le disque, en lecture seule.
//!
//! Rien n'est écrit sur le volume : on n'ouvre que la racine, en dossier,
//! et on la parcourt.

use ardoise_proto::{Client, Error, Kind, Link, NAME_MAX, OpenFlags};

/// Longueur d'une ligne composée ici : un nom de 255 octets et son genre.
pub const LINE_MAX: usize = 300;

/// Entrées parcourues au plus : une racine plus grande n'est pas comptée
/// jusqu'au bout.
pub const WALKED_MAX: u64 = 4096;

/// Le genre d'une entrée, tel qu'il est écrit.
const fn kind_text(kind: Kind) -> &'static [u8] {
    match kind {
        Kind::File => b" file",
        Kind::Directory => b" directory",
        Kind::Link => b" link",
        Kind::Other => b" other",
    }
}

/// Une ligne en cours de composition, bornée à [`LINE_MAX`] octets.
struct Line {
    bytes: [u8; LINE_MAX],
    len: usize,
}

impl Line {
    const fn new() -> Self {
        Self {
            bytes: [0; LINE_MAX],
            len: 0,
        }
    }

    /// Ajoute `text` ; un octet de contrôle devient `?` : un nom venu du
    /// disque ne coupe pas le journal.
    fn text(&mut self, text: &[u8]) -> &mut Self {
        for &byte in text {
            if let Some(slot) = self.bytes.get_mut(self.len) {
                *slot = if byte < 0x20 || byte == 0x7F {
                    b'?'
                } else {
                    byte
                };
                self.len += 1;
            }
        }
        self
    }

    fn decimal(&mut self, mut value: u64) -> &mut Self {
        let mut digits = [0u8; 20];
        let mut at = digits.len();
        loop {
            at -= 1;
            if let Some(slot) = digits.get_mut(at) {
                *slot = b'0' + (value % 10) as u8;
            }
            value /= 10;
            if value == 0 || at == 0 {
                break;
            }
        }
        self.text(digits.get(at..).unwrap_or_default())
    }

    fn as_bytes(&self) -> &[u8] {
        self.bytes.get(..self.len).unwrap_or_default()
    }
}

/// Parcourt la racine du volume : écrit par `say` une ligne
/// `entry <nom> <genre>` pour chacune des `shown` premières entrées (dans
/// l'ordre des octets du nom), puis `root: <n> entries, <m> shown`.
/// Rend le nombre d'entrées comptées (au plus [`WALKED_MAX`]).
///
/// # Errors
/// Ce que le service répond, ou le transport : la ligne de fin n'est pas
/// écrite.
pub fn list_root<L: Link>(
    client: &mut Client<L>,
    shown: u64,
    say: &mut dyn FnMut(&[u8]),
) -> Result<u64, Error<L::Error>> {
    let root = client.open(b"", OpenFlags::DIRECTORY)?.handle;
    let mut name = [0u8; NAME_MAX];
    let mut after = [0u8; NAME_MAX];
    let mut after_len = 0;
    let mut count = 0u64;
    let walked = loop {
        if count >= WALKED_MAX {
            break Ok(());
        }
        let previous = after.get(..after_len).unwrap_or_default();
        let entry = match client.next_entry(root, previous, &mut name) {
            Ok(Some(entry)) => entry,
            Ok(None) => break Ok(()),
            Err(e) => break Err(e),
        };
        let found = name.get(..entry.len).unwrap_or_default();
        if count < shown {
            say(Line::new()
                .text(b"entry ")
                .text(found)
                .text(kind_text(entry.meta.kind))
                .as_bytes());
        }
        after = name;
        after_len = entry.len;
        count += 1;
    };
    // Le dossier est fermé même après un refus en route.
    let closed = client.close(root);
    walked?;
    closed?;
    say(Line::new()
        .text(b"root: ")
        .decimal(count)
        .text(if count >= WALKED_MAX {
            b" entries or more, ".as_slice()
        } else {
            b" entries, ".as_slice()
        })
        .decimal(count.min(shown))
        .text(b" shown")
        .as_bytes());
    Ok(count)
}

#[cfg(test)]
mod tests {
    extern crate alloc;
    extern crate std;
    use alloc::format;
    use alloc::string::String;
    use alloc::vec::Vec;

    use ardoise_core::{BuildOptions, Dir, Entry, FsWriter, MemDevice, WriteOptions, build};
    use ardoise_proto::{DATA_MAX, Status, Words};
    use ardoise_serve::{ArdoiseVolume, Server};

    use super::*;

    /// Le vrai serveur d'Ardoise, dans le processus de l'essai, qui donne
    /// tout le volume en lecture seule comme `ext4d` ; `down` coupe le lien
    /// après tant d'appels.
    struct Loop {
        server: Server<ArdoiseVolume<MemDevice>>,
        calls: u32,
        down_after: u32,
    }

    impl Link for Loop {
        type Error = ();

        fn call(
            &mut self,
            words: Words,
            data: &[u8],
            reply: &mut [u8; DATA_MAX],
        ) -> Result<(Words, usize), ()> {
            if self.calls >= self.down_after {
                return Err(());
            }
            self.calls += 1;
            Ok(self.server.serve(1, words, data, 1_000, reply))
        }
    }

    /// Un volume dont la racine porte `names` (des dossiers vides) et un
    /// fichier `lisezmoi.txt`.
    fn volume(names: &[&str], down_after: u32) -> Client<Loop> {
        let mut root = Dir::new();
        for name in names {
            root.entries
                .insert(name.as_bytes().to_vec(), Entry::Dir(Dir::new()));
        }
        root.entries
            .insert(b"lisezmoi.txt".to_vec(), Entry::File(b"bonjour".to_vec()));
        let mut device = MemDevice::new(1024);
        let options = BuildOptions {
            total_blocks: 1024,
            uuid: [7; 16],
            time: 1,
            reserved_blocks: None,
        };
        build(&mut device, &root, &options).unwrap();
        let writer = FsWriter::mount(device, WriteOptions::default()).unwrap();
        let mut server = Server::new(ArdoiseVolume::new(writer));
        server.grant_others(b"", false).unwrap();
        Client::new(Loop {
            server,
            calls: 0,
            down_after,
        })
    }

    fn lines(client: &mut Client<Loop>, shown: u64) -> (Result<u64, Error<()>>, Vec<String>) {
        let mut said = Vec::new();
        let result = list_root(client, shown, &mut |line| {
            said.push(String::from_utf8_lossy(line).into_owned());
        });
        (result, said)
    }

    #[test]
    fn the_root_is_listed_with_kinds_then_counted() {
        let mut client = volume(&["home", "etc"], u32::MAX);
        let (result, said) = lines(&mut client, 16);
        assert_eq!(result, Ok(3));
        assert_eq!(
            said,
            [
                "entry etc directory",
                "entry home directory",
                "entry lisezmoi.txt file",
                "root: 3 entries, 3 shown",
            ]
        );
    }

    #[test]
    fn only_the_first_names_are_shown_but_all_are_counted() {
        let names: Vec<String> = (0..20).map(|i| format!("d{i:02}")).collect();
        let names: Vec<&str> = names.iter().map(String::as_str).collect();
        let mut client = volume(&names, u32::MAX);
        let (result, said) = lines(&mut client, 2);
        assert_eq!(result, Ok(21));
        assert_eq!(
            said,
            [
                "entry d00 directory",
                "entry d01 directory",
                "root: 21 entries, 2 shown",
            ]
        );
    }

    #[test]
    fn a_control_byte_in_a_name_does_not_cut_the_log() {
        let mut client = volume(&["a\nb\u{7f}"], u32::MAX);
        let (_, said) = lines(&mut client, 16);
        assert_eq!(
            said.first().map(String::as_str),
            Some("entry a?b? directory")
        );
    }

    #[test]
    fn a_service_gone_mid_listing_gives_no_count() {
        // Ouverture et deux entrées, puis le lien tombe.
        let mut client = volume(&["home", "etc"], 3);
        let (result, said) = lines(&mut client, 16);
        assert_eq!(result, Err(Error::Link(())));
        assert_eq!(said, ["entry etc directory", "entry home directory"]);
    }

    #[test]
    fn nothing_on_the_volume_is_written_by_a_listing() {
        let mut client = volume(&["home"], u32::MAX);
        lines(&mut client, 16).0.unwrap();
        // Le droit est en lecture : une création serait refusée.
        let created = client.open(b"neuf", OpenFlags::CREATE.union(OpenFlags::WRITE));
        assert!(matches!(
            created,
            Err(Error::Refused(Status::Denied | Status::ReadOnly))
        ));
    }
}
