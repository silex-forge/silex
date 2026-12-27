//! Le moteur de rendu par carte graphique, vu du bureau : la voie que Jaspe
//! attend (`jaspe_gpu::engine::Engine`) au-dessus de deux points d'appel.
//!
//! Le premier est celui de `rendud`, le service qui **garde** le moteur : il
//! dit s'il y a une carte, lance `opaled`, prévient de sa mort et le tue sur
//! demande. Le second est celui du moteur lui-même, reçu de `rendud` : il ne
//! mène qu'à **ce** processus et meurt avec lui, si bien qu'une demande ne
//! peut jamais atteindre un moteur neuf en croyant parler à l'ancien.
//!
//! Le moteur est moins fiable que le bureau. Chaque appel part avec une
//! échéance de [`CALL_WAIT_NS`] ; il peut rendre la main plus tard, voir là-bas.
//! Aucun mot du protocole de scène n'est jugé ici (Jaspe le fait), sauf deux :
//! « en cours », et la fin d'une séance, après laquelle la mémoire de transfert
//! est reprise.
//!
//! Jaspe n'apprend la mort du moteur que **constatée** : dite par `rendud`,
//! ou emportée par la sienne, que dit le noyau. Un appel refusé n'en est pas
//! une preuve : le moteur est d'abord tué.

use alloc::format;

use jaspe_desktop::EngineNews;
use jaspe_gpu::engine::{
    Engine, Joined, OP_CLOSE, OP_OPEN, OP_RESULT, OP_WIPE, STATUS_BUSY, STATUS_OK, STATUS_PENDING,
    Unreachable,
};

/// Quatre mots d'un message.
pub type Words = [u64; 4];

/// Étiquette du protocole de `rendud`.
pub const LABEL: u32 = 0x5244_0001;
/// Y a-t-il une carte ? Réponse : [`CARD_UNKNOWN`], [`CARD_YES`], [`CARD_NO`].
pub const ASK_CARD: u64 = 1;
/// Le moteur, lancé s'il le faut ; joint une notification. Réponse :
/// [`ENGINE_READY`], son rang, et son point d'appel ; ou [`ENGINE_LATER`],
/// [`ENGINE_NEVER`].
pub const ASK_ENGINE: u64 = 2;
/// Tuer le moteur. Réponse : [`END_DEAD`] une fois mort, [`END_DYING`] sinon.
pub const ASK_END: u64 = 3;

/// La réponse à une demande que `rendud` ne connaît pas.
pub const REFUSED: u64 = u64::MAX;
pub const CARD_UNKNOWN: u64 = 0;
pub const CARD_YES: u64 = 1;
pub const CARD_NO: u64 = 2;
pub const ENGINE_READY: u64 = 0;
pub const ENGINE_LATER: u64 = 1;
pub const ENGINE_NEVER: u64 = 2;
pub const END_DEAD: u64 = 0;
pub const END_DYING: u64 = 1;

/// Bits levés sur la notification du bureau à la mort d'un moteur : le premier
/// pour un rang pair, le second pour un impair. L'annonce tardive d'un moteur
/// mort ne condamne ainsi pas celui qui l'a remplacé.
const ENDED_EVEN: u64 = 1 << 8;
const ENDED_ODD: u64 = 1 << 9;

/// Le bit que lève la mort du moteur de rang `generation`.
#[must_use]
pub const fn ended_bit(generation: u64) -> u64 {
    if generation.is_multiple_of(2) {
        ENDED_EVEN
    } else {
        ENDED_ODD
    }
}

/// L'échéance demandée au noyau à chaque appel au moteur ou à `rendud` (ns).
/// Sans réponse, un appel rend la main en 5 ms le plus souvent, 13,1 au pire
/// hors appels de plus de 20 ms : le moteur est dans la bande du bureau, qui attend alors la fin de sa
/// tranche. 5 à 23 ms sur un cœur sans échéances fines. Aucune garantie : 268 ms
/// mesurées sous QEMU, cause non établie (D-APPEL-LENT).
pub const CALL_WAIT_NS: u64 = 5_000_000;
/// Entre deux questions à `rendud` : y a-t-il une carte, le moteur est-il mort.
pub const AGAIN_MS: u64 = 100;
/// Mots de 32 bits de la mémoire de transfert : 1 Mio, une tranche de Jaspe ;
/// davantage ne servirait pas.
pub const ROOM: usize = 256 << 10;

/// Une séance ouverte, au journal.
const OPENED: &str = "engine: drawing session opened";
/// Un oubli confirmé, au journal.
const FORGOTTEN: &str = "engine: everything shown forgotten";
/// Il est mort, son gardien l'a tué, au journal.
const KILLED: &str = "engine: killed and dead";

/// Pourquoi un appel n'a pas de réponse.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Missed {
    /// Pas à temps ; l'autre vit peut-être.
    Late,
    /// Le noyau dit que plus personne ne reçoit au bout.
    Gone,
    /// Tout autre refus du noyau : il ne dit rien de la vie de l'autre.
    Refused,
}

/// Ce que le noyau fait pour le bureau.
pub trait Host {
    /// Un appel à `rendud`, borné à [`CALL_WAIT_NS`], avec la notification du
    /// bureau si `note` ; les mots, et la poignée reçue.
    ///
    /// # Errors
    /// [`Missed`].
    fn keeper(&mut self, words: Words, note: bool) -> Result<(Words, Option<u64>), Missed>;
    /// Un appel au moteur par la poignée `engine`, borné de même.
    ///
    /// # Errors
    /// [`Missed`].
    fn engine(&mut self, engine: u64, words: Words, joined: Joined) -> Result<Words, Missed>;
    /// Reprend au moteur la mémoire de transfert prêtée, s'il en a une : au
    /// retour, il ne la lit plus. Le prochain prêt est neuf.
    fn take_back(&mut self);
    /// Ferme la poignée d'un moteur.
    fn close(&mut self, engine: u64);
    /// Écrit dans la mémoire de transfert à partir du mot `at` ; ce qui n'y
    /// tient pas est ignoré.
    fn write(&mut self, at: usize, words: &[u32]);
    /// Met toute la mémoire de transfert à zéro, sans que le compilateur
    /// puisse l'omettre.
    fn wipe(&mut self);
    /// L'heure (ms).
    fn now(&self) -> u64;
    /// Une ligne au journal.
    fn say(&mut self, line: &str);
}

/// Un moteur en vie, pour ce que le bureau en sait.
#[derive(Clone, Copy, Debug)]
struct Live {
    handle: u64,
    generation: u64,
}

/// Une mort que le bureau n'a pas fini d'apprendre.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Death {
    None,
    /// Jaspe ne l'a pas encore vue.
    Unseen,
    /// Il l'a vue ce tour-ci.
    Seen,
}

/// Le moteur de rendu, tel que le bureau le tient.
#[derive(Debug)]
pub struct Remote<H> {
    host: H,
    /// Ce que `rendud` a dit de la carte ; `None` : pas encore su.
    card: Option<bool>,
    /// Quand lui redemander (ms).
    next: u64,
    live: Option<Live>,
    death: Death,
    /// Demande prise par le moteur ([`STATUS_PENDING`]), son issue n'est pas lue.
    taken: Option<u64>,
    /// Jaspe l'a condamné : plus aucun appel, jusqu'au prochain bureau.
    condemned: bool,
    /// À tuer, pas encore su mort : condamné, ou un appel a échoué. D'ici là
    /// rien ne part vers lui, et Jaspe ne reçoit pas de réponse.
    killing: bool,
    /// L'oubli de tout est demandé, son issue n'est pas lue.
    wiping: bool,
}

impl<H: Host> Remote<H> {
    /// Rien n'est encore demandé à `rendud`.
    pub const fn new(host: H) -> Self {
        Self {
            host,
            card: None,
            next: 0,
            live: None,
            death: Death::None,
            taken: None,
            condemned: false,
            killing: false,
            wiping: false,
        }
    }

    /// À chaque tour du bureau (`now`, ms) : une question à `rendud` au plus,
    /// toutes les [`AGAIN_MS`], et plus aucune une fois tout su.
    pub fn poll(&mut self, now: u64) {
        if self.death == Death::Seen {
            self.death = Death::None;
        }
        if now < self.next || (self.card.is_some() && !self.killing) {
            return;
        }
        self.next = now.saturating_add(AGAIN_MS);
        if self.killing {
            self.end();
            return;
        }
        match self.host.keeper([ASK_CARD, 0, 0, 0], false) {
            Ok(([CARD_YES, ..], _)) => {
                self.card = Some(true);
                self.host
                    .say("engine: the graphics card can draw the desktop");
            }
            Ok(([CARD_UNKNOWN, ..], _)) | Err(Missed::Late | Missed::Refused) => {}
            Ok(_) | Err(Missed::Gone) => {
                self.card = Some(false);
                self.host.say("engine: none here, the processor draws");
            }
        }
    }

    /// Le moteur, si cette machine en a un. Condamné, il reste montré : Jaspe
    /// dit pourquoi il ne sert plus.
    pub fn offered(&mut self) -> Option<&mut dyn Engine>
    where
        H: 'static,
    {
        (self.card == Some(true)).then_some(self as &mut dyn Engine)
    }

    /// Les bits que le noyau vient de rendre sur la notification du bureau.
    pub fn woken(&mut self, bits: u64) {
        if let Some(live) = self.live
            && bits & ended_bit(live.generation) != 0
        {
            self.dead(if self.killing {
                KILLED
            } else {
                "engine: dead, told by its keeper"
            });
        }
    }

    /// Ce que Jaspe apprend du moteur ; condamné, il est tué.
    pub fn news(&mut self, news: EngineNews) {
        match news {
            EngineNews::Failed(why) => self.host.say(&format!("engine: left, {why:?}")),
            EngineNews::GivenUp => self.host.say("engine: given up"),
            EngineNews::Condemned(why) => {
                let now = self.host.now();
                self.host
                    .say(&format!("engine: condemned at {now} ms, {why:?}"));
                self.condemned = true;
                self.killing = true;
                // Un appel à `rendud` dans ce tour, pas deux.
                self.next = now.saturating_add(AGAIN_MS);
                self.end();
            }
        }
    }

    /// Demande sa mort. Le transfert est repris avant : même si la réponse
    /// tarde, le moteur ne lit plus rien du bureau.
    fn end(&mut self) {
        self.host.take_back();
        match self.host.keeper([ASK_END, 0, 0, 0], false) {
            Ok(([END_DEAD, ..], _)) => self.dead(KILLED),
            // Le noyau tue les enfants d'un service avec lui.
            Err(Missed::Gone) => {
                self.dead("engine: its keeper is gone, and the engine with it");
            }
            Ok(_) | Err(Missed::Late | Missed::Refused) => {}
        }
    }

    /// Sa mort est constatée, `line` le dit : Jaspe l'apprendra.
    fn dead(&mut self, line: &str) {
        self.killing = false;
        self.wiping = false;
        self.taken = None;
        self.host.take_back();
        if let Some(live) = self.live.take() {
            self.host.close(live.handle);
            self.death = Death::Unseen;
        }
        self.host.say(line);
    }

    /// Demande un moteur ; l'appel qui l'obtient ne lui dit encore rien.
    fn start(&mut self) -> Result<(), Unreachable> {
        match self.host.keeper([ASK_ENGINE, 0, 0, 0], true) {
            Ok(([ENGINE_READY, generation, ..], Some(handle))) => {
                self.live = Some(Live { handle, generation });
                Ok(())
            }
            Ok(([ENGINE_LATER, ..], None)) | Err(Missed::Late | Missed::Refused) => Ok(()),
            Ok((_, stray)) => {
                if let Some(stray) = stray {
                    self.host.close(stray);
                }
                Err(Unreachable)
            }
            // Lui mort, le moteur l'est : le noyau tue ses enfants avec lui.
            Err(Missed::Gone) => Err(Unreachable),
        }
    }

    /// Un appel au moteur ; `None` : pas de réponse, ou plus de confiance en
    /// lui, et il est à tuer.
    fn call(&mut self, live: Live, words: Words, joined: Joined) -> Option<Words> {
        match self.host.engine(live.handle, words, joined) {
            Ok(words) => Some(words),
            Err(Missed::Late) => None,
            Err(Missed::Gone | Missed::Refused) => {
                self.host.take_back();
                self.taken = None;
                self.killing = true;
                // Demandé au prochain passage de `poll`, dans ce tour.
                self.next = 0;
                self.host.say("engine: a call failed, to be killed");
                None
            }
        }
    }

    /// L'issue `words` de la demande `op` : une séance fermée ne lit plus rien,
    /// ce qui lui était prêté est repris ; une séance ouverte et un oubli
    /// confirmé sont dits au journal.
    fn settled(&mut self, op: u64, words: Words) {
        self.taken = None;
        self.wiping &= op != OP_WIPE;
        match (op, words[0]) {
            (OP_CLOSE, _) => self.host.take_back(),
            (OP_OPEN, STATUS_OK) => self.host.say(OPENED),
            (OP_WIPE, STATUS_OK) => {
                let now = self.host.now();
                self.host.say(&format!("{FORGOTTEN} at {now} ms"));
            }
            _ => {}
        }
    }
}

impl<H: Host> Engine for Remote<H> {
    fn send(&mut self, words: Words, joined: Joined) -> Result<Option<Words>, Unreachable> {
        if self.killing {
            return Ok(None);
        }
        if self.condemned {
            return Err(Unreachable);
        }
        if self.death == Death::Unseen {
            self.death = Death::Seen;
            return Err(Unreachable);
        }
        let Some(live) = self.live else {
            return self.start().map(|()| None);
        };
        if words[0] == OP_WIPE && !self.wiping {
            self.wiping = true;
            let now = self.host.now();
            self.host
                .say(&format!("engine: asked to forget everything at {now} ms"));
        }
        let answer = self.call(live, words, joined);
        match answer {
            Some([STATUS_PENDING, ..]) => self.taken = Some(words[0]),
            // Finie sans issue à lire. Occupé : rien n'a changé, elle reviendra.
            Some([status, ..]) if words[0] == OP_CLOSE && status != STATUS_BUSY => {
                self.settled(OP_CLOSE, words);
            }
            _ => {}
        }
        Ok(answer)
    }

    fn outcome(&mut self) -> Result<Option<Words>, Unreachable> {
        if self.killing {
            return Ok(None);
        }
        if self.condemned {
            return Err(Unreachable);
        }
        let live = self.live.ok_or(Unreachable)?;
        let answer = self
            .call(live, [OP_RESULT, 0, 0, 0], Joined::Nothing)
            .filter(|words| words[0] != STATUS_PENDING);
        if let (Some(op), Some(words)) = (self.taken, answer) {
            self.settled(op, words);
        }
        Ok(answer)
    }

    fn room(&self) -> usize {
        ROOM
    }

    fn write(&mut self, at: usize, words: &[u32]) {
        self.host.write(at, words);
    }

    fn wipe(&mut self) {
        self.host.wipe();
    }

    fn is_alive(&mut self) -> bool {
        if self.death == Death::Unseen {
            self.death = Death::Seen;
        }
        self.death == Death::None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::{String, ToString};
    use alloc::vec::Vec;
    use jaspe_desktop::EngineFault;

    #[derive(Default)]
    struct Fake {
        keeper: Vec<Result<(Words, Option<u64>), Missed>>,
        engine: Vec<Result<Words, Missed>>,
        asked: Vec<(u64, bool)>,
        sent: Vec<(u64, u64, Joined)>,
        taken_back: usize,
        closed: Vec<u64>,
        said: Vec<String>,
        now: u64,
    }

    impl Host for Fake {
        fn keeper(&mut self, words: Words, note: bool) -> Result<(Words, Option<u64>), Missed> {
            self.asked.push((words[0], note));
            self.keeper.remove(0)
        }
        fn engine(&mut self, engine: u64, words: Words, joined: Joined) -> Result<Words, Missed> {
            self.sent.push((engine, words[0], joined));
            self.engine.remove(0)
        }
        fn take_back(&mut self) {
            self.taken_back += 1;
        }
        fn close(&mut self, engine: u64) {
            self.closed.push(engine);
        }
        fn write(&mut self, _: usize, _: &[u32]) {}
        fn wipe(&mut self) {}
        fn now(&self) -> u64 {
            self.now
        }
        fn say(&mut self, line: &str) {
            self.said.push(line.to_string());
        }
    }

    const OPEN: Words = [3, 800, 600, 0];
    const CLOSE: Words = [OP_CLOSE, 0, 0, 0];
    const PENDING: Words = [STATUS_PENDING, 0, 0, 0];
    const OK: Words = [0; 4];

    fn ready(generation: u64, handle: u64) -> Result<(Words, Option<u64>), Missed> {
        Ok(([ENGINE_READY, generation, 0, 0], Some(handle)))
    }

    /// Un moteur de rang 1 et de poignée 40, déjà obtenu.
    fn live() -> Remote<Fake> {
        let mut remote = Remote::new(Fake::default());
        remote.card = Some(true);
        remote.host.keeper.push(ready(1, 40));
        assert_eq!(remote.send(OPEN, Joined::Witness), Ok(None));
        remote
    }

    #[test]
    fn the_engine_is_offered_only_once_a_card_is_known() {
        let mut remote = Remote::new(Fake::default());
        remote.host.keeper = alloc::vec![
            Ok(([CARD_UNKNOWN, 0, 0, 0], None)),
            Err(Missed::Late),
            Ok(([CARD_YES, 0, 0, 0], None)),
        ];
        remote.poll(0);
        // Pas de question avant l'échéance.
        remote.poll(AGAIN_MS - 1);
        assert_eq!(remote.host.asked.len(), 1);
        remote.poll(AGAIN_MS);
        assert!(remote.offered().is_none());
        remote.poll(2 * AGAIN_MS);
        assert!(remote.offered().is_some());
        // Su une fois, plus jamais demandé.
        remote.poll(9 * AGAIN_MS);
        assert_eq!(remote.host.asked.len(), 3);
    }

    #[test]
    fn no_card_or_no_keeper_is_no_engine_for_good() {
        for answer in [Ok(([CARD_NO, 0, 0, 0], None)), Err(Missed::Gone)] {
            let mut remote = Remote::new(Fake::default());
            remote.host.keeper.push(answer);
            remote.poll(0);
            remote.poll(AGAIN_MS);
            assert!(remote.offered().is_none());
            assert_eq!(remote.host.asked, [(ASK_CARD, false)]);
        }
    }

    #[test]
    fn a_first_request_starts_the_engine_and_is_to_be_sent_again() {
        let mut remote = live();
        assert_eq!(remote.host.asked, [(ASK_ENGINE, true)]);
        assert!(remote.host.sent.is_empty());
        remote.host.engine.push(Ok(PENDING));
        assert_eq!(remote.send(OPEN, Joined::Witness), Ok(Some(PENDING)));
        assert_eq!(remote.host.sent, [(40, 3, Joined::Witness)]);
    }

    #[test]
    fn a_slow_keeper_or_engine_is_not_a_dead_one() {
        let mut remote = Remote::new(Fake::default());
        remote.host.keeper = alloc::vec![
            Err(Missed::Late),
            Ok(([ENGINE_LATER, 0, 0, 0], None)),
            ready(1, 40),
        ];
        for _ in 0..3 {
            assert_eq!(remote.send(OPEN, Joined::Witness), Ok(None));
        }
        remote.host.engine = alloc::vec![Err(Missed::Late), Err(Missed::Late), Ok(PENDING)];
        assert_eq!(remote.send(OPEN, Joined::Witness), Ok(None));
        assert_eq!(remote.outcome(), Ok(None));
        assert_eq!(remote.outcome(), Ok(None));
        assert!(remote.is_alive());
        assert!(remote.host.closed.is_empty());
    }

    /// Un oubli n'est dit que confirmé, par son issue ; une
    /// fermeture remise à plus tard ne reprend encore rien.
    #[test]
    fn only_a_confirmed_wipe_is_said_and_only_a_taken_close_gives_back() {
        const WIPE: Words = [OP_WIPE, 0, 0, 0];
        let mut remote = live();
        let said = |remote: &Remote<Fake>| {
            let lines = remote.host.said.iter();
            lines.filter(|l| l.starts_with(FORGOTTEN)).count()
        };
        // Une issue qui n'a pas été attendue n'est pas une réponse du protocole.
        remote.host.engine = alloc::vec![Ok(OK), Ok(PENDING), Ok(PENDING), Ok(OK)];
        assert_eq!(remote.send(WIPE, Joined::Nothing), Ok(Some(OK)));
        assert_eq!(remote.send(WIPE, Joined::Nothing), Ok(Some(PENDING)));
        assert_eq!(remote.outcome(), Ok(None));
        assert_eq!(said(&remote), 0);
        assert_eq!(remote.outcome(), Ok(Some(OK)));
        assert_eq!(said(&remote), 1);
        let device = [3, 1, 0, 0];
        remote.host.engine = alloc::vec![Ok(PENDING), Ok(device), Ok([STATUS_BUSY, 0, 0, 0])];
        assert_eq!(remote.send(WIPE, Joined::Nothing), Ok(Some(PENDING)));
        assert_eq!(remote.outcome(), Ok(Some(device)));
        assert_eq!(said(&remote), 1);
        let before = remote.host.taken_back;
        assert!(remote.send(CLOSE, Joined::Nothing).is_ok());
        assert_eq!(remote.host.taken_back, before);
    }

    #[test]
    fn an_engine_never_given_is_unreachable_and_a_stray_handle_is_closed() {
        let mut remote = Remote::new(Fake::default());
        remote.host.keeper = alloc::vec![
            Ok(([ENGINE_NEVER, 0, 0, 0], None)),
            Ok(([ENGINE_LATER, 0, 0, 0], Some(7))),
            Ok(([ENGINE_READY, 1, 0, 0], None)),
        ];
        for _ in 0..3 {
            assert_eq!(remote.send(OPEN, Joined::Witness), Err(Unreachable));
        }
        assert_eq!(remote.host.closed, [7]);
    }

    /// Un appel refusé ne prouve pas une mort : le moteur est tué, et Jaspe
    /// ne l'apprend mort qu'une fois sa fin constatée par son gardien.
    #[test]
    fn a_failed_call_has_the_engine_killed_and_only_its_end_is_a_death() {
        for why in [Missed::Gone, Missed::Refused] {
            let mut remote = live();
            remote.host.engine.push(Err(why));
            assert_eq!(remote.outcome(), Ok(None));
            // Ce qui lui était prêté est repris tout de suite.
            assert!(remote.host.taken_back > 0);
            assert!(remote.is_alive());
            remote.host.keeper = alloc::vec![
                Err(Missed::Late),
                Err(Missed::Refused),
                Ok(([END_DYING, 0, 0, 0], None)),
                Ok(([END_DEAD, 0, 0, 0], None)),
            ];
            for turn in 0..3 {
                remote.poll(turn * AGAIN_MS);
                assert!(remote.is_alive());
                assert_eq!(remote.send(OPEN, Joined::Witness), Ok(None));
                assert_eq!(remote.outcome(), Ok(None));
            }
            // Rien n'est parti vers lui depuis l'échec.
            assert_eq!(remote.host.sent.len(), 1);
            remote.poll(3 * AGAIN_MS);
            assert!(!remote.is_alive());
            assert_eq!(remote.host.closed, [40]);
            assert_eq!(remote.outcome(), Err(Unreachable));
            remote.host.keeper.push(ready(2, 41));
            assert_eq!(remote.send(OPEN, Joined::Witness), Ok(None));
            remote.poll(4 * AGAIN_MS);
            assert!(remote.is_alive());
        }
    }

    /// La notification du gardien vaut sa réponse : la mort est constatée.
    #[test]
    fn the_keeper_may_tell_the_end_before_it_is_asked() {
        let mut remote = live();
        remote.host.engine.push(Err(Missed::Gone));
        assert_eq!(remote.outcome(), Ok(None));
        remote.woken(ended_bit(1));
        assert!(!remote.is_alive());
        // Plus rien à tuer : rien n'est demandé.
        remote.poll(0);
        assert_eq!(remote.host.asked, [(ASK_ENGINE, true)]);
    }

    /// Le gardien n'est tenu pour mort, et le moteur avec lui, que si le noyau
    /// dit que plus personne ne reçoit ; un autre refus se redemande.
    #[test]
    fn a_refused_call_to_the_keeper_is_asked_again() {
        let mut remote = Remote::new(Fake::default());
        remote.host.keeper = alloc::vec![
            Err(Missed::Refused),
            Ok(([CARD_YES, 0, 0, 0], None)),
            Err(Missed::Refused),
            ready(1, 40),
        ];
        remote.poll(0);
        remote.poll(AGAIN_MS);
        assert!(remote.offered().is_some());
        for _ in 0..2 {
            assert_eq!(remote.send(OPEN, Joined::Witness), Ok(None));
        }
        assert!(remote.is_alive());
        remote.host.keeper = alloc::vec![Err(Missed::Refused), Err(Missed::Gone)];
        remote.news(EngineNews::Condemned(EngineFault::Late));
        assert!(remote.is_alive());
        remote.poll(3 * AGAIN_MS);
        assert!(!remote.is_alive());
    }

    /// L'oubli et la condamnation sont datés, la demande avant l'envoi.
    #[test]
    fn a_wipe_is_dated_when_asked_and_when_done() {
        const WIPE: Words = [OP_WIPE, 0, 0, 0];
        let mut remote = live();
        remote.host.engine = alloc::vec![Err(Missed::Late), Ok(PENDING), Ok(OK)];
        remote.host.now = 70;
        let _ = remote.send(WIPE, Joined::Nothing);
        remote.host.now = 90;
        let _ = remote.send(WIPE, Joined::Nothing);
        let _ = remote.outcome();
        remote.host.keeper.push(Ok(([END_DEAD, 0, 0, 0], None)));
        remote.news(EngineNews::Condemned(EngineFault::Late));
        let said: Vec<&str> = remote.host.said.iter().map(String::as_str).collect();
        assert_eq!(
            said,
            [
                "engine: asked to forget everything at 70 ms",
                "engine: everything shown forgotten at 90 ms",
                "engine: condemned at 90 ms, Late",
                "engine: killed and dead",
            ]
        );
    }

    /// La mort d'un condamné n'est pas redemandée dans le même tour.
    #[test]
    fn a_condemnation_calls_the_keeper_once_in_its_turn() {
        let mut remote = live();
        remote.host.now = 1_000;
        remote.host.keeper = alloc::vec![Err(Missed::Late)];
        remote.news(EngineNews::Condemned(EngineFault::Late));
        remote.poll(1_000);
        assert_eq!(remote.host.asked, [(ASK_ENGINE, true), (ASK_END, false)]);
    }

    #[test]
    fn a_death_told_by_the_keeper_is_seen_by_jaspe_before_a_new_engine_serves() {
        let mut remote = live();
        remote.woken(ended_bit(1));
        assert_eq!(remote.host.taken_back, 1);
        // Des tours passent sans que Jaspe ait regardé : la mort reste à voir.
        remote.poll(0);
        remote.poll(1);
        assert!(!remote.is_alive());
        assert!(!remote.is_alive());
        remote.poll(2);
        assert!(remote.is_alive());
    }

    #[test]
    fn a_request_after_an_unseen_death_is_refused_once() {
        let mut remote = live();
        remote.woken(ended_bit(1));
        assert_eq!(remote.send(CLOSE, Joined::Nothing), Err(Unreachable));
        remote.host.keeper.push(ready(2, 41));
        assert_eq!(remote.send(OPEN, Joined::Witness), Ok(None));
    }

    #[test]
    fn the_late_news_of_a_dead_engine_spares_the_one_that_replaced_it() {
        let mut remote = live();
        remote.host.engine.push(Err(Missed::Gone));
        let _ = remote.outcome();
        remote.host.keeper.push(Ok(([END_DEAD, 0, 0, 0], None)));
        remote.poll(0);
        assert!(!remote.is_alive());
        remote.host.keeper.push(ready(2, 41));
        let _ = remote.send(OPEN, Joined::Witness);
        remote.woken(ended_bit(1));
        assert_eq!(remote.host.closed, [40]);
        // Les bits des pilotes d'entrées n'y sont pour rien.
        remote.woken(3);
        assert_eq!(remote.host.closed, [40]);
        remote.woken(ended_bit(2));
        assert_eq!(remote.host.closed, [40, 41]);
    }

    #[test]
    fn the_transfer_is_taken_back_only_once_a_close_has_its_outcome() {
        let mut remote = live();
        remote.host.engine = alloc::vec![Ok(PENDING), Ok(PENDING), Ok([3, 3, 0, 0])];
        assert_eq!(remote.send(CLOSE, Joined::Nothing), Ok(Some(PENDING)));
        assert_eq!(remote.outcome(), Ok(None));
        assert_eq!(remote.host.taken_back, 0);
        assert_eq!(remote.outcome(), Ok(Some([3, 3, 0, 0])));
        assert_eq!(remote.host.taken_back, 1);
        // Toute autre issue ne reprend rien.
        remote.host.engine = alloc::vec![Ok(PENDING), Ok(OK)];
        let _ = remote.send([12, 0, 0, 0], Joined::Nothing);
        assert_eq!(remote.outcome(), Ok(Some(OK)));
        assert_eq!(remote.host.taken_back, 1);
    }

    #[test]
    fn a_close_answered_at_once_takes_the_transfer_back_too() {
        let mut remote = live();
        remote.host.engine.push(Ok([1, 0, 0, 0]));
        assert_eq!(remote.send(CLOSE, Joined::Nothing), Ok(Some([1, 0, 0, 0])));
        assert_eq!(remote.host.taken_back, 1);
    }

    #[test]
    fn a_condemned_engine_is_killed_and_never_called_again() {
        let mut remote = live();
        remote.host.keeper = alloc::vec![
            Err(Missed::Late),
            Ok(([END_DYING, 0, 0, 0], None)),
            Ok(([END_DEAD, 0, 0, 0], None)),
        ];
        remote.news(EngineNews::Condemned(EngineFault::Late));
        // Le transfert n'attend pas la réponse ; sa mort, si.
        assert!(remote.host.taken_back > 0);
        assert!(remote.host.closed.is_empty());
        assert!(remote.is_alive());
        remote.poll(AGAIN_MS);
        remote.poll(2 * AGAIN_MS);
        remote.poll(3 * AGAIN_MS);
        let ends = remote.host.asked.iter().filter(|(op, _)| *op == ASK_END);
        assert_eq!(ends.count(), 3);
        assert_eq!(remote.host.closed, [40]);
        assert_eq!(remote.send(OPEN, Joined::Witness), Err(Unreachable));
        assert_eq!(remote.outcome(), Err(Unreachable));
        assert!(remote.host.sent.is_empty());
        // Réglages le montre encore, condamné.
        assert!(remote.offered().is_some());
    }

    #[test]
    fn a_fault_that_is_not_a_condemnation_kills_nothing() {
        let mut remote = live();
        remote.news(EngineNews::Failed(EngineFault::Late));
        remote.news(EngineNews::GivenUp);
        assert_eq!(remote.host.asked, [(ASK_ENGINE, true)]);
        assert!(remote.host.closed.is_empty());
        assert_eq!(remote.host.said, ["engine: left, Late", "engine: given up"]);
    }
}
