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
//! Fermer une fenêtre révoque aussitôt toutes ses poignées et tue son shell,
//! sans délai : il ne peut plus rien lire, afficher ni écrire. La fermeture
//! n'est dite faite, et le rang ne resserve, qu'une fois le shell mort ;
//! sinon elle est redemandée au noyau toutes les [`RETRY_MS`].
#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

use alloc::boxed::Box;
use alloc::collections::VecDeque;
use alloc::vec::Vec;

use gres_pty::session::{Attached, CLIENT_TAG, CLIENTS_MAX, Released};
use gres_pty::wire::{FRAME_MAX, PROTOCOL};
use gres_pty::{Session, Winsize};
use silex_pilotes::shell::{OUTPUT_MAX, Refusal, Reply, Request, SHELL_LABEL, Volume};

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
/// Entre deux essais d'arrêter un shell qui n'est pas mort, sa fenêtre
/// fermée.
pub const RETRY_MS: u64 = 800;
/// Écrit à la place de ce qui a été perdu : retour aux couleurs par défaut,
/// puis la phrase.
const LOST: &[u8] = "\x1b[0m\r\n[sortie trop longue : le début est perdu]\r\n".as_bytes();

const _: () = assert!(WINDOWS <= 16);

/// Ce que le noyau fait pour `terminald`.
pub trait Kernel {
    /// Lance le shell, sa poignée `tty` portant l'étiquette `base`, ses
    /// fichiers ceux de `volume` et jamais d'autres ; rend sa poignée de
    /// processus.
    ///
    /// # Errors
    /// [`Refusal::NoShell`], [`Refusal::Launch`], ou [`Refusal::Locked`] :
    /// la partition n'est pas ouverte.
    fn launch(&mut self, base: u64, volume: Volume) -> Result<u64, Refusal>;
    /// Le processus est mort ; faux si son état ne se lit pas.
    fn ended(&mut self, process: u64) -> bool;
    /// L'heure qu'il est (ms).
    fn now(&self) -> u64;
    /// Il est mort, et tout ce qu'il a créé aussi ; n'attend rien.
    fn gone(&mut self, process: u64) -> bool;
    /// Tue le processus s'il vit et attend un court instant sa mort. Vrai :
    /// il est mort, sa poignée est fermée. Faux : il ne l'est pas encore, ou
    /// le noyau a refusé ; sa poignée est gardée, à redemander.
    fn end(&mut self, process: u64) -> bool;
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
    /// Le bureau a fermé la fenêtre, le shell n'est pas encore mort.
    closed: bool,
    /// Le dernier essai de l'arrêter, lui et ce qu'il a créé, a échoué : quand
    /// le noyau est sollicité de nouveau (ms), qui que ce soit qui le demande.
    try_at: Option<u64>,
}

impl Window {
    /// Ferme les notifications reçues des clients.
    fn drop_notes(&mut self, kernel: &mut impl Kernel) {
        for note in self.notes.iter_mut().filter_map(Option::take) {
            kernel.close(note);
        }
    }

    /// Arrête le shell et ce qu'il a créé ; vrai une fois qu'ils sont morts.
    /// Avant l'échéance, leur mort est seulement constatée. `now` a pu vieillir
    /// d'un essai sur une autre fenêtre : l'horloge est relue.
    fn end(&mut self, kernel: &mut impl Kernel, now: u64) -> bool {
        let Some(process) = self.process else {
            return true;
        };
        let due = |at| kernel.now().max(now) >= at;
        if !self.try_at.is_none_or(due) && !kernel.gone(process) {
            return false;
        }
        if kernel.end(process) {
            (self.process, self.try_at) = (None, None);
            return true;
        }
        self.try_at = Some(kernel.now().max(now).saturating_add(RETRY_MS));
        false
    }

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
        if let Request::Open(size, volume) = request {
            let reply = match self.open(kernel, winsize(size), volume, now) {
                Ok(id) => Reply::Opened(id),
                Err(why) => Reply::Refused(why),
            };
            return reply.encode(out);
        }
        if let Request::Close(id) = request {
            return match self.close(kernel, id, now) {
                Some(true) => Reply::Done,
                Some(false) => Reply::Refused(Refusal::Alive),
                None => Reply::Refused(Refusal::Unknown),
            }
            .encode(out);
        }
        if request == Request::CloseAll {
            let mut dead = true;
            for rank in 0..WINDOWS {
                dead &= self.destroy(kernel, rank, now);
            }
            return if dead {
                Reply::Done
            } else {
                Reply::Refused(Refusal::Alive)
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
            Request::Close(_) | Request::CloseAll | Request::Open(..) => {}
        }
    }

    /// La fenêtre `id` et son rang, si le bureau ne l'a pas fermée.
    fn shown(&mut self, id: u32) -> Option<(usize, &mut Window)> {
        self.windows
            .iter_mut()
            .enumerate()
            .filter_map(|(rank, w)| Some((rank, w.as_deref_mut()?)))
            .find(|(_, w)| w.id == id && !w.closed)
    }

    /// Ferme la fenêtre `id` : vrai si son shell est mort, faux s'il ne
    /// l'est pas encore, `None` si elle est inconnue.
    fn close(&mut self, kernel: &mut impl Kernel, id: u32, now: u64) -> Option<bool> {
        let rank = self
            .windows
            .iter()
            .position(|w| w.as_ref().is_some_and(|w| w.id == id))?;
        Some(self.destroy(kernel, rank, now))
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

    fn open(
        &mut self,
        kernel: &mut impl Kernel,
        size: Winsize,
        volume: Volume,
        now: u64,
    ) -> Result<u32, Refusal> {
        self.retry(kernel, now);
        let Some(rank) = self.windows.iter().position(Option::is_none) else {
            // Le rang d'un shell pas encore mort ne resserve pas.
            let dying = self.windows.iter().flatten().any(|w| w.closed);
            return Err(if dying { Refusal::Alive } else { Refusal::Full });
        };
        let process = kernel.launch(window_tag(rank, BASE), volume)?;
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
                closed: false,
                try_at: None,
            }));
        }
        Ok(self.last)
    }

    /// Révoque et ferme tout ce que la fenêtre a donné, efface ce qu'elle
    /// affichait, tue son shell ; vrai s'il est mort, et le rang est rendu.
    /// Qui que ce soit qui le redemande, le noyau n'est sollicité de nouveau
    /// qu'à l'échéance : d'ici là, sa mort est seulement constatée.
    fn destroy(&mut self, kernel: &mut impl Kernel, rank: usize, now: u64) -> bool {
        let Some(slot) = self.windows.get_mut(rank) else {
            return true;
        };
        let Some(window) = slot.as_deref_mut() else {
            return true;
        };
        // D'abord : plus rien du shell n'atteint la fenêtre.
        kernel.revoke(PTY | WINDOW_BITS, window_tag(rank, 0));
        // Avant sa mort : une notification qu'un de ses enfants a payée
        // compterait encore à son compte.
        window.drop_notes(kernel);
        let dead = window.end(kernel, now);
        if dead {
            *slot = None;
        } else if !core::mem::replace(&mut window.closed, true) {
            window.output.forget(OUTPUT_KEPT);
        }
        dead
    }

    /// Réessaie d'arrêter les shells des fenêtres fermées.
    fn retry(&mut self, kernel: &mut impl Kernel, now: u64) {
        for rank in 0..WINDOWS {
            let closing = self.windows.get(rank).and_then(Option::as_deref);
            if closing.is_some_and(|w| w.closed) {
                self.destroy(kernel, rank, now);
            }
        }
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
            .filter(|w| known && !w.closed);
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

    /// Récolte les shells finis ; réessaie d'arrêter ceux des fenêtres
    /// fermées, une fois leur échéance venue ou leur mort arrivée.
    pub fn tick(&mut self, kernel: &mut impl Kernel, now: u64) {
        for rank in 0..WINDOWS {
            let Some(window) = self.windows.get_mut(rank).and_then(Option::as_deref_mut) else {
                continue;
            };
            if window.closed {
                self.destroy(kernel, rank, now);
                continue;
            }
            if !window.process.is_some_and(|p| kernel.ended(p)) {
                continue;
            }
            window.drop_notes(kernel);
            if window.end(kernel, now) {
                if let Some((slot, tag)) = window.leader.take() {
                    window.session.client_died(slot, tag);
                }
                window.session.hang_up();
                window.settle(rank, kernel);
            }
        }
    }

    /// Le prochain instant (ms) où [`Self::tick`] a quelque chose à faire
    /// sans qu'un message arrive.
    #[must_use]
    pub fn deadline(&self) -> Option<u64> {
        self.windows.iter().flatten().filter_map(|w| w.try_at).min()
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
