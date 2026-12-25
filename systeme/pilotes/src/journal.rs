//! Le journal du noyau relu pour « Terminal » (Jaspe 0.67.0, session du
//! journal) par la capacité `log-read` de Basalte (0.31.0, `log_read`).
//!
//! Chaque fenêtre tient son curseur (octets écrits depuis le démarrage) et
//! part du plus ancien gardé (le noyau garde 64 Kio). Rien n'attend : une
//! lecture rend ce qui est neuf, ou rien. Des octets recouverts avant
//! d'être lus sont dits à leur place (« … N octets perdus … »). Le texte
//! est assaini par Jaspe avant d'être montré.

use alloc::format;

use jaspe_bureau::terminal::Journal;

/// Octets d'une lecture du journal au plus (`log_read`).
pub const CHUNK: usize = 256;

/// Ce que rend une lecture du journal.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Chunk {
    /// Octets copiés (au plus [`CHUNK`]) ; 0 : rien de neuf.
    pub len: usize,
    /// Curseur de la lecture suivante.
    pub next: u64,
    /// Octets recouverts avant d'être lus, sautés.
    pub lost: u64,
}

/// La capacité `log-read` vue du lecteur.
pub trait LogRead {
    /// Relit le journal à partir de `cursor` : ses octets au début de
    /// `out` ; `None` si le noyau refuse (capacité absente).
    fn read(&mut self, cursor: u64, out: &mut [u8; CHUNK]) -> Option<Chunk>;
}

/// Un lecteur du journal du noyau, pour une fenêtre de « Terminal ».
pub struct KernelJournal<L> {
    log: L,
    cursor: u64,
    /// Le noyau a refusé : dit une fois, puis plus rien n'est demandé.
    refused: bool,
}

/// Ce que montre une fenêtre dont le noyau refuse la relecture.
pub const REFUSED: &str =
    "Relecture du journal refusée par le noyau (capacité log-read absente).\n";

impl<L: LogRead> KernelJournal<L> {
    /// Sur cette capacité, depuis le plus ancien octet gardé.
    pub const fn new(log: L) -> Self {
        Self {
            log,
            cursor: 0,
            refused: false,
        }
    }
}

impl<L: LogRead> Journal for KernelJournal<L> {
    fn read(&mut self, out: &mut [u8]) -> usize {
        let mut at = 0;
        let mut chunk = [0u8; CHUNK];
        // Chaque tour pose au moins un octet ou s'arrête : borné par `out`.
        while at < out.len() && !self.refused {
            let Some(read) = self.log.read(self.cursor, &mut chunk) else {
                self.refused = true;
                return at + put(out, at, REFUSED.as_bytes()).unwrap_or(0);
            };
            let len = read.len.min(CHUNK);
            // Début de ce qui vient d'être copié : après les octets perdus.
            let start = read.next.saturating_sub(len as u64);
            if read.lost > 0 {
                let notice = format!("… {} octets perdus …\n", read.lost);
                let Some(put) = put(out, at, notice.as_bytes()) else {
                    return at;
                };
                at += put;
                self.cursor = start;
            }
            if len == 0 {
                return at;
            }
            let taken = len.min(out.len() - at);
            at += put(out, at, chunk.get(..taken).unwrap_or_default()).unwrap_or(0);
            self.cursor = start.saturating_add(taken as u64);
        }
        at
    }
}

/// Pose `bytes` entiers à `at` dans `out`, et rend leur nombre ; `None` s'ils
/// n'y tiennent pas.
fn put(out: &mut [u8], at: usize, bytes: &[u8]) -> Option<usize> {
    out.get_mut(at..)?
        .get_mut(..bytes.len())?
        .copy_from_slice(bytes);
    Some(bytes.len())
}

#[cfg(test)]
mod tests {
    extern crate std;

    use super::*;
    use std::cell::RefCell;
    use std::rc::Rc;
    use std::vec;
    use std::vec::Vec;

    /// Un journal du noyau d'essai : tout ce qui s'est écrit, et combien
    /// d'octets il garde.
    #[derive(Clone)]
    struct Kernel(Rc<RefCell<(Vec<u8>, usize, bool)>>);

    impl Kernel {
        fn new(kept: usize) -> Self {
            Self(Rc::new(RefCell::new((Vec::new(), kept, false))))
        }
        fn write(&self, text: &str) {
            self.0.borrow_mut().0.extend_from_slice(text.as_bytes());
        }
    }

    /// Le modèle de `Journal::read_from` de Basalte : au plus 256 octets
    /// depuis `cursor`, reprise au plus ancien gardé.
    impl LogRead for Kernel {
        fn read(&mut self, cursor: u64, out: &mut [u8; CHUNK]) -> Option<Chunk> {
            let (all, kept, refuse) = &*self.0.borrow();
            if *refuse {
                return None;
            }
            let written = all.len() as u64;
            assert!(cursor <= written, "curseur au-delà de l'écrit");
            let oldest = written.saturating_sub(*kept as u64);
            let from = cursor.max(oldest);
            let len = (written - from).min(CHUNK as u64) as usize;
            out[..len].copy_from_slice(&all[from as usize..from as usize + len]);
            Some(Chunk {
                len,
                next: from + len as u64,
                lost: from - cursor,
            })
        }
    }

    fn drain(journal: &mut dyn Journal, max: usize) -> std::string::String {
        let mut out = vec![0; max];
        let len = journal.read(&mut out);
        out.truncate(len);
        std::string::String::from_utf8(out).unwrap()
    }

    #[test]
    fn a_window_reads_from_the_oldest_kept_then_only_what_is_new() {
        let kernel = Kernel::new(64 << 10);
        kernel.write("basalte: boot\nbureau: first frame\n");
        let mut journal = KernelJournal::new(kernel.clone());
        assert_eq!(
            drain(&mut journal, 4096),
            "basalte: boot\nbureau: first frame\n"
        );
        assert_eq!(drain(&mut journal, 4096), "", "rien de neuf, rien n'attend");
        kernel.write("ps2: driver silent\n");
        assert_eq!(drain(&mut journal, 4096), "ps2: driver silent\n");
    }

    #[test]
    fn more_than_one_read_and_more_than_max_resume_where_they_stopped() {
        let kernel = Kernel::new(64 << 10);
        let long: std::string::String = (0..1000)
            .map(|i| char::from(b'a' + (i % 26) as u8))
            .collect();
        kernel.write(&long);
        let mut journal = KernelJournal::new(kernel.clone());
        let first = drain(&mut journal, 300);
        assert_eq!(first, long[..300]);
        let rest = drain(&mut journal, 4096);
        assert_eq!(rest, long[300..]);
    }

    #[test]
    fn bytes_overwritten_before_being_read_are_said_where_they_were() {
        let kernel = Kernel::new(100);
        let mut journal = KernelJournal::new(kernel.clone());
        kernel.write(&"x".repeat(150));
        let text = drain(&mut journal, 4096);
        assert_eq!(
            text,
            std::format!("… 50 octets perdus …\n{}", "x".repeat(100))
        );
        assert_eq!(drain(&mut journal, 4096), "");
    }

    #[test]
    fn a_refusal_is_said_once_and_nothing_more_is_asked() {
        let kernel = Kernel::new(100);
        kernel.0.borrow_mut().2 = true;
        let mut journal = KernelJournal::new(kernel.clone());
        assert_eq!(drain(&mut journal, 4096), REFUSED);
        kernel.0.borrow_mut().2 = false;
        kernel.write("plus rien\n");
        assert_eq!(drain(&mut journal, 4096), "");
    }
}
