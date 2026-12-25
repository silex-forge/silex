//! Le shell dans une fenêtre de « Terminal » : le protocole entre le bureau
//! et `terminald`, et la session que Jaspe lit et écrit.
//!
//! Le bureau ne lance rien et ne tient ni l'image de démarrage ni le
//! pseudo-terminal : il demande une fenêtre à `terminald`, lui donne ce qui
//! est tapé, en reçoit ce que le shell affiche. Chaque échange tient dans
//! un message (256 octets) et a son échéance ([`Timed`]) : un `terminald`
//! qui ne répond plus arrête ses fenêtres, pas le bureau.
//!
//! Les fermetures, elles, n'attendent jamais : une fenêtre fermée ou un
//! verrouillage les note dans [`Shells`], et un autre fil les fait
//! ([`Shells::bury`]). Le bureau n'en lit que l'avancement.
//!
//! Au verrouillage des fichiers, c'est Jaspe (0.78.2) qui laisse tomber la
//! session de chaque fenêtre, donc ferme son shell, une fois, et qui en
//! redemande une neuve à l'ouverture. Ce module ne le fait pas une seconde
//! fois fenêtre par fenêtre : il coupe toutes les sessions d'un coup
//! ([`Shells::cut`]), les fait tuer ensemble, et n'offre un shell que sur un
//! volume lu ouvert, les précédents morts ([`start`], [`Waiting`]).

use alloc::boxed::Box;
use alloc::vec::Vec;
use core::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};

use jaspe_bureau::terminal::{GridSize, TermSession};
use jaspe_bureau::{KeyState, KeysError};

use crate::octets::Unanswered;

/// Taille d'une fenêtre, en cases.
pub type Size = GridSize;

/// Étiquette du protocole de `terminald` : « TM », version 2.
pub const SHELL_LABEL: u32 = 0x544D_0002;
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

/// Les fichiers qu'un shell reçoit : ceux que le bureau montre, c'est lui qui
/// le dit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Volume {
    /// Ceux en mémoire.
    Memory = 1,
    /// Ceux de la partition, que `terminald` vérifie ouverte.
    Partition = 2,
}

/// Ce que le bureau demande.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Request<'a> {
    /// Une fenêtre neuve, son shell lancé.
    Open(GridSize, Volume),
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
    /// La fenêtre est fermée : son shell est tué. [`Reply::Done`] veut dire
    /// qu'il est mort ; [`Refusal::Alive`], qu'il faut redemander.
    Close(u32),
    /// Toutes les fenêtres sont fermées, celles dont l'ouverture n'a pas été
    /// entendue comprises. [`Reply::Done`] : plus aucun shell ne vit.
    CloseAll,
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
    /// Le shell d'une fenêtre fermée n'est pas encore mort.
    Alive = 7,
    /// Le volume demandé n'est pas ouvert, ou rien ne le dit.
    Locked = 8,
}

impl Refusal {
    /// Ceux que `terminald` envoie.
    const ALL: [Self; 7] = [
        Self::BadRequest,
        Self::Unknown,
        Self::Full,
        Self::NoShell,
        Self::Launch,
        Self::Alive,
        Self::Locked,
    ];

    /// Ce que la fenêtre écrit avant de montrer le journal du système.
    #[must_use]
    pub const fn text(self) -> &'static str {
        match self {
            Self::NoShell => "Cette image de Silex ne contient pas de shell.",
            Self::Full => "Trop de terminaux ouverts : fermez-en un pour lancer un autre shell.",
            Self::Alive => "Un shell précédent n'a pas fini de s'arrêter.",
            Self::Locked => "Vos fichiers sont verrouillés.",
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
const CLOSE_ALL: u8 = 5;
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
            Self::Open(size, volume) => {
                out.push(OPEN);
                out.push(volume as u8);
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
            Self::CloseAll => out.push(CLOSE_ALL),
        }
    }

    /// Lit une demande ; `None` si elle s'écarte de la forme.
    #[must_use]
    pub fn decode(bytes: &'a [u8]) -> Option<Self> {
        let (code, body) = bytes.split_first()?;
        if *code == OPEN {
            let (volume, body) = body.split_first()?;
            let volume = [Volume::Memory, Volume::Partition]
                .into_iter()
                .find(|v| *v as u8 == *volume)?;
            return size(body).map(|size| Self::Open(size, volume));
        }
        if bytes == [CLOSE_ALL] {
            return Some(Self::CloseAll);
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

/// Une fermeture est-elle acquise ? Le shell est mort, ou `terminald` ne
/// connaît pas la fenêtre. Un refus, une réponse illisible ou une autre
/// réponse n'en disent rien : à redemander.
fn closed(reply: &[u8]) -> bool {
    matches!(
        Reply::decode(reply),
        Some(Reply::Done | Reply::Refused(Refusal::Unknown))
    )
}

/// Fermetures d'une seule fenêtre en attente, au plus : `terminald` n'a que
/// deux shells, et aucun n'est lancé tant qu'il en reste une.
const ORPHANS: usize = 16;
/// Ce qu'une place d'[`Shells::orphans`] porte en plus du numéro quand elle
/// est prise.
const TAKEN: u64 = 1 << 32;

/// Ce que partagent les fenêtres de « Terminal », et le fil qui ferme leurs
/// shells ([`Shells::bury`]). Le bureau note ce qui doit mourir et lit où cela
/// en est ; rien ici n'attend.
#[derive(Debug)]
pub struct Shells {
    /// Fenêtres dont la fermeture n'est pas acquise : leur shell vit
    /// peut-être encore. Zéro : place libre.
    orphans: [AtomicU64; ORPHANS],
    /// Un shell a pu être lancé depuis la dernière coupure.
    launched: AtomicBool,
    /// Combien de fois la mort de tous a été demandée.
    asked: AtomicU32,
    /// La dernière de ces demandes que `terminald` a acquittée. Un acquittement
    /// ne vaut que pour la demande lue avant de l'appeler.
    dead: AtomicU32,
    /// Depuis quand (ns) cet acquittement est attendu, d'après
    /// [`Shells::stuck`] ; zéro : pas encore relevé.
    since: AtomicU64,
    /// `terminald` n'a pas répondu au dernier essai.
    silent: AtomicBool,
    /// Coupures depuis le démarrage : une session ouverte sous une autre
    /// valeur est coupée.
    epoch: AtomicU32,
    /// Réveille le fil qui ferme.
    wake: fn(),
}

/// Ce qu'une fermeture qui dure retient.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stuck {
    /// Après un verrouillage : le volume reste fermé.
    Volume,
    /// Une seule fenêtre fermée : aucun autre shell n'est lancé, les fichiers
    /// restent ouverts.
    Window,
}

/// Ce que l'acquittement tarde avant qu'on le dise (ns).
pub const STUCK_NS: u64 = 2_000_000_000;
/// Ce que le fil attend avant de redemander une fermeture (ns).
pub const BURY_AGAIN_NS: u64 = 250_000_000;

impl Default for Shells {
    fn default() -> Self {
        Self::new(|| {})
    }
}

impl Shells {
    /// Aucun shell ; `wake` réveille le fil qui appelle [`Shells::bury`].
    #[must_use]
    pub const fn new(wake: fn()) -> Self {
        Self {
            orphans: [const { AtomicU64::new(0) }; ORPHANS],
            launched: AtomicBool::new(false),
            asked: AtomicU32::new(0),
            dead: AtomicU32::new(0),
            since: AtomicU64::new(0),
            silent: AtomicBool::new(false),
            epoch: AtomicU32::new(0),
            wake,
        }
    }

    /// Une fermeture va être demandée. Les précédentes acquises, son attente
    /// est neuve, que le bureau l'ait relevé ou non.
    fn begin(&self) {
        if self.settled() {
            self.since.store(0, Ordering::Relaxed);
        }
    }

    /// Coupe toutes les sessions : dès maintenant, rien de tapé ne part vers
    /// un shell et rien n'en vient. Leur mort est demandée, pas attendue.
    pub fn cut(&self) {
        self.begin();
        self.epoch.fetch_add(1, Ordering::Relaxed);
        if self.launched.swap(false, Ordering::Relaxed) {
            self.asked.fetch_add(1, Ordering::Release);
        }
        (self.wake)();
    }

    /// Des shells coupés ne sont pas acquittés morts ; aucun autre n'est
    /// lancé d'ici là.
    #[must_use]
    pub fn closing(&self) -> bool {
        self.asked.load(Ordering::Relaxed) != self.dead.load(Ordering::Acquire)
    }

    /// Toute fermeture demandée est acquise.
    #[must_use]
    pub fn settled(&self) -> bool {
        !self.closing() && self.orphans.iter().all(|o| o.load(Ordering::Acquire) == 0)
    }

    /// Cela dure : à dire. `now` : l'heure du bureau (ns), qui le demande à
    /// chaque tour ; le fil qui ferme n'y est pour rien, même arrêté.
    #[must_use]
    pub fn stuck(&self, now: u64) -> Option<Stuck> {
        if self.settled() {
            self.since.store(0, Ordering::Relaxed);
            return None;
        }
        let since = self.since.load(Ordering::Relaxed);
        if since == 0 {
            self.since.store(now.max(1), Ordering::Relaxed);
        }
        let late = since != 0 && now.saturating_sub(since) >= STUCK_NS;
        late.then_some(if self.closing() {
            Stuck::Volume
        } else {
            Stuck::Window
        })
    }

    /// Note que la fenêtre `window` est à fermer. Plus de place : tous le sont.
    fn orphan(&self, window: u32) {
        self.begin();
        let taken = TAKEN | u64::from(window);
        let free = |slot: &&AtomicU64| {
            slot.compare_exchange(0, taken, Ordering::Release, Ordering::Relaxed)
                .is_ok()
        };
        if self.orphans.iter().find(free).is_none() {
            self.cut();
        }
        (self.wake)();
    }

    /// Un tour du fil qui ferme les shells, seul à l'appeler : fait tuer tous
    /// ceux d'avant une coupure, sinon redemande, chacune une fois, les
    /// fermetures qui ne sont pas acquises. Chaque réponse est attendue `wait`
    /// nanosecondes au plus. Vrai si plus rien n'est à fermer.
    pub fn bury<W: Timed>(&self, wire: &mut W, wait: u64) -> bool {
        let (mut request, mut reply) = (Vec::new(), Vec::new());
        let mut ask = |asked: Request<'_>, reply: &mut Vec<u8>| {
            asked.encode(&mut request);
            reply.clear();
            let heard = wire
                .exchange_within(SHELL_LABEL, &request, reply, wait)
                .is_ok();
            self.silent.store(!heard, Ordering::Relaxed);
            heard
        };
        let asked = self.asked.load(Ordering::Acquire);
        if asked != self.dead.load(Ordering::Relaxed) {
            if ask(Request::CloseAll, &mut reply) && Reply::decode(&reply) == Some(Reply::Done) {
                // Avant de le publier : aucun shell n'est lancé d'ici là.
                for slot in &self.orphans {
                    slot.store(0, Ordering::Relaxed);
                }
                self.dead.store(asked, Ordering::Release);
            }
            return self.settled();
        }
        for slot in &self.orphans {
            let taken = slot.load(Ordering::Acquire);
            let Ok(window) = u32::try_from(taken & !TAKEN) else {
                continue;
            };
            if taken == 0 {
                continue;
            }
            if !ask(Request::Close(window), &mut reply) {
                break;
            }
            if closed(&reply) {
                slot.store(0, Ordering::Release);
            }
        }
        self.settled()
    }
}

/// Ce qu'une fenêtre de « Terminal » reçoit.
#[derive(Debug)]
pub enum Session<W: Timed> {
    /// Un shell.
    Shell(Shell<W>),
    /// Pas maintenant : volume pas lu ouvert, ou shell précédent pas encore
    /// mort. À redemander ([`Waiting`]).
    Waiting,
    /// `terminald` a refusé.
    Refused(Refusal),
}

/// Lance le shell d'une fenêtre si le volume est lu ouvert (`state` ; `None` :
/// les fichiers du bureau sont en mémoire, ceux du shell aussi), et le relit
/// une fois le shell lancé : fermé entre-temps, le shell l'est aussi. Tout
/// autre état, illisible ou service des clés occupé, vaut fermé ; `terminald`
/// revoit lui-même le volume juste avant de lancer. `state` ne fait que lire
/// ([`crate::relay::state`]) : couper les autres shells sur une lecture manquée
/// revient au relevé de Jaspe, qui le dit aux fenêtres.
pub fn start<W: Timed>(
    state: Option<&dyn Fn() -> Result<KeyState, KeysError>>,
    wire: W,
    shells: &'static Shells,
) -> Session<W> {
    let open = || {
        let read =
            |state: &dyn Fn() -> _| matches!(state(), Ok(KeyState::Clear | KeyState::Unlocked));
        !shells.closing() && state.is_none_or(read)
    };
    if !open() {
        return Session::Waiting;
    }
    let volume = if state.is_some() {
        Volume::Partition
    } else {
        Volume::Memory
    };
    match Shell::open(wire, shells, volume) {
        Ok(shell) if open() => Session::Shell(shell),
        Ok(_) | Err(Refusal::Alive | Refusal::Locked) => Session::Waiting,
        Err(why) => Session::Refused(why),
    }
}

/// Un shell dans `terminald`, vu d'une fenêtre de Jaspe. Fermer la fenêtre
/// (la laisser tomber) fait fermer le shell, sans attendre.
#[derive(Debug)]
pub struct Shell<W: Timed> {
    wire: W,
    shells: &'static Shells,
    window: u32,
    /// Touches que `terminald` n'a pas encore prises.
    keys: Vec<u8>,
    /// Une réponse n'est pas venue à temps : à dire à la prochaine lecture.
    silent: bool,
    ended: bool,
    /// `terminald` ne connaît plus la fenêtre, ou sa fermeture est
    /// demandée : plus rien à fermer.
    closed: bool,
    /// [`Shells::epoch`] à l'ouverture.
    epoch: u32,
    /// Sortie reçue que la fenêtre n'avait pas la place de prendre, au plus
    /// une réponse.
    left: Vec<u8>,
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
    /// temps. Des shells restent à fermer : rien n'est demandé,
    /// [`Refusal::Alive`], ou [`Refusal::Silent`] s'il s'est tu.
    pub fn open(mut wire: W, shells: &'static Shells, volume: Volume) -> Result<Self, Refusal> {
        if !shells.settled() {
            return Err(if shells.silent.load(Ordering::Relaxed) {
                Refusal::Silent
            } else {
                Refusal::Alive
            });
        }
        let (mut request, mut reply) = (Vec::with_capacity(FRAME), Vec::with_capacity(FRAME));
        Request::Open(GridSize { cols: 80, rows: 24 }, volume).encode(&mut request);
        shells.launched.store(true, Ordering::Relaxed);
        // Sans réponse, `terminald` défait lui-même la fenêtre.
        wire.exchange_within(SHELL_LABEL, &request, &mut reply, OPEN_WAIT_NS)
            .map_err(|_| Refusal::Silent)?;
        match Reply::decode(&reply) {
            Some(Reply::Opened(window)) => {
                let epoch = shells.epoch.load(Ordering::Relaxed);
                Ok(Self {
                    wire,
                    shells,
                    window,
                    keys: Vec::new(),
                    silent: false,
                    ended: false,
                    closed: false,
                    epoch,
                    left: Vec::new(),
                    request,
                    reply,
                })
            }
            Some(Reply::Refused(why)) => Err(why),
            _ => Err(Refusal::Launch),
        }
    }

    /// Le volume a été verrouillé depuis l'ouverture : plus rien ne va au
    /// shell ni n'en vient, sans attendre que Jaspe ferme la fenêtre. La
    /// session ne se dit pas finie : Jaspe n'en redemanderait pas une neuve.
    fn cut(&mut self) -> bool {
        let cut = self.epoch != self.shells.epoch.load(Ordering::Relaxed);
        if cut {
            gres_wipe::wipe(&mut self.keys);
            self.keys.clear();
            gres_wipe::wipe(&mut self.left);
            self.left.clear();
        }
        cut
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

    /// Fait fermer le shell, une fois, sans attendre ([`Shells::bury`]).
    fn close(&mut self) {
        gres_wipe::wipe(&mut self.keys);
        self.keys.clear();
        gres_wipe::wipe(&mut self.left);
        // Coupée, elle est de celles qui sont tuées ensemble.
        if self.leave() && !self.cut() {
            self.shells.orphan(self.window);
        }
    }

    /// `terminald` n'a pas répondu à temps, ou rien de lisible : son shell est
    /// à fermer dès maintenant.
    fn give_up(&mut self) {
        self.silent = true;
        if self.leave() {
            self.shells.orphan(self.window);
        }
    }

    /// La fermeture est l'affaire de l'appelant ; faux si elle l'était déjà.
    const fn leave(&mut self) -> bool {
        !core::mem::replace(&mut self.closed, true)
    }

    /// `terminald` ne connaît plus la fenêtre : il a été relancé, et son
    /// numéro peut resservir ; ne plus rien lui en dire.
    fn forgotten(&mut self) {
        self.ended = true;
        self.leave();
    }
}

impl<W: Timed> TermSession for Shell<W> {
    fn read(&mut self, out: &mut [u8]) -> usize {
        if self.cut() {
            return 0;
        }
        let mut at = give(&mut self.left, out);
        while at < out.len() && !self.ended && !self.silent {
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
            let (ended, more, bytes) = match Reply::decode(&self.reply) {
                Some(Reply::Output { ended, more, bytes }) => (ended, more, bytes),
                Some(Reply::Refused(Refusal::Unknown)) => {
                    self.wipe();
                    self.forgotten();
                    break;
                }
                // Le shell vit peut-être encore : la fermeture reste due.
                _ => {
                    self.wipe();
                    self.give_up();
                    break;
                }
            };
            self.left.reserve_exact(OUTPUT_MAX);
            self.left.extend_from_slice(bytes);
            self.ended = ended;
            self.wipe();
            let kept = shift_out(&mut self.keys, sent);
            self.keys.truncate(kept);
            at += give(&mut self.left, out.get_mut(at..).unwrap_or_default());
            if !more && self.keys.is_empty() {
                break;
            }
        }
        if self.silent && !self.ended {
            self.ended = true;
            self.left.extend_from_slice(SILENT_TEXT);
            at += give(&mut self.left, out.get_mut(at..).unwrap_or_default());
        }
        at
    }

    fn write(&mut self, bytes: &[u8]) {
        if self.cut() {
            return;
        }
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
        if self.cut() || self.ended || self.silent || size.cols == 0 || size.rows == 0 {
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

    /// Fini une fois sa dernière sortie prise.
    fn ended(&self) -> bool {
        self.ended && self.left.is_empty()
    }
}

impl<W: Timed> Drop for Shell<W> {
    fn drop(&mut self) {
        self.close();
    }
}

/// Passe à `out` ce qui y tient du début de `left`, l'en efface, et rend
/// combien.
fn give(left: &mut Vec<u8>, out: &mut [u8]) -> usize {
    let n = left.len().min(out.len());
    for (to, from) in out.iter_mut().zip(left.iter()) {
        *to = *from;
    }
    let kept = shift_out(left, n);
    left.truncate(kept);
    n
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

/// La session d'une fenêtre qui attend son shell ([`Session::Waiting`]) :
/// `again`, rappelée à chaque lecture (à elle d'espacer ses essais), rend la
/// session définitive. Jaspe n'en redemande une qu'au passage du volume de
/// fermé à ouvert, qu'une attente plus brève ne montre pas.
pub struct Waiting<A> {
    again: A,
    session: Option<Box<dyn TermSession>>,
    size: Option<GridSize>,
}

impl<A> core::fmt::Debug for Waiting<A> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("Waiting").finish_non_exhaustive()
    }
}

impl<A: FnMut() -> Option<Box<dyn TermSession>>> Waiting<A> {
    /// Attend que `again` rende une session.
    pub const fn new(again: A) -> Self {
        Self {
            again,
            session: None,
            size: None,
        }
    }
}

impl<A: FnMut() -> Option<Box<dyn TermSession>>> TermSession for Waiting<A> {
    fn read(&mut self, out: &mut [u8]) -> usize {
        if self.session.is_none() {
            self.session = (self.again)();
            if let (Some(session), Some(size)) = (&mut self.session, self.size) {
                session.resize(size);
            }
        }
        self.session.as_mut().map_or(0, |s| s.read(out))
    }

    /// Rien n'est gardé de ce qui est tapé avant le shell.
    fn write(&mut self, bytes: &[u8]) {
        if let Some(session) = &mut self.session {
            session.write(bytes);
        }
    }

    fn resize(&mut self, size: GridSize) {
        self.size = Some(size);
        if let Some(session) = &mut self.session {
            session.resize(size);
        }
    }

    fn ended(&self) -> bool {
        self.session.as_ref().is_some_and(|s| s.ended())
    }

    fn shows_volume(&self) -> bool {
        self.session.as_ref().is_none_or(|s| s.shows_volume())
    }
}

/// Le journal du système, puis une phrase qui dit pourquoi il n'y a pas de
/// shell.
pub struct Fallback {
    said: Vec<u8>,
    /// La phrase est commencée.
    saying: bool,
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
        Self {
            said,
            saying: false,
            journal,
        }
    }
}

impl TermSession for Fallback {
    fn read(&mut self, out: &mut [u8]) -> usize {
        // Une phrase commencée se finit avant que le journal reprenne.
        let mut read = 0;
        if self.saying {
            read = give(&mut self.said, out);
        }
        read += self.journal.read(out.get_mut(read..).unwrap_or_default());
        // Moins que demandé : l'historique est lu. La phrase vient après
        // lui, sans quoi il la chasserait de l'écran dès l'ouverture.
        self.saying |= read < out.len();
        if self.saying {
            read += give(&mut self.said, out.get_mut(read..).unwrap_or_default());
        }
        read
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

    /// Le journal ne vient pas du volume : il reste au verrouillage.
    fn shows_volume(&self) -> bool {
        self.journal.shows_volume()
    }
}

#[cfg(test)]
mod tests {
    use jaspe_bureau::Keys;

    use super::*;
    use alloc::collections::VecDeque;
    use alloc::rc::Rc;
    use alloc::vec;
    use core::cell::RefCell;

    const SIZE: GridSize = GridSize {
        cols: 100,
        rows: 30,
    };

    fn none() -> &'static Shells {
        Box::leak(Box::default())
    }

    #[test]
    fn every_request_and_reply_reads_back_the_same() {
        let mut out = Vec::new();
        let long = [7; KEYS_MAX];
        for request in [
            Request::Open(SIZE, Volume::Partition),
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
            Request::CloseAll,
            Request::Open(SIZE, Volume::Memory),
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
            &[OPEN, 1, 80, 0, 0, 0],
            &[OPEN, 1, 80, 0, 24, 0, 0],
            &[OPEN, 0, 80, 0, 24, 0],
            &[OPEN, 3, 80, 0, 24, 0],
            &[CLOSE_ALL, 0],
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
            &[REFUSED, 9],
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

    /// Lit `session`, `max` octets au plus, à la suite de `out`.
    fn read(session: &mut impl TermSession, out: &mut Vec<u8>, max: usize) {
        let before = out.len();
        out.resize(before + max, 0);
        let n = session.read(&mut out[before..]);
        out.truncate(before + n);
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
            .then(output(b"", false, true))
            .then(Reply::Done);
        let shells = none();
        let mut shell = Shell::open(wire.clone(), shells, Volume::Memory).unwrap();
        shell.write(&[b'a'; KEYS_MAX + 1]);
        let mut out = Vec::new();
        read(&mut shell, &mut out, 64 << 10);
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
        read(&mut shell, &mut out, 64 << 10);
        assert!(shell.ended());
        let before = wire.asked.borrow().len();
        read(&mut shell, &mut out, 64 << 10);
        assert_eq!(
            wire.asked.borrow().len(),
            before,
            "fini : plus rien demandé"
        );
        drop(shell);
        assert!(shells.bury(&mut wire.clone(), 5));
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

    /// Jamais plus que ce que Jaspe prend ; le reste attend.
    #[test]
    fn a_read_never_gives_more_than_asked() {
        let mut wire = Script::default().then(Reply::Opened(1));
        for _ in 0..10 {
            wire = wire.then(output(&[b'x'; OUTPUT_MAX], true, false));
        }
        let mut shell = Shell::open(wire, none(), Volume::Memory).unwrap();
        let mut out = Vec::new();
        read(&mut shell, &mut out, 1000);
        assert_eq!(out, [b'x'; 1000]);
        // Ce qui n'a pas tenu n'est pas perdu, même octet par octet.
        for _ in 0..10 * OUTPUT_MAX - 1000 {
            read(&mut shell, &mut out, 1);
        }
        assert_eq!(out, [b'x'; 10 * OUTPUT_MAX]);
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
        let shells = none();
        let mut shell = Shell::open(wire.clone(), shells, Volume::Memory).unwrap();
        let mut out = Vec::new();
        shell.resize(SIZE);
        assert!(!shell.ended(), "la phrase d'abord");
        read(&mut shell, &mut out, 4096);
        shell.resize(SIZE);
        read(&mut shell, &mut out, 4096);
        let text = core::str::from_utf8(&out).unwrap();
        assert_eq!(text.matches("ne répond pas").count(), 1, "{text}");
        assert!(shell.ended());
        assert_eq!(*wire.waits.borrow(), [OPEN_WAIT_NS, CALL_WAIT_NS]);
        // La fenêtre reste à l'écran, mais son shell est à fermer dès
        // maintenant, sans autre attente, et une seule fois.
        let mut back = Script::default().then(Reply::Done);
        assert!(shells.bury(&mut back, 5));
        assert_eq!(closes(&back), [1]);
        drop(shell);
        assert!(closes(&wire).is_empty());
        // De même quand c'est une lecture qui reste sans réponse.
        let wire = Script::default().then(Reply::Opened(2));
        let mut shell = Shell::open(wire, shells, Volume::Memory).unwrap();
        read(&mut shell, &mut out, 4096);
        let mut back = Script::default().then(Reply::Done);
        assert!(shells.bury(&mut back, 5));
        assert_eq!(closes(&back), [2]);

        let refused = Shell::open(Script::default(), none(), Volume::Memory).map(|_| ());
        assert_eq!(refused, Err(Refusal::Silent));
        assert!(Refusal::Silent.text().contains("ne répond pas"));
        let wire = Script::default().then(Reply::Refused(Refusal::NoShell));
        assert_eq!(
            Shell::open(wire, none(), Volume::Memory).map(|_| ()),
            Err(Refusal::NoShell)
        );
    }

    /// Une fermeture sans réponse est redemandée avant la fenêtre suivante,
    /// qui ne s'ouvre pas tant que le service se tait.
    #[test]
    fn an_unanswered_close_is_asked_again() {
        let shells = none();
        let lost = Script::default().then(Reply::Opened(7));
        drop(Shell::open(lost, shells, Volume::Memory).unwrap());
        let silent = Script::default();
        let refused = || Shell::open(silent.clone(), shells, Volume::Memory).map(|_| ());
        assert_eq!(refused(), Err(Refusal::Alive), "pas encore demandée");
        assert!(!shells.bury(&mut silent.clone(), 5));
        assert_eq!(refused(), Err(Refusal::Silent));
        assert_eq!((closes(&silent), silent.asked.borrow().len()), (vec![7], 1));
        let mut back = Script::default().then(Reply::Refused(Refusal::Unknown));
        assert!(shells.bury(&mut back, 5));
        assert_eq!((closes(&back), &*back.waits.borrow()), (vec![7], &vec![5]));
        assert!(shells.bury(&mut back, 5));
        assert_eq!(closes(&back), [7], "fermée : plus redemandée");
    }

    /// `terminald` relancé ne connaît plus la fenêtre : elle finit, et son
    /// numéro, qui peut resservir, n'est plus fermé.
    #[test]
    fn a_window_the_service_forgot_is_never_closed_again() {
        let wire = Script::default()
            .then(Reply::Opened(1))
            .then(Reply::Refused(Refusal::Unknown));
        let mut shell = Shell::open(wire.clone(), none(), Volume::Memory).unwrap();
        read(&mut shell, &mut Vec::new(), 4096);
        assert!(shell.ended());
        drop(shell);
        assert!(closes(&wire).is_empty());
    }

    /// La fenêtre « Terminal » de Jaspe devant deux shells successifs : au
    /// verrouillage le premier est fermé, une fois, rien n'en est plus lu ;
    /// à l'ouverture un neuf est lancé, à la taille de la fenêtre. Fermer la
    /// fenêtre ne ferme que lui.
    #[test]
    fn locking_closes_the_shell_once_and_unlocking_opens_a_new_one() {
        use jaspe_bureau::terminal::Terminal;
        use jaspe_desktop::{Client, ClientEvent, Look};
        use jaspe_raster::Surface;

        let first = Script::default()
            .then(Reply::Opened(3))
            .then(Reply::Done)
            .then(output(b"secret", false, false))
            .then(Reply::Done);
        let second = Script::default()
            .then(Reply::Opened(4))
            .then(Reply::Done)
            .then(Reply::Done);
        let shells = none();
        let mut wires = VecDeque::from([first.clone(), second.clone()]);
        let mut spawn = move || {
            let shell = Shell::open(wires.pop_front()?, shells, Volume::Memory).ok()?;
            Some(Box::new(shell) as Box<dyn TermSession>)
        };
        let clipboard = Rc::new(RefCell::new(jaspe_ui::MemoryClipboard::default()));
        let session = spawn().unwrap();
        let mut window = Terminal::new(session, clipboard)
            .unwrap()
            .with_program(Rc::new(RefCell::new(Box::new(spawn))));
        let mut buffer = Surface::new(700, 500, jaspe_raster::Color::from_argb(0)).unwrap();
        let size = jaspe_geom::Size::new(700, 500);
        window.event(ClientEvent::Resized(size), &mut buffer, Look::default());
        window.volume_locked(true, &mut buffer, Look::default());
        assert!(closes(&first).is_empty(), "rien n'est attendu ici");
        assert!(shells.bury(&mut first.clone(), 5));
        assert_eq!(closes(&first), [3]);
        let asked = first.asked.borrow().len();
        window.volume_locked(true, &mut buffer, Look::default());
        assert_eq!(first.asked.borrow().len(), asked, "plus rien demandé");
        assert!(second.asked.borrow().is_empty());

        window.volume_locked(false, &mut buffer, Look::default());
        {
            let asked = second.asked.borrow();
            let asked: Vec<_> = asked.iter().map(|b| Request::decode(b)).collect();
            assert!(
                matches!(
                    asked[..],
                    [
                        Some(Request::Open(..)),
                        Some(Request::Resize { window: 4, .. })
                    ]
                ),
                "{asked:?}"
            );
        }
        drop(window);
        assert!(shells.bury(&mut second.clone(), 5));
        assert_eq!((closes(&first), closes(&second)), (vec![3], vec![4]));
    }

    /// Relecture de Silex 0.50.0 (codex) : une fenêtre ouverte bureau
    /// verrouillé, à qui Jaspe ne donne pas de programme, en reçoit un à
    /// l'ouverture du volume. Le bureau ne lui donne donc aucun journal : elle
    /// en ferait une session qui le montre pour toujours.
    #[test]
    fn a_window_opened_while_locked_gets_a_shell_when_the_volume_opens() {
        use jaspe_bureau::terminal::{EchoSession, Terminal};
        use jaspe_desktop::{Client, Look};
        use jaspe_raster::Surface;
        let wire = Script::default().then(Reply::Opened(3)).then(Reply::Done);
        let shells = none();
        let asked = wire.clone();
        let spawn = move || match start(None, wire.clone(), shells) {
            Session::Shell(shell) => Some(Box::new(shell) as Box<dyn TermSession>),
            _ => None,
        };
        let clipboard = Rc::new(RefCell::new(jaspe_ui::MemoryClipboard::default()));
        let mut window = Terminal::new(Box::new(EchoSession::new()), clipboard)
            .unwrap()
            .with_program(Rc::new(RefCell::new(Box::new(spawn))));
        let mut buffer = Surface::new(700, 500, jaspe_raster::Color::from_argb(0)).unwrap();
        window.volume_locked(true, &mut buffer, Look::default());
        assert!(asked.asked.borrow().is_empty());
        window.volume_locked(false, &mut buffer, Look::default());
        let first = asked.asked.borrow()[0].clone();
        assert!(matches!(Request::decode(&first), Some(Request::Open(..))));
    }

    /// Un shell n'est lancé que sur un volume lu ouvert, ou en mémoire :
    /// fermé, illisible ou service des clés occupé, rien n'est demandé.
    #[test]
    fn only_a_volume_read_open_gives_a_shell() {
        let shells = none();
        let opens = |state: Option<Result<KeyState, KeysError>>| {
            let read = state.map(|state| move || state);
            let keys = read.as_ref().map(|r| r as &dyn Fn() -> _);
            let wire = Script::default().then(Reply::Opened(1)).then(Reply::Done);
            let session = start(keys, wire.clone(), shells);
            let asked = !wire.asked.borrow().is_empty();
            if asked {
                let volume = if keys.is_some() {
                    Volume::Partition
                } else {
                    Volume::Memory
                };
                let first = wire.asked.borrow()[0].clone();
                let given = Request::decode(&first);
                assert!(matches!(given, Some(Request::Open(_, v)) if v == volume));
            }
            assert_eq!(matches!(session, Session::Shell(_)), asked);
            drop(session);
            assert!(shells.bury(&mut wire.clone(), 5));
            asked
        };
        assert!(opens(None));
        assert!(opens(Some(Ok(KeyState::Unlocked))));
        assert!(opens(Some(Ok(KeyState::Clear))));
        assert!(!opens(Some(Ok(KeyState::Locked))));
        assert!(!opens(Some(Err(KeysError::Unavailable))));
        assert!(!opens(Some(Err(KeysError::Busy))));
    }

    #[test]
    fn without_a_shell_the_window_shows_the_journal_then_says_why() {
        struct Lines(VecDeque<&'static [u8]>);
        impl TermSession for Lines {
            fn read(&mut self, out: &mut [u8]) -> usize {
                let line = self.0.pop_front().unwrap_or_default();
                let (now, later) = line.split_at(line.len().min(out.len()));
                out[..now.len()].copy_from_slice(now);
                if !later.is_empty() {
                    self.0.push_front(later);
                }
                now.len()
            }
            fn write(&mut self, _: &[u8]) {}
            fn resize(&mut self, _: GridSize) {}
            fn ended(&self) -> bool {
                false
            }
            fn shows_volume(&self) -> bool {
                false
            }
        }
        // Un historique lu en deux fois (la première emplit la demande),
        // puis une ligne neuve : la phrase vient après l'historique, sinon
        // il la chasse de l'écran dès l'ouverture.
        let journal: [&[u8]; 3] = [b"init: ok\r\n", b"fs: ok\r\n", b"ps2: ok\r\n"];
        let mut window = Fallback::new(Refusal::NoShell, Box::new(Lines(journal.into())));
        let mut out = Vec::new();
        for _ in 0..40 {
            read(&mut window, &mut out, 10);
        }
        let text = core::str::from_utf8(&out).unwrap();
        let (history, after) = text
            .split_once("Cette image de Silex ne contient pas")
            .unwrap();
        assert_eq!(history, "init: ok\r\nfs: ok\r\n\r\n");
        assert_eq!(after.matches("lecture seule").count(), 1);
        assert!(after.ends_with("\r\n\r\nps2: ok\r\n"));
        assert!(!window.shows_volume(), "le journal reste au verrouillage");
    }

    /// Seuls « fait » et « inconnue » acquièrent une fermeture ; tout le reste
    /// est redemandé, une fois par tour, sans priver les autres fenêtres.
    #[test]
    fn a_close_that_is_not_confirmed_stays_due() {
        let raw = |wire: Script, bytes: &[u8]| {
            wire.replies.borrow_mut().push_back(bytes.to_vec());
            wire
        };
        let opened = || Script::default().then(Reply::Opened(7));
        for wire in [
            opened().then(Reply::Refused(Refusal::BadRequest)),
            opened().then(Reply::Refused(Refusal::Alive)),
            opened().then(Reply::Opened(1)),
            raw(opened(), &[]),
            raw(opened(), &[DONE, 0]),
        ] {
            let shells = none();
            drop(Shell::open(wire, shells, Volume::Memory).unwrap());
            shells.orphan(8);
            let mut back = Script::default()
                .then(Reply::Refused(Refusal::Alive))
                .then(Reply::Done)
                .then(Reply::Done);
            assert!(!shells.bury(&mut back, 5));
            assert_eq!(closes(&back), [7, 8]);
            // Tant qu'il vit, pas de shell de plus.
            let alive = Script::default().then(Reply::Refused(Refusal::Alive));
            let refused = Shell::open(alive, shells, Volume::Memory).map(|_| ());
            assert_eq!(refused, Err(Refusal::Alive));
            assert!(shells.bury(&mut back, 5));
            assert_eq!(closes(&back), [7, 8, 7]);
        }
    }

    /// Une lecture illisible ou refusée arrête la fenêtre, pas son shell : sa
    /// fermeture reste due.
    #[test]
    fn an_unreadable_answer_does_not_forget_the_window() {
        for reply in [Reply::Done, Reply::Refused(Refusal::BadRequest)] {
            let shells = none();
            let wire = Script::default().then(Reply::Opened(7)).then(reply);
            let mut shell = Shell::open(wire, shells, Volume::Memory).unwrap();
            let mut out = Vec::new();
            read(&mut shell, &mut out, 4096);
            assert!(shell.ended() && !out.is_empty());
            let mut back = Script::default().then(Reply::Done);
            assert!(shells.bury(&mut back, 5));
            assert_eq!(closes(&back), [7]);
        }
    }

    /// Un service ouvert, sauf aux lectures données.
    struct Flicker {
        reads: u32,
        fails: Vec<u32>,
    }

    impl Keys for Flicker {
        fn state(&mut self) -> Result<KeyState, KeysError> {
            self.reads += 1;
            if self.fails.contains(&self.reads) {
                return Err(KeysError::Unavailable);
            }
            Ok(KeyState::Unlocked)
        }
        fn unlock(&mut self, _: &[u8]) -> Result<(), KeysError> {
            Err(KeysError::Unavailable)
        }
        fn unlock_with_recovery(&mut self, _: &[u8]) -> Result<(), KeysError> {
            Err(KeysError::Unavailable)
        }
        fn activate(&mut self, _: &[u8]) -> Result<Vec<u8>, KeysError> {
            Err(KeysError::Unavailable)
        }
    }

    /// L'état se perd pendant que le shell se lance : il est fermé ; la
    /// fenêtre qui attend en redemande un et le reçoit à sa taille.
    #[test]
    fn a_state_lost_while_the_shell_starts_closes_it() {
        let shells = none();
        let keys = Rc::new(RefCell::new(Flicker {
            reads: 0,
            fails: vec![2],
        }));
        let wire = Script::default()
            .then(Reply::Opened(7))
            .then(Reply::Done)
            .then(Reply::Refused(Refusal::Locked))
            .then(Reply::Opened(8))
            .then(Reply::Done)
            .then(output(b"silex$ ", false, false));
        let again = {
            let wire = wire.clone();
            move || match start(Some(&|| keys.borrow_mut().state()), wire.clone(), shells) {
                Session::Shell(shell) => Some(Box::new(shell) as Box<dyn TermSession>),
                Session::Waiting => None,
                Session::Refused(why) => panic!("{}", why.text()),
            }
        };
        let mut window = Waiting::new(again);
        window.resize(SIZE);
        let mut out = Vec::new();
        read(&mut window, &mut out, 4096);
        assert!(shells.bury(&mut wire.clone(), 5));
        assert_eq!(closes(&wire), [7]);
        window.write(b"perdu");
        read(&mut window, &mut out, 4096);
        assert!(out.is_empty() && !window.ended() && window.shows_volume());
        read(&mut window, &mut out, 4096);
        assert_eq!(out, b"silex$ ");
        let asked = wire.asked.borrow();
        assert_eq!(
            Request::decode(&asked[4]),
            Some(Request::Resize {
                window: 8,
                size: SIZE
            })
        );
    }
}
