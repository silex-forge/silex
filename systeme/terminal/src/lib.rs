//! `terminald` sans le noyau : les fenêtres de Terminal, leur
//! pseudo-terminal (`gres_pty`), leur shell.
//!
//! Un seul point d'appel sert deux sortes d'appelants, que l'étiquette de
//! leur poignée distingue (le noyau la pose, personne ne peut la changer) :
//!
//! - **le bureau**, par la poignée qu'`init` lui a donnée : le protocole de
//!   [`silex_pilotes::shell`], et lui seul ;
//! - **le shell et ses enfants**, par les poignées que `terminald` a
//!   étiquetées de [`PTY`] et du rang de leur fenêtre : le protocole de
//!   `gres_pty`, dans leur fenêtre seulement.
//!
//! Fermer une fenêtre raccroche (`HUP`), laisse [`GRACE_MS`] au shell pour
//! finir, puis le tue ; toutes les poignées de la fenêtre sont révoquées
//! avant que son rang ne resserve.
#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

use alloc::boxed::Box;
use alloc::collections::VecDeque;
use alloc::vec::Vec;

use gres_pty::session::{Attached, CLIENT_TAG, CLIENTS_MAX, Released};
use gres_pty::wire::{FRAME_MAX, PROTOCOL};
use gres_pty::{Session, Winsize};
use silex_pilotes::shell::{OUTPUT_MAX, Refusal, Reply, Request, SHELL_LABEL};

/// Fenêtres à la fois : le quota du service en paie autant.
pub const WINDOWS: usize = 2;
/// Bit d'étiquette de toute poignée de pseudo-terminal : `SERVER_TAG` de
/// Basalte, le seul espace qu'un service `receive+tag` peut révoquer, et que
/// `init` ne pose jamais.
pub const PTY: u64 = 1 << 63;
/// Où l'étiquette porte le rang de la fenêtre.
const WINDOW_SHIFT: u32 = 56;
const WINDOW_BITS: u64 = 0xF << WINDOW_SHIFT;
/// Étiquette de la poignée de base : elle n'inscrit que le shell, une fois.
const BASE: u64 = 1;
/// Octets affichés gardés par fenêtre ; au-delà les plus anciens sont
/// perdus, et la fenêtre le dit.
pub const OUTPUT_KEPT: usize = 256 << 10;
/// Délai laissé au shell pour finir, sa fenêtre fermée.
pub const GRACE_MS: u64 = 1_000;
/// Écrit à la place de ce qui a été perdu : retour aux couleurs par défaut,
/// puis la phrase.
const LOST: &[u8] = "\x1b[0m\r\n[sortie trop longue : le début est perdu]\r\n".as_bytes();

const _: () = assert!(WINDOWS <= 16);

/// Ce que le noyau fait pour `terminald`.
pub trait Kernel {
    /// Lance le shell, sa poignée `tty` portant l'étiquette `base` ; rend
    /// sa poignée de processus.
    ///
    /// # Errors
    /// [`Refusal::NoShell`] ou [`Refusal::Launch`].
    fn launch(&mut self, base: u64) -> Result<u64, Refusal>;
    /// Le processus a fini.
    fn ended(&mut self, process: u64) -> bool;
    /// Tue le processus s'il vit et ferme sa poignée.
    fn end(&mut self, process: u64);
    /// Une poignée du point d'appel portant `tag`.
    fn handle(&mut self, tag: u64) -> Option<u64>;
    /// Lève `bits` sur la notification `note`.
    fn notify(&mut self, note: u64, bits: u64);
    /// Ferme une poignée.
    fn close(&mut self, handle: u64);
    /// Révoque les poignées dont l'étiquette, sous `mask`, vaut `value`.
    fn revoke(&mut self, mask: u64, value: u64);
}

const fn window_tag(window: usize, inner: u64) -> u64 {
    // `window` < WINDOWS <= 16.
    (inner & !WINDOW_BITS) | PTY | ((window as u64) << WINDOW_SHIFT)
}

/// La fenêtre et l'étiquette de sa session ; `None` hors d'un
/// pseudo-terminal.
fn split(tag: u64) -> Option<(usize, u64)> {
    if tag & PTY == 0 {
        return None;
    }
    let window = usize::try_from((tag & WINDOW_BITS) >> WINDOW_SHIFT).ok()?;
    Some((window, tag & !(PTY | WINDOW_BITS)))
}

/// Ce que le shell a affiché et que le bureau n'a pas encore lu.
struct Output {
    /// Toujours [`OUTPUT_KEPT`] octets : les `kept` premiers sont à lire,
    /// les autres sont nuls.
    bytes: VecDeque<u8>,
    kept: usize,
    /// Des octets ont été perdus depuis la dernière lecture.
    lost: bool,
}

/// Il porte l'écho de ce qui est tapé, peut-être une phrase secrète : ce qui
/// en sort est effacé sur place, et sa place, prise d'avance, ne déménage
/// jamais.
impl Output {
    fn new() -> Self {
        Self {
            bytes: alloc::vec![0; OUTPUT_KEPT].into(),
            kept: 0,
            lost: false,
        }
    }

    fn push(&mut self, bytes: &[u8]) {
        let kept = bytes.len().min(OUTPUT_KEPT);
        let over = (self.kept + kept).saturating_sub(OUTPUT_KEPT);
        self.lost |= over > 0 || kept < bytes.len();
        self.forget(over);
        let new = bytes.get(bytes.len() - kept..).unwrap_or_default();
        for (place, byte) in self.bytes.iter_mut().skip(self.kept).zip(new) {
            *place = *byte;
        }
        self.kept += kept;
    }

    /// Efface et ôte les `n` premiers octets.
    fn forget(&mut self, n: usize) {
        let n = n.min(self.kept);
        let (head, tail) = self.bytes.as_mut_slices();
        let first = n.min(head.len());
        gres_wipe::wipe(head.get_mut(..first).unwrap_or_default());
        gres_wipe::wipe(tail.get_mut(..n - first).unwrap_or_default());
        // Pleine, la file tourne sans rien déplacer.
        self.bytes.rotate_left(n);
        self.kept -= n;
    }

    fn take(&mut self, max: usize) -> Vec<u8> {
        let mut out = Vec::with_capacity(max);
        if core::mem::take(&mut self.lost) {
            out.extend_from_slice(LOST);
        }
        let n = max.saturating_sub(out.len()).min(self.kept);
        out.extend(self.bytes.iter().take(n));
        self.forget(n);
        out
    }
}

impl Drop for Output {
    fn drop(&mut self) {
        self.forget(self.kept);
    }
}

struct Window {
    id: u32,
    session: Session,
    notes: [Option<u64>; CLIENTS_MAX],
    output: Output,
    /// Le shell, tant qu'il n'est pas récolté.
    process: Option<u64>,
    leader: Option<(usize, u64)>,
    /// Le bureau a fermé la fenêtre : quand tuer le shell (ms).
    kill_at: Option<u64>,
}

impl Window {
    /// Fait ce que la session demande : places rendues, notifications.
    fn settle(&mut self, rank: usize, kernel: &mut impl Kernel) {
        let Self { session, notes, .. } = self;
        session.take_released(|Released { slot, tag, bits }| {
            kernel.revoke(u64::MAX, window_tag(rank, tag));
            if let Some(note) = notes.get_mut(slot).and_then(Option::take) {
                if bits != 0 {
                    kernel.notify(note, bits);
                }
                kernel.close(note);
            }
        });
        session.take_notifications(|slot, bits| {
            if let Some(note) = notes.get(slot).copied().flatten() {
                kernel.notify(note, bits);
            }
        });
    }
}

/// Une poignée partie avec la réponse : à confirmer par
/// [`Terminals::replied`].
#[derive(Clone, Copy, Debug)]
#[must_use]
pub struct Given {
    window: usize,
    attached: Attached,
    /// La poignée à joindre à la réponse.
    pub handle: u64,
}

/// Les fenêtres de Terminal.
#[derive(Default)]
pub struct Terminals {
    windows: [Option<Box<Window>>; WINDOWS],
    last: u32,
}

impl core::fmt::Debug for Terminals {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("Terminals")
            .field("open", &self.windows.iter().flatten().count())
            .finish()
    }
}

impl Terminals {
    /// Aucune fenêtre.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Aucune fenêtre ; leurs numéros suivent `last`.
    #[must_use]
    pub fn numbered_from(last: u32) -> Self {
        Self {
            last,
            ..Self::default()
        }
    }

    /// Sert un appel : la réponse, sous l'étiquette de protocole de
    /// l'appel, est écrite dans `out` (vidé d'abord ; à effacer une fois
    /// partie, elle peut porter une ligne tapée). `note` : la poignée
    /// jointe à l'appel, gardée ou fermée ici. Une poignée rendue part avec
    /// la réponse, puis [`Self::replied`].
    #[allow(clippy::too_many_arguments)]
    pub fn serve(
        &mut self,
        kernel: &mut impl Kernel,
        tag: u64,
        label: u32,
        bytes: &[u8],
        note: Option<u64>,
        now: u64,
        out: &mut Vec<u8>,
    ) -> Option<Given> {
        out.clear();
        if let Some((rank, inner)) = split(tag) {
            return self.pty(kernel, (rank, inner), label, bytes, note, out);
        }
        if let Some(note) = note {
            kernel.close(note);
        }
        let request = (label == SHELL_LABEL)
            .then(|| Request::decode(bytes))
            .flatten();
        match request {
            Some(request) => self.desk(kernel, request, now, out),
            None => Reply::Refused(Refusal::BadRequest).encode(out),
        }
        None
    }

    fn desk(
        &mut self,
        kernel: &mut impl Kernel,
        request: Request<'_>,
        now: u64,
        out: &mut Vec<u8>,
    ) {
        if let Request::Open(size) = request {
            let reply = match self.open(kernel, winsize(size)) {
                Ok(id) => Reply::Opened(id),
                Err(why) => Reply::Refused(why),
            };
            return reply.encode(out);
        }
        if let Request::Close(id) = request {
            let known = self.close(kernel, id, now);
            return if known {
                Reply::Done
            } else {
                Reply::Refused(Refusal::Unknown)
            }
            .encode(out);
        }
        let (Request::Exchange { window: id, .. } | Request::Resize { window: id, .. }) = request
        else {
            return;
        };
        let Some((rank, window)) = self.shown(id) else {
            return Reply::Refused(Refusal::Unknown).encode(out);
        };
        match request {
            Request::Exchange { keys, .. } => {
                let output = &mut window.output;
                window.session.key(keys, &mut |b: &[u8]| output.push(b));
                window.settle(rank, kernel);
                let mut bytes = window.output.take(OUTPUT_MAX);
                let more = window.output.kept > 0;
                Reply::Output {
                    ended: window.process.is_none() && !more,
                    more,
                    bytes: &bytes,
                }
                .encode(out);
                gres_wipe::wipe(&mut bytes);
            }
            Request::Resize { size, .. } => {
                window.session.resize(winsize(size));
                window.settle(rank, kernel);
                Reply::Done.encode(out);
            }
            Request::Close(_) | Request::Open(_) => {}
        }
    }

    /// La fenêtre `id` et son rang, si le bureau ne l'a pas fermée.
    fn shown(&mut self, id: u32) -> Option<(usize, &mut Window)> {
        self.windows
            .iter_mut()
            .enumerate()
            .filter_map(|(rank, w)| Some((rank, w.as_deref_mut()?)))
            .find(|(_, w)| w.id == id && w.kill_at.is_none())
    }

    /// Raccroche la fenêtre `id` ; faux si elle est inconnue.
    fn close(&mut self, kernel: &mut impl Kernel, id: u32, now: u64) -> bool {
        let Some((rank, window)) = self.shown(id) else {
            return false;
        };
        window.session.hang_up();
        window.settle(rank, kernel);
        window.kill_at = Some(now.saturating_add(GRACE_MS));
        self.tick(kernel, now);
        true
    }

    /// La réponse `out` à l'appelant `tag` n'est pas partie : le bureau a
    /// cessé d'attendre. Une fenêtre qui venait de s'ouvrir n'a alors
    /// personne : elle est fermée.
    pub fn undelivered(&mut self, kernel: &mut impl Kernel, tag: u64, out: &[u8], now: u64) {
        if split(tag).is_none()
            && let Some(Reply::Opened(id)) = Reply::decode(out)
        {
            self.close(kernel, id, now);
        }
    }

    fn open(&mut self, kernel: &mut impl Kernel, size: Winsize) -> Result<u32, Refusal> {
        // Une fenêtre fermée dont le shell finit encore rend son rang.
        let rank = match self.windows.iter().position(Option::is_none) {
            Some(rank) => rank,
            None => {
                let rank = self
                    .windows
                    .iter()
                    .position(|w| w.as_ref().is_some_and(|w| w.kill_at.is_some()))
                    .ok_or(Refusal::Full)?;
                self.destroy(kernel, rank);
                rank
            }
        };
        let process = kernel.launch(window_tag(rank, BASE))?;
        self.last = self.last.wrapping_add(1);
        let mut session = Session::new();
        session.resize(size);
        if let Some(slot) = self.windows.get_mut(rank) {
            *slot = Some(Box::new(Window {
                id: self.last,
                session,
                notes: [None; CLIENTS_MAX],
                output: Output::new(),
                process: Some(process),
                leader: None,
                kill_at: None,
            }));
        }
        Ok(self.last)
    }

    /// Tue le shell, ferme et révoque tout ce que la fenêtre a donné.
    fn destroy(&mut self, kernel: &mut impl Kernel, rank: usize) {
        let Some(window) = self.windows.get_mut(rank).and_then(Option::take) else {
            return;
        };
        if let Some(process) = window.process {
            kernel.end(process);
        }
        for note in window.notes.into_iter().flatten() {
            kernel.close(note);
        }
        kernel.revoke(PTY | WINDOW_BITS, window_tag(rank, 0));
    }

    fn pty(
        &mut self,
        kernel: &mut impl Kernel,
        (rank, inner): (usize, u64),
        label: u32,
        bytes: &[u8],
        note: Option<u64>,
        out: &mut Vec<u8>,
    ) -> Option<Given> {
        let known = inner == BASE || inner & CLIENT_TAG != 0;
        let window = self
            .windows
            .get_mut(rank)
            .and_then(Option::as_deref_mut)
            .filter(|_| known);
        let Some(window) = window else {
            if let Some(note) = note {
                kernel.close(note);
            }
            return None;
        };
        // Un autre protocole : refusé comme une trame illisible.
        let frame = if label == PROTOCOL { bytes } else { &[] };
        let mut reply = [0; FRAME_MAX];
        let output = &mut window.output;
        let served = window.session.serve(
            inner,
            frame,
            usize::from(note.is_some()),
            &mut reply,
            &mut |b: &[u8]| output.push(b),
        );
        // Les places rendues d'abord : l'inscription peut en reprendre une.
        window.settle(rank, kernel);
        let mut given = None;
        match (served.attached, note) {
            (Some(attached), Some(note)) => {
                let old = window
                    .notes
                    .get_mut(attached.slot)
                    .and_then(|slot| slot.replace(note));
                if let Some(old) = old {
                    kernel.close(old);
                }
                match kernel.handle(window_tag(rank, attached.tag)) {
                    Some(handle) => {
                        out.extend_from_slice(reply.get(..served.len).unwrap_or_default());
                        given = Some(Given {
                            window: rank,
                            attached,
                            handle,
                        });
                    }
                    // Réponse vide : illisible, l'inscription échoue.
                    None => {
                        window.session.abort_attach(attached.slot, attached.tag);
                        window.settle(rank, kernel);
                    }
                }
            }
            (_, note) => {
                if let Some(note) = note {
                    kernel.close(note);
                }
                out.extend_from_slice(reply.get(..served.len).unwrap_or_default());
            }
        }
        gres_wipe::wipe(&mut reply);
        given
    }

    /// La réponse qui portait `given` est partie (`sent`), ou non : la
    /// poignée est alors fermée et l'inscription défaite.
    pub fn replied(&mut self, kernel: &mut impl Kernel, given: Given, sent: bool) {
        let Given {
            window: rank,
            attached,
            handle,
        } = given;
        if !sent {
            kernel.close(handle);
        }
        let Some(window) = self.windows.get_mut(rank).and_then(Option::as_deref_mut) else {
            return;
        };
        if !sent {
            window.session.abort_attach(attached.slot, attached.tag);
            window.settle(rank, kernel);
        } else if attached.leader {
            window.leader = Some((attached.slot, attached.tag));
            // Le shell est inscrit : la poignée de base ne sert plus.
            kernel.revoke(u64::MAX, window_tag(rank, BASE));
        }
    }

    /// Récolte les shells finis, tue ceux dont la fenêtre est fermée depuis
    /// [`GRACE_MS`].
    pub fn tick(&mut self, kernel: &mut impl Kernel, now: u64) {
        for rank in 0..WINDOWS {
            let Some(window) = self.windows.get_mut(rank).and_then(Option::as_deref_mut) else {
                continue;
            };
            if let Some(process) = window.process
                && kernel.ended(process)
            {
                kernel.end(process);
                window.process = None;
                if let Some((slot, tag)) = window.leader.take() {
                    window.session.client_died(slot, tag);
                }
                window.session.hang_up();
                window.settle(rank, kernel);
            }
            if let Some(at) = window.kill_at
                && (window.process.is_none() || now >= at)
            {
                self.destroy(kernel, rank);
            }
        }
    }

    /// Le prochain instant (ms) où [`Self::tick`] a quelque chose à faire
    /// sans qu'un message arrive.
    #[must_use]
    pub fn deadline(&self) -> Option<u64> {
        self.windows
            .iter()
            .flatten()
            .filter_map(|w| w.kill_at)
            .min()
    }
}

const fn winsize(size: silex_pilotes::shell::Size) -> Winsize {
    Winsize {
        rows: size.rows,
        cols: size.cols,
        xpixel: 0,
        ypixel: 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Ce qui sort est effacé, par lecture comme par débordement, que la file
    /// soit en un ou deux morceaux : hors de ce qui reste à lire, tout est
    /// nul, et la place ne déménage pas.
    #[test]
    fn what_leaves_the_output_is_wiped_in_place() {
        fn clean(output: &Output) -> bool {
            output.bytes.len() == OUTPUT_KEPT
                && output.bytes.iter().skip(output.kept).all(|b| *b == 0)
        }
        let mut output = Output::new();
        let place = output.bytes.capacity();
        output.push(&alloc::vec![b'x'; OUTPUT_KEPT]);
        assert_eq!(output.take(OUTPUT_KEPT - 4).len(), OUTPUT_KEPT - 4);
        assert!(clean(&output), "un morceau");
        output.push(b"phrase");
        assert_eq!(output.bytes.as_slices().0.len(), 4, "deux morceaux");
        assert_eq!(output.take(7), b"xxxxphr");
        assert!(clean(&output), "deux morceaux");
        assert_eq!(output.take(9), b"ase");
        assert!(clean(&output) && !output.lost);
        output.push(&alloc::vec![b'y'; OUTPUT_KEPT + 3]);
        output.push(b"z");
        assert!(output.lost && output.kept == OUTPUT_KEPT);
        assert_eq!(output.bytes.back(), Some(&b'z'));
        output.forget(OUTPUT_KEPT);
        assert!(clean(&output));
        assert_eq!(output.bytes.capacity(), place);
    }
}
