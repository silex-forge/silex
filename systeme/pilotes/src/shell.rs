//! Le shell dans une fenêtre de « Terminal » : le protocole entre le bureau
//! et `terminald`, et la session que Jaspe lit et écrit.
//!
//! Le bureau ne lance rien et ne tient ni l'image de démarrage ni le
//! pseudo-terminal : il demande une fenêtre à `terminald`, lui donne ce qui
//! est tapé, en reçoit ce que le shell affiche. Chaque échange tient dans
//! un message (256 octets) et a son échéance ([`Timed`]) : un `terminald`
//! qui ne répond plus arrête ses fenêtres, pas le bureau.

use alloc::boxed::Box;
use alloc::rc::Rc;
use alloc::vec::Vec;
use core::cell::{Cell, RefCell};

use jaspe_bureau::terminal::{GridSize, TermSession};

use crate::octets::Unanswered;

/// Taille d'une fenêtre, en cases.
pub type Size = GridSize;

/// Étiquette du protocole de `terminald` : « TM », version 1.
pub const SHELL_LABEL: u32 = 0x544D_0001;
/// Octets d'un message, au plus.
pub const FRAME: usize = 256;
/// Touches d'une demande [`Request::Exchange`], au plus (code et numéro de
/// fenêtre ôtés).
pub const KEYS_MAX: usize = FRAME - 5;
/// Octets affichés par une réponse [`Reply::Output`], au plus.
pub const OUTPUT_MAX: usize = FRAME - 2;
/// Touches gardées tant que `terminald` ne les a pas prises ; au-delà,
/// perdues.
const PENDING_MAX: usize = 64 << 10;
/// Ce que l'ouverture d'une fenêtre attend, au plus (ns) : `terminald`
/// attend lui-même les fichiers partagés ([`FILES_WAIT_NS`]), puis charge
/// le shell.
pub const OPEN_WAIT_NS: u64 = 5_000_000_000;
/// Ce que toute autre demande attend, au plus (ns).
pub const CALL_WAIT_NS: u64 = 1_000_000_000;
/// Ce que `terminald` attend le service de fichiers avant de lancer un
/// shell, au plus (ns).
pub const FILES_WAIT_NS: u64 = 2_000_000_000;

const _: () = assert!(FILES_WAIT_NS < OPEN_WAIT_NS);

/// Écrit dans la fenêtre dont `terminald` n'a pas répondu à temps.
const SILENT_TEXT: &[u8] =
    "\x1b[0m\r\n[le service du shell ne répond pas : cette fenêtre est arrêtée]\r\n".as_bytes();
/// Écrit à la place de tout ce que la fenêtre montrait, historique compris
/// (`ESC c`, puis `ESC [ 3 J`), quand les fichiers sont verrouillés.
const LOCKED_TEXT: &[u8] =
    "\x1bc\x1b[3J[fichiers verrouillés : le shell de cette fenêtre est fermé]\r\n".as_bytes();

/// Un aller-retour d'octets vers un service, qui n'attend pas plus que
/// demandé.
pub trait Timed {
    /// Envoie `request` sous `label` ; rend la réponse dans `reply` (vidé
    /// d'abord), attendue `wait` nanosecondes au plus.
    ///
    /// # Errors
    /// [`Unanswered`] : pas de réponse, ou pas à temps.
    fn exchange_within(
        &mut self,
        label: u32,
        request: &[u8],
        reply: &mut Vec<u8>,
        wait: u64,
    ) -> Result<(), Unanswered>;
}

/// Ce que le bureau demande.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Request<'a> {
    /// Une fenêtre neuve, son shell lancé.
    Open(GridSize),
    /// Donne des touches (aucune : lire seulement) et lit ce qui est
    /// affiché.
    Exchange {
        /// La fenêtre.
        window: u32,
        /// [`KEYS_MAX`] octets au plus.
        keys: &'a [u8],
    },
    /// La fenêtre change de taille.
    Resize {
        /// La fenêtre.
        window: u32,
        /// Sa taille.
        size: GridSize,
    },
    /// La fenêtre est fermée : son shell est raccroché puis tué.
    Close(u32),
}

/// Pourquoi `terminald` refuse.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Refusal {
    /// Demande illisible, ou d'un autre que le bureau.
    BadRequest = 1,
    /// Fenêtre inconnue (fermée, ou `terminald` relancé).
    Unknown = 2,
    /// Toutes les fenêtres sont prises.
    Full = 3,
    /// L'image de démarrage n'a pas de shell.
    NoShell = 4,
    /// Le shell n'a pas pu être lancé.
    Launch = 5,
    /// `terminald` n'a pas répondu, ou pas à temps : dit par le bureau,
    /// jamais reçu.
    Silent = 6,
}

impl Refusal {
    /// Ceux que `terminald` envoie.
    const ALL: [Self; 5] = [
        Self::BadRequest,
        Self::Unknown,
        Self::Full,
        Self::NoShell,
        Self::Launch,
    ];

    /// Ce que la fenêtre écrit avant de montrer le journal du système.
    #[must_use]
    pub const fn text(self) -> &'static str {
        match self {
            Self::NoShell => "Cette image de Silex ne contient pas de shell.",
            Self::Full => "Trop de terminaux ouverts : fermez-en un pour lancer un autre shell.",
            Self::Silent => "Le service du shell ne répond pas.",
            Self::BadRequest | Self::Unknown | Self::Launch => "Le shell n'a pas pu être lancé.",
        }
    }
}

/// Ce que `terminald` répond.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reply<'a> {
    /// La fenêtre ouverte.
    Opened(u32),
    /// Ce que le shell a affiché depuis la dernière lecture.
    Output {
        /// Le shell a fini et tout est lu.
        ended: bool,
        /// Il en reste à lire tout de suite.
        more: bool,
        /// [`OUTPUT_MAX`] octets au plus.
        bytes: &'a [u8],
    },
    /// Fait.
    Done,
    /// Refusé.
    Refused(Refusal),
}

const OPEN: u8 = 1;
const EXCHANGE: u8 = 2;
const RESIZE: u8 = 3;
const CLOSE: u8 = 4;
const OPENED: u8 = 0x81;
const OUTPUT: u8 = 0x82;
const DONE: u8 = 0x83;
const REFUSED: u8 = 0xFF;
const ENDED: u8 = 1;
const MORE: u8 = 2;

fn word(bytes: &[u8]) -> Option<(u32, &[u8])> {
    let (head, rest) = bytes.split_first_chunk::<4>()?;
    Some((u32::from_le_bytes(*head), rest))
}

fn put_size(out: &mut Vec<u8>, size: GridSize) {
    out.extend_from_slice(&size.cols.to_le_bytes());
    out.extend_from_slice(&size.rows.to_le_bytes());
}

fn size(bytes: &[u8]) -> Option<GridSize> {
    let [a, b, c, d] = *bytes else { return None };
    let size = GridSize {
        cols: u16::from_le_bytes([a, b]),
        rows: u16::from_le_bytes([c, d]),
    };
    (size.cols > 0 && size.rows > 0).then_some(size)
}

impl<'a> Request<'a> {
    /// Écrit la demande dans `out`, vidé d'abord ; les touches au-delà de
    /// [`KEYS_MAX`] ne partent pas.
    pub fn encode(&self, out: &mut Vec<u8>) {
        out.clear();
        match *self {
            Self::Open(size) => {
                out.push(OPEN);
                put_size(out, size);
            }
            Self::Exchange { window, keys } => {
                out.push(EXCHANGE);
                out.extend_from_slice(&window.to_le_bytes());
                out.extend_from_slice(keys.get(..KEYS_MAX).unwrap_or(keys));
            }
            Self::Resize { window, size } => {
                out.push(RESIZE);
                out.extend_from_slice(&window.to_le_bytes());
                put_size(out, size);
            }
            Self::Close(window) => {
                out.push(CLOSE);
                out.extend_from_slice(&window.to_le_bytes());
            }
        }
    }

    /// Lit une demande ; `None` si elle s'écarte de la forme.
    #[must_use]
    pub fn decode(bytes: &'a [u8]) -> Option<Self> {
        let (code, body) = bytes.split_first()?;
        if *code == OPEN {
            return size(body).map(Self::Open);
        }
        let (window, rest) = word(body)?;
        match *code {
            EXCHANGE if rest.len() <= KEYS_MAX => Some(Self::Exchange { window, keys: rest }),
            RESIZE => size(rest).map(|size| Self::Resize { window, size }),
            CLOSE if rest.is_empty() => Some(Self::Close(window)),
            _ => None,
        }
    }
}

impl<'a> Reply<'a> {
    /// Écrit la réponse dans `out`, vidé d'abord.
    pub fn encode(&self, out: &mut Vec<u8>) {
        out.clear();
        match *self {
            Self::Opened(window) => {
                out.push(OPENED);
                out.extend_from_slice(&window.to_le_bytes());
            }
            Self::Output { ended, more, bytes } => {
                out.push(OUTPUT);
                out.push(if ended { ENDED } else { 0 } | if more { MORE } else { 0 });
                out.extend_from_slice(bytes.get(..OUTPUT_MAX).unwrap_or(bytes));
            }
            Self::Done => out.push(DONE),
            Self::Refused(why) => out.extend_from_slice(&[REFUSED, why as u8]),
        }
    }

    /// Lit une réponse ; `None` si elle s'écarte de la forme.
    #[must_use]
    pub fn decode(bytes: &'a [u8]) -> Option<Self> {
        let (code, body) = bytes.split_first()?;
        match (*code, body) {
            (OPENED, _) => match word(body)? {
                (window, []) => Some(Self::Opened(window)),
                _ => None,
            },
            (OUTPUT, [flags, bytes @ ..]) if *flags <= ENDED | MORE => Some(Self::Output {
                ended: flags & ENDED != 0,
                more: flags & MORE != 0,
                bytes,
            }),
            (DONE, []) => Some(Self::Done),
            (REFUSED, [why]) => Refusal::ALL
                .into_iter()
                .find(|r| *r as u8 == *why)
                .map(Self::Refused),
            _ => None,
        }
    }
}

/// Ce que les fenêtres de « Terminal » partagent.
#[derive(Debug, Default)]
pub struct Shells {
    /// Fenêtres dont la fermeture n'a pas eu de réponse : leur shell tient
    /// peut-être encore une place.
    orphans: RefCell<Vec<u32>>,
    /// Combien de fois les fichiers ont été verrouillés.
    locks: Cell<u32>,
    /// Shells ouverts.
    open: Cell<usize>,
}

impl Shells {
    /// Les fichiers viennent d'être verrouillés : chaque fenêtre oublie ce
    /// qu'elle montre et ferme son shell, qui a pu en garder. Rend le nombre
    /// de shells ouverts.
    pub fn lock(&self) -> usize {
        self.locks.set(self.locks.get().wrapping_add(1));
        self.open.get()
    }

    /// Redemande les fermetures restées sans réponse, chacune attendue
    /// `wait` nanosecondes au plus ; s'arrête à la première qui l'est
    /// encore. Vrai s'il n'en reste pas.
    pub fn close_orphans<W: Timed>(&self, wire: &mut W, wait: u64) -> bool {
        let (mut request, mut reply) = (Vec::new(), Vec::new());
        loop {
            let Some(window) = self.orphans.borrow().last().copied() else {
                return true;
            };
            Request::Close(window).encode(&mut request);
            // Toute réponse suffit : « inconnue » veut dire déjà fermée.
            if wire
                .exchange_within(SHELL_LABEL, &request, &mut reply, wait)
                .is_err()
            {
                return false;
            }
            self.orphans.borrow_mut().pop();
        }
    }
}

/// Un shell dans `terminald`, vu d'une fenêtre de Jaspe. Fermer la fenêtre
/// (la laisser tomber) ferme le shell.
#[derive(Debug)]
pub struct Shell<W: Timed> {
    wire: W,
    shells: Rc<Shells>,
    /// Le verrouillage déjà suivi ([`Shells::locks`]).
    locks: u32,
    window: u32,
    /// Touches que `terminald` n'a pas encore prises.
    keys: Vec<u8>,
    /// Une réponse n'est pas venue à temps : à dire à la prochaine lecture.
    silent: bool,
    ended: bool,
    /// `terminald` ne connaît plus la fenêtre, ou sa fermeture est
    /// demandée : plus rien à fermer.
    closed: bool,
    request: Vec<u8>,
    reply: Vec<u8>,
}

impl<W: Timed> Shell<W> {
    /// Ouvre une fenêtre et lance son shell. La taille est provisoire :
    /// Jaspe donne la sienne aussitôt. `shells` : ce que toutes les fenêtres
    /// partagent.
    ///
    /// # Errors
    /// Le refus de `terminald` ; [`Refusal::Silent`] s'il ne répond pas à
    /// temps.
    pub fn open(mut wire: W, shells: Rc<Shells>) -> Result<Self, Refusal> {
        if !shells.close_orphans(&mut wire, CALL_WAIT_NS) {
            return Err(Refusal::Silent);
        }
        let (mut request, mut reply) = (Vec::with_capacity(FRAME), Vec::with_capacity(FRAME));
        Request::Open(GridSize { cols: 80, rows: 24 }).encode(&mut request);
        // Sans réponse, `terminald` défait lui-même la fenêtre.
        wire.exchange_within(SHELL_LABEL, &request, &mut reply, OPEN_WAIT_NS)
            .map_err(|_| Refusal::Silent)?;
        match Reply::decode(&reply) {
            Some(Reply::Opened(window)) => {
                shells.open.set(shells.open.get() + 1);
                Ok(Self {
                    wire,
                    locks: shells.locks.get(),
                    shells,
                    window,
                    keys: Vec::new(),
                    silent: false,
                    ended: false,
                    closed: false,
                    request,
                    reply,
                })
            }
            Some(Reply::Refused(why)) => Err(why),
            _ => Err(Refusal::Launch),
        }
    }

    fn call(&mut self) -> bool {
        self.reply.clear();
        self.wire
            .exchange_within(SHELL_LABEL, &self.request, &mut self.reply, CALL_WAIT_NS)
            .is_ok()
    }

    /// Ce qui est tapé et affiché peut être une phrase secrète.
    fn wipe(&mut self) {
        gres_wipe::wipe(&mut self.request);
        gres_wipe::wipe(&mut self.reply);
    }

    /// Demande la fermeture, une fois ; sans réponse, elle sera redemandée
    /// ([`Shells::close_orphans`]).
    fn close(&mut self) {
        gres_wipe::wipe(&mut self.keys);
        self.keys.clear();
        if self.leave() {
            Request::Close(self.window).encode(&mut self.request);
            if !self.call() {
                self.shells.orphans.borrow_mut().push(self.window);
            }
        }
    }

    /// `terminald` n'a pas répondu à temps : la fermeture est laissée à
    /// [`Shells::close_orphans`], sans attendre une seconde fois ici.
    fn give_up(&mut self) {
        self.silent = true;
        if self.leave() {
            self.shells.orphans.borrow_mut().push(self.window);
        }
    }

    /// Le shell ne compte plus parmi les ouverts ; faux si c'était déjà fait.
    fn leave(&mut self) -> bool {
        let open = !core::mem::replace(&mut self.closed, true);
        if open {
            self.shells
                .open
                .set(self.shells.open.get().saturating_sub(1));
        }
        open
    }

    /// `terminald` ne connaît plus la fenêtre : il a été relancé, et son
    /// numéro peut resservir ; ne plus rien lui en dire.
    fn forgotten(&mut self) {
        self.ended = true;
        self.leave();
    }
}

impl<W: Timed> TermSession for Shell<W> {
    fn read(&mut self, out: &mut Vec<u8>, max: usize) {
        if self.locks != self.shells.locks.get() {
            self.locks = self.shells.locks.get();
            self.close();
            self.ended = true;
            out.extend_from_slice(LOCKED_TEXT);
            return;
        }
        let mut left = max;
        // Une réponse entière doit tenir dans ce que Jaspe prend encore.
        while !self.ended && !self.silent && left >= OUTPUT_MAX {
            let sent = self.keys.len().min(KEYS_MAX);
            let keys = self.keys.get(..sent).unwrap_or_default();
            Request::Exchange {
                window: self.window,
                keys,
            }
            .encode(&mut self.request);
            if !self.call() {
                self.wipe();
                self.give_up();
                break;
            }
            let Some(Reply::Output { ended, more, bytes }) = Reply::decode(&self.reply) else {
                self.wipe();
                self.forgotten();
                break;
            };
            out.extend_from_slice(bytes);
            left -= bytes.len();
            self.ended = ended;
            self.wipe();
            let left = shift_out(&mut self.keys, sent);
            self.keys.truncate(left);
            if !more && self.keys.is_empty() {
                break;
            }
        }
        if self.silent && !self.ended {
            self.ended = true;
            out.extend_from_slice(SILENT_TEXT);
        }
    }

    fn write(&mut self, bytes: &[u8]) {
        let room = PENDING_MAX.saturating_sub(self.keys.len());
        let bytes = bytes.get(..room).unwrap_or(bytes);
        let len = self.keys.len() + bytes.len();
        if len > self.keys.capacity() {
            // Grandir ici : le tas garderait l'ancienne copie telle quelle.
            let mut grown = Vec::with_capacity(len.next_power_of_two());
            grown.extend_from_slice(&self.keys);
            gres_wipe::wipe(&mut self.keys);
            self.keys = grown;
        }
        self.keys.extend_from_slice(bytes);
    }

    fn resize(&mut self, size: GridSize) {
        if self.ended || self.silent || size.cols == 0 || size.rows == 0 {
            return;
        }
        Request::Resize {
            window: self.window,
            size,
        }
        .encode(&mut self.request);
        if !self.call() {
            self.give_up();
        }
    }

    fn ended(&self) -> bool {
        self.ended
    }
}

impl<W: Timed> Drop for Shell<W> {
    fn drop(&mut self) {
        self.close();
    }
}

/// Ôte les `n` premiers octets de `bytes` : le reste passe devant, ce qu'il
/// laisse derrière est effacé ; rend sa longueur.
fn shift_out(bytes: &mut [u8], n: usize) -> usize {
    let n = n.min(bytes.len());
    let left = bytes.len() - n;
    bytes.copy_within(n.., 0);
    gres_wipe::wipe(bytes.get_mut(left..).unwrap_or_default());
    left
}

/// Le journal du système, puis une phrase qui dit pourquoi il n'y a pas de
/// shell.
pub struct Fallback {
    said: Vec<u8>,
    journal: Box<dyn TermSession>,
}

impl core::fmt::Debug for Fallback {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("Fallback").finish_non_exhaustive()
    }
}

impl Fallback {
    /// `journal`, puis la phrase de `why`.
    #[must_use]
    pub fn new(why: Refusal, journal: Box<dyn TermSession>) -> Self {
        let mut said = Vec::from(b"\r\n");
        said.extend_from_slice(why.text().as_bytes());
        said.extend_from_slice(
            "\r\nCette fenêtre montre le journal du système, en lecture seule.\r\n\r\n".as_bytes(),
        );
        Self { said, journal }
    }
}

impl TermSession for Fallback {
    fn read(&mut self, out: &mut Vec<u8>, max: usize) {
        let before = out.len();
        self.journal.read(out, max);
        // Moins que demandé : l'historique est lu. La phrase vient après
        // lui, sans quoi il la chasserait de l'écran dès l'ouverture.
        if out.len() - before < max {
            out.append(&mut self.said);
        }
    }

    fn write(&mut self, bytes: &[u8]) {
        self.journal.write(bytes);
    }

    fn resize(&mut self, size: GridSize) {
        self.journal.resize(size);
    }

    fn ended(&self) -> bool {
        self.journal.ended()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::collections::VecDeque;
    use alloc::vec;

    const SIZE: GridSize = GridSize {
        cols: 100,
        rows: 30,
    };

    #[test]
    fn every_request_and_reply_reads_back_the_same() {
        let mut out = Vec::new();
        let long = [7; KEYS_MAX];
        for request in [
            Request::Open(SIZE),
            Request::Exchange {
                window: 9,
                keys: &long,
            },
            Request::Exchange {
                window: 9,
                keys: b"",
            },
            Request::Resize {
                window: u32::MAX,
                size: SIZE,
            },
            Request::Close(3),
        ] {
            request.encode(&mut out);
            assert!(out.len() <= FRAME);
            assert_eq!(Request::decode(&out), Some(request));
        }
        let long = [8; OUTPUT_MAX];
        let mut replies = vec![
            Reply::Opened(4),
            Reply::Done,
            Reply::Output {
                ended: true,
                more: false,
                bytes: b"",
            },
            Reply::Output {
                ended: false,
                more: true,
                bytes: &long,
            },
        ];
        replies.extend(Refusal::ALL.map(Reply::Refused));
        for reply in replies {
            reply.encode(&mut out);
            assert!(out.len() <= FRAME);
            assert_eq!(Reply::decode(&out), Some(reply));
        }
    }

    #[test]
    fn malformed_messages_are_refused() {
        for bytes in [
            &[][..],
            &[0],
            &[OPEN],
            &[OPEN, 80, 0, 0, 0],
            &[OPEN, 80, 0, 24, 0, 0],
            &[EXCHANGE, 1, 0, 0],
            &[RESIZE, 1, 0, 0, 0, 80, 0],
            &[CLOSE, 1, 0, 0, 0, 0],
            &[9, 1, 0, 0, 0],
        ] {
            assert_eq!(Request::decode(bytes), None, "{bytes:?}");
        }
        for bytes in [
            &[][..],
            &[OPENED, 1],
            &[OPENED, 1, 0, 0, 0, 0],
            &[OUTPUT],
            &[OUTPUT, 4],
            &[DONE, 0],
            &[REFUSED],
            &[REFUSED, 0],
            // [`Refusal::Silent`] ne voyage pas.
            &[REFUSED, 6],
        ] {
            assert_eq!(Reply::decode(bytes), None, "{bytes:?}");
        }
    }

    /// Un `terminald` d'essai : note les demandes, rend les réponses
    /// données, puis ne répond plus.
    #[derive(Clone, Default)]
    struct Script {
        asked: Rc<RefCell<Vec<Vec<u8>>>>,
        replies: Rc<RefCell<VecDeque<Vec<u8>>>>,
        /// Ce que chaque demande était prête à attendre.
        waits: Rc<RefCell<Vec<u64>>>,
    }

    impl Script {
        fn then(self, reply: Reply<'_>) -> Self {
            let mut bytes = Vec::new();
            reply.encode(&mut bytes);
            self.replies.borrow_mut().push_back(bytes);
            self
        }
    }

    impl Timed for Script {
        fn exchange_within(
            &mut self,
            label: u32,
            request: &[u8],
            reply: &mut Vec<u8>,
            wait: u64,
        ) -> Result<(), Unanswered> {
            assert_eq!(label, SHELL_LABEL);
            self.waits.borrow_mut().push(wait);
            self.asked.borrow_mut().push(request.to_vec());
            *reply = self.replies.borrow_mut().pop_front().ok_or(Unanswered)?;
            Ok(())
        }
    }

    const fn output(bytes: &[u8], more: bool, ended: bool) -> Reply<'_> {
        Reply::Output { ended, more, bytes }
    }

    #[test]
    fn keys_go_out_and_the_output_comes_back_whole() {
        let wire = Script::default()
            .then(Reply::Opened(5))
            .then(output(b"silex$ ", true, false))
            .then(output(b"ok", false, false))
            .then(output(b"", false, true));
        let mut shell = Shell::open(wire.clone(), Rc::default()).unwrap();
        shell.write(&[b'a'; KEYS_MAX + 1]);
        let mut out = Vec::new();
        shell.read(&mut out, 64 << 10);
        assert_eq!(out, b"silex$ ok");
        assert!(!shell.ended());
        {
            let asked = wire.asked.borrow();
            assert_eq!(
                Request::decode(&asked[1]),
                Some(Request::Exchange {
                    window: 5,
                    keys: &[b'a'; KEYS_MAX]
                })
            );
            assert_eq!(
                Request::decode(&asked[2]),
                Some(Request::Exchange {
                    window: 5,
                    keys: b"a"
                })
            );
        }
        shell.read(&mut out, 64 << 10);
        assert!(shell.ended());
        let before = wire.asked.borrow().len();
        shell.read(&mut out, 64 << 10);
        assert_eq!(
            wire.asked.borrow().len(),
            before,
            "fini : plus rien demandé"
        );
        drop(shell);
        assert_eq!(
            wire.asked
                .borrow()
                .last()
                .map(|b| Request::decode(b).unwrap() == Request::Close(5)),
            Some(true)
        );
    }

    /// Les octets ôtés du début ne laissent pas de copie derrière la fin.
    #[test]
    fn what_is_taken_from_the_front_leaves_no_copy_behind() {
        let mut keys = *b"phrase secrete";
        let left = shift_out(&mut keys, 7);
        assert_eq!((left, &keys), (7, b"secrete\0\0\0\0\0\0\0"));
        assert_eq!(shift_out(&mut keys, 99), 0);
        assert_eq!(keys, [0; 14]);
    }

    /// Jamais plus que ce que Jaspe prend : le reste attend chez
    /// `terminald`.
    #[test]
    fn a_read_never_gives_more_than_asked() {
        let mut wire = Script::default().then(Reply::Opened(1));
        for _ in 0..10 {
            wire = wire.then(output(&[b'x'; OUTPUT_MAX], true, false));
        }
        let mut shell = Shell::open(wire, Rc::default()).unwrap();
        let mut out = Vec::new();
        shell.read(&mut out, 1000);
        assert!(out.len() <= 1000 && out.len() >= 1000 - OUTPUT_MAX);
        assert!(!shell.ended());
    }

    fn closes(wire: &Script) -> Vec<u32> {
        let asked = wire.asked.borrow();
        asked
            .iter()
            .filter_map(|b| match Request::decode(b) {
                Some(Request::Close(window)) => Some(window),
                _ => None,
            })
            .collect()
    }

    /// Un `terminald` muet n'est attendu qu'une fois par fenêtre, le temps
    /// dit ; la fenêtre le dit, et l'ouverture suivante dit pourquoi elle
    /// n'a pas de shell.
    #[test]
    fn a_silent_service_is_waited_for_once_and_the_window_says_so() {
        let wire = Script::default().then(Reply::Opened(1));
        let shells = Rc::<Shells>::default();
        let mut shell = Shell::open(wire.clone(), Rc::clone(&shells)).unwrap();
        let mut out = Vec::new();
        shell.resize(SIZE);
        assert!(!shell.ended(), "la phrase d'abord");
        shell.read(&mut out, 4096);
        shell.resize(SIZE);
        shell.read(&mut out, 4096);
        let text = core::str::from_utf8(&out).unwrap();
        assert_eq!(text.matches("ne répond pas").count(), 1, "{text}");
        assert!(shell.ended());
        assert_eq!(*wire.waits.borrow(), [OPEN_WAIT_NS, CALL_WAIT_NS]);
        // La fenêtre reste à l'écran, mais son shell est à fermer dès
        // maintenant, sans autre attente, et une seule fois.
        let mut back = Script::default().then(Reply::Done);
        assert!(shells.close_orphans(&mut back, 5));
        assert_eq!((closes(&back), shells.lock()), (vec![1], 0));
        drop(shell);
        assert!(closes(&wire).is_empty());
        // De même quand c'est une lecture qui reste sans réponse.
        let wire = Script::default().then(Reply::Opened(2));
        let mut shell = Shell::open(wire, Rc::clone(&shells)).unwrap();
        shell.read(&mut out, 4096);
        let mut back = Script::default().then(Reply::Done);
        assert!(shells.close_orphans(&mut back, 5));
        assert_eq!(closes(&back), [2]);

        let refused = Shell::open(Script::default(), Rc::default()).map(|_| ());
        assert_eq!(refused, Err(Refusal::Silent));
        assert!(Refusal::Silent.text().contains("ne répond pas"));
        let wire = Script::default().then(Reply::Refused(Refusal::NoShell));
        assert_eq!(
            Shell::open(wire, Rc::default()).map(|_| ()),
            Err(Refusal::NoShell)
        );
    }

    /// Une fermeture sans réponse est redemandée avant la fenêtre suivante,
    /// qui ne s'ouvre pas tant que le service se tait.
    #[test]
    fn an_unanswered_close_is_asked_again() {
        let shells = Rc::<Shells>::default();
        let lost = Script::default().then(Reply::Opened(7));
        drop(Shell::open(lost, Rc::clone(&shells)).unwrap());
        let silent = Script::default();
        let refused = Shell::open(silent.clone(), Rc::clone(&shells)).map(|_| ());
        assert_eq!(refused, Err(Refusal::Silent));
        assert_eq!((closes(&silent), silent.asked.borrow().len()), (vec![7], 1));
        let mut back = Script::default().then(Reply::Refused(Refusal::Unknown));
        assert!(shells.close_orphans(&mut back, 5));
        assert_eq!((closes(&back), &*back.waits.borrow()), (vec![7], &vec![5]));
        assert!(shells.close_orphans(&mut back, 5));
        assert_eq!(closes(&back), [7], "fermée : plus redemandée");
    }

    /// `terminald` relancé ne connaît plus la fenêtre : elle finit, et son
    /// numéro, qui peut resservir, n'est plus fermé.
    #[test]
    fn a_window_the_service_forgot_is_never_closed_again() {
        let wire = Script::default()
            .then(Reply::Opened(1))
            .then(Reply::Refused(Refusal::Unknown));
        let mut shell = Shell::open(wire.clone(), Rc::default()).unwrap();
        shell.read(&mut Vec::new(), 4096);
        assert!(shell.ended());
        drop(shell);
        assert!(closes(&wire).is_empty());
    }

    /// Fichiers verrouillés : le shell est fermé, une fois, et la fenêtre
    /// efface ce qu'elle montrait, même si son shell avait déjà fini.
    #[test]
    fn locking_the_files_closes_the_shells_and_clears_their_windows() {
        let shells = Rc::<Shells>::default();
        let wire = Script::default()
            .then(Reply::Opened(3))
            .then(output(b"secret", false, true))
            .then(Reply::Done);
        let mut shell = Shell::open(wire.clone(), Rc::clone(&shells)).unwrap();
        shell.read(&mut Vec::new(), 4096);
        assert_eq!(shells.lock(), 1);
        let mut out = Vec::new();
        shell.read(&mut out, 4096);
        assert_eq!(out, LOCKED_TEXT);
        assert!(shell.ended());
        out.clear();
        shell.read(&mut out, 4096);
        drop(shell);
        assert!(out.is_empty());
        assert_eq!((closes(&wire), shells.lock()), (vec![3], 0));
        // Ouvert après le verrouillage : rien à oublier.
        let wire = Script::default()
            .then(Reply::Opened(4))
            .then(output(b"silex$ ", false, false));
        let mut later = Shell::open(wire, shells).unwrap();
        later.read(&mut out, 4096);
        assert_eq!(out, b"silex$ ");
    }

    #[test]
    fn without_a_shell_the_window_shows_the_journal_then_says_why() {
        struct Lines(VecDeque<&'static [u8]>);
        impl TermSession for Lines {
            fn read(&mut self, out: &mut Vec<u8>, _: usize) {
                out.extend_from_slice(self.0.pop_front().unwrap_or_default());
            }
            fn write(&mut self, _: &[u8]) {}
            fn resize(&mut self, _: GridSize) {}
            fn ended(&self) -> bool {
                false
            }
        }
        // Un historique lu en deux fois (la première emplit la demande),
        // puis une ligne neuve : la phrase vient après l'historique, sinon
        // il la chasse de l'écran dès l'ouverture.
        let journal: [&[u8]; 3] = [b"init: ok\r\n", b"fs: ok\r\n", b"ps2: ok\r\n"];
        let mut window = Fallback::new(Refusal::NoShell, Box::new(Lines(journal.into())));
        let mut out = Vec::new();
        for _ in 0..4 {
            window.read(&mut out, 10);
        }
        let text = core::str::from_utf8(&out).unwrap();
        let (history, after) = text
            .split_once("Cette image de Silex ne contient pas")
            .unwrap();
        assert_eq!(history, "init: ok\r\nfs: ok\r\n\r\n");
        assert_eq!(after.matches("lecture seule").count(), 1);
        assert!(after.ends_with("\r\n\r\nps2: ok\r\n"));
    }
}
