//! Le verrouillage des fichiers de bout en bout, sans noyau : l'état des clés
//! (`Locks`), la session d'une fenêtre (`Shell`) et le vrai `terminald`, face
//! à un noyau qui peut refuser de tuer.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::{Condvar, Mutex, mpsc};
use std::time::Duration;

use jaspe_bureau::terminal::Terminal;
use jaspe_bureau::{KeyState, Keys, KeysCall, KeysError, Started};
use jaspe_desktop::{Client, ClientEvent, Look};
use jaspe_geom::Size;
use jaspe_raster::{Color, Surface};
use jaspe_ui::Input;
use silex_pilotes::keys::Locks;
use silex_pilotes::octets::Unanswered;
use silex_pilotes::shell::{
    Refusal, Reply, STUCK_NS, Session, Shell, Shells, Stuck, Timed, Volume, start,
};
use silex_terminal::{Kernel, Terminals};

const DESK: u64 = 11;

#[derive(Default)]
struct Fake {
    /// Étiquette de base de chaque shell lancé ; sa poignée est `100 + i`.
    launched: Vec<u64>,
    refuse: Option<Refusal>,
    finished: Vec<u64>,
    /// Processus que [`Kernel::end`] a dits morts.
    ended: Vec<u64>,
    /// Tous ceux qu'on lui a demandé d'arrêter.
    asked: Vec<u64>,
    /// Le noyau refuse de tuer, ou la mort tarde.
    immortal: bool,
    /// Étiquettes des poignées données ; sa poignée est `1000 + i`.
    given: Vec<u64>,
    refuse_handles: bool,
    notified: Vec<(u64, u64)>,
    closed: Vec<u64>,
    revoked: Vec<(u64, u64)>,
}

impl Kernel for Fake {
    fn launch(&mut self, base: u64, _: Volume) -> Result<u64, Refusal> {
        if let Some(why) = self.refuse {
            return Err(why);
        }
        self.launched.push(base);
        Ok(99 + self.launched.len() as u64)
    }
    fn ended(&mut self, process: u64) -> bool {
        self.finished.contains(&process)
    }
    fn now(&self) -> u64 {
        0
    }
    fn gone(&mut self, process: u64) -> bool {
        self.ended(process) || (!self.immortal && self.asked.contains(&process))
    }
    fn end(&mut self, process: u64) -> bool {
        self.asked.push(process);
        let dead = !self.immortal || self.ended(process);
        if dead {
            self.ended.push(process);
        }
        dead
    }
    fn handle(&mut self, tag: u64) -> Option<u64> {
        if self.refuse_handles {
            return None;
        }
        self.given.push(tag);
        Some(999 + self.given.len() as u64)
    }
    fn notify(&mut self, note: u64, bits: u64) {
        self.notified.push((note, bits));
    }
    fn close(&mut self, handle: u64) {
        self.closed.push(handle);
    }
    fn revoke(&mut self, mask: u64, value: u64) {
        self.revoked.push((mask, value));
    }
}

/// Le point d'appel de `terminald`, dont chaque demande est notée.
#[derive(Clone, Default)]
struct Wire {
    service: Rc<RefCell<(Terminals, Fake)>>,
    asked: Rc<RefCell<Vec<Vec<u8>>>>,
    /// Il ne répond plus.
    mute: Rc<Cell<bool>>,
}

impl Timed for Wire {
    fn exchange_within(
        &mut self,
        label: u32,
        request: &[u8],
        reply: &mut Vec<u8>,
        _: u64,
    ) -> Result<(), Unanswered> {
        self.asked.borrow_mut().push(request.to_vec());
        if self.mute.get() {
            return Err(Unanswered);
        }
        let (terminals, kernel) = &mut *self.service.borrow_mut();
        terminals.serve(kernel, DESK, label, request, None, 0, reply);
        Ok(())
    }
}

/// Un service des clés ouvert dont le verrouillage n'a pas de réponse tant
/// que `lost`.
struct Service {
    state: Rc<Cell<KeyState>>,
    lost: Rc<Cell<bool>>,
}

impl Keys for Service {
    fn state(&mut self) -> Result<KeyState, KeysError> {
        Ok(self.state.get())
    }
    fn unlock(&mut self, _: &[u8]) -> Result<(), KeysError> {
        self.state.set(KeyState::Unlocked);
        Ok(())
    }
    fn unlock_with_recovery(&mut self, _: &[u8]) -> Result<(), KeysError> {
        self.unlock(b"")
    }
    fn activate(&mut self, _: &[u8]) -> Result<Vec<u8>, KeysError> {
        Err(KeysError::Denied)
    }
    fn lock(&mut self) -> Result<(), KeysError> {
        if self.lost.get() {
            return Err(KeysError::Lost);
        }
        self.state.set(KeyState::Locked);
        Ok(())
    }
}

struct Rig {
    keys: Rc<RefCell<dyn Keys>>,
    shells: &'static Shells,
    wire: Wire,
    state: Rc<Cell<KeyState>>,
    lost: Rc<Cell<bool>>,
    /// La lecture de l'état échoue pour qui lance un shell.
    missed: Rc<Cell<bool>>,
}

impl Rig {
    fn new() -> Self {
        let shells: &'static Shells = Box::leak(Box::default());
        let wire = Wire::default();
        let state = Rc::new(Cell::new(KeyState::Unlocked));
        let lost = Rc::new(Cell::new(true));
        let service = Service {
            state: Rc::clone(&state),
            lost: Rc::clone(&lost),
        };
        let locks = Locks::new(service, Rc::default(), shells);
        let keys: Rc<RefCell<dyn Keys>> = Rc::new(RefCell::new(locks));
        Self {
            keys,
            shells,
            wire,
            state,
            lost,
            missed: Rc::default(),
        }
    }

    fn start(&self) -> Session<Wire> {
        let state = Rc::clone(&self.state);
        let missed = Rc::clone(&self.missed);
        let read = move || {
            if missed.get() {
                return Err(KeysError::Unavailable);
            }
            Ok(state.get())
        };
        start(Some(&read), self.wire.clone(), self.shells)
    }

    fn shell(&self) -> Shell<Wire> {
        match self.start() {
            Session::Shell(shell) => shell,
            _ => panic!("volume ouvert"),
        }
    }

    /// Un tour du fil qui ferme les shells.
    fn bury(&self) -> bool {
        self.shells.bury(&mut self.wire.clone(), 1)
    }

    fn state(&self) -> Result<KeyState, KeysError> {
        self.keys.borrow_mut().state()
    }

    fn lock(&self) -> Result<(), KeysError> {
        self.keys.borrow_mut().lock()
    }

    fn unlock(&self) -> Result<(), KeysError> {
        self.keys.borrow_mut().unlock(b"phrase")
    }

    fn immortal(&self, yes: bool) {
        self.wire.service.borrow_mut().1.immortal = yes;
    }
}

/// Deux shells, un noyau qui refuse de tuer. Le verrouillage est rendu tel
/// quel, l'état dit la vérité ; mais aucun secret ne passe au service tant
/// qu'un shell vit, et sans preuve Jaspe ne rouvre rien. C'est dit. Les shells
/// morts, la phrase rouvre.
#[test]
fn a_surviving_shell_keeps_the_volume_closed() {
    let rig = Rig::new();
    let windows = [rig.shell(), rig.shell()];
    rig.immortal(true);
    assert_eq!(rig.lock(), Err(KeysError::Lost));
    drop(windows);
    for _ in 0..20 {
        assert!(!rig.bury());
        assert_eq!(rig.unlock(), Err(KeysError::Busy));
        assert!(matches!(rig.start(), Session::Waiting));
    }
    rig.lost.set(false);
    assert_eq!(rig.lock(), Ok(()));
    assert_eq!(rig.state(), Ok(KeyState::Locked));
    assert_eq!(rig.unlock(), Err(KeysError::Busy));
    assert_eq!(rig.state.get(), KeyState::Locked, "rien n'est parti");
    assert_eq!(rig.shells.stuck(5), None, "relevé pour la première fois");
    assert_eq!(rig.shells.stuck(4 + STUCK_NS), None);
    assert_eq!(rig.shells.stuck(5 + STUCK_NS), Some(Stuck::Volume));

    rig.immortal(false);
    assert_eq!(rig.unlock(), Err(KeysError::Busy), "pas encore acquitté");
    assert!(rig.bury());
    assert_eq!(rig.unlock(), Ok(()));
    assert_eq!(rig.state(), Ok(KeyState::Unlocked));
    assert_eq!(rig.shells.stuck(5 + STUCK_NS), None);
    // Une autre coupure compte depuis elle-même.
    drop(rig.shell());
    assert_eq!(rig.lock(), Ok(()));
    assert_eq!(rig.shells.stuck(9 * STUCK_NS), None);
    assert!(rig.bury());
    assert_eq!(rig.unlock(), Ok(()));
    rig.shell();
}

/// Une lecture de l'état manquée pendant qu'une fenêtre demande son shell fait
/// attendre celle-là ; le shell d'à côté, à qui Jaspe n'a rien dit, vit.
#[test]
fn a_missed_read_never_cuts_the_shell_next_door() {
    let rig = Rig::new();
    let _shell = rig.shell();
    assert_eq!(rig.state(), Ok(KeyState::Unlocked));
    rig.missed.set(true);
    assert!(matches!(rig.start(), Session::Waiting));
    assert!(rig.bury());
    assert!(rig.wire.service.borrow().1.asked.is_empty());
}

/// La vraie fenêtre de Jaspe reçoit une touche entre le retour du
/// verrouillage et le tour où Jaspe la ferme : rien ne part vers le shell, qui
/// est déjà mort, et rien de lui n'arrive.
#[test]
fn nothing_typed_after_the_lock_reaches_a_shell() {
    let rig = Rig::new();
    let clipboard = Rc::new(RefCell::new(jaspe_ui::MemoryClipboard::default()));
    let mut window = Terminal::new(Box::new(rig.shell()), clipboard).unwrap();
    let mut buffer = Surface::new(700, 500, Color::from_argb(0)).unwrap();
    let size = Size::new(700, 500);
    let look = Look::default();
    window.event(ClientEvent::Resized(size), &mut buffer, look);
    window.event(ClientEvent::Input(Input::Text('a')), &mut buffer, look);
    window.poll(&mut buffer, look);
    assert_eq!(rig.lock(), Err(KeysError::Lost));
    assert!(rig.bury());
    assert_eq!(rig.wire.service.borrow().1.ended, [100]);
    let before = rig.wire.asked.borrow().len();
    window.event(ClientEvent::Input(Input::Text('x')), &mut buffer, look);
    window.event(ClientEvent::Resized(size), &mut buffer, look);
    window.poll(&mut buffer, look);
    window.volume_locked(true, &mut buffer, look);
    drop(window);
    assert_eq!(rig.wire.asked.borrow().len(), before, "rien n'est parti");
}

/// Un shell d'une fenêtre fermée n'est pas encore mort : la fenêtre suivante
/// attend sa place au lieu de montrer le journal pour toujours.
#[test]
fn a_shell_still_dying_does_not_turn_the_window_into_the_journal() {
    let rig = Rig::new();
    let shells = [rig.shell(), rig.shell()];
    rig.immortal(true);
    drop(shells);
    assert!(!rig.bury());
    assert!(matches!(rig.start(), Session::Waiting));
    // Cela dure : dit, sans prétendre que le volume est fermé.
    assert_eq!(rig.shells.stuck(5), None);
    assert_eq!(rig.shells.stuck(5 + STUCK_NS), Some(Stuck::Window));
    assert_eq!(rig.unlock(), Ok(()));
    rig.immortal(false);
    assert!(rig.bury());
    // Fini entre deux relevés : la fermeture suivante n'hérite pas de son heure.
    let next = rig.shell();
    rig.immortal(true);
    drop(next);
    assert_eq!(rig.shells.stuck(9 * STUCK_NS), None);
    assert_eq!(rig.shells.stuck(10 * STUCK_NS), Some(Stuck::Window));
    rig.immortal(false);
    assert!(rig.bury());
    assert_eq!(rig.shells.stuck(10 * STUCK_NS), None);
    rig.shell();
}

/// `terminald` ne répond plus : fermer une fenêtre, verrouiller, lire l'état,
/// proposer une phrase, l'attendre, y renoncer ne lui demandent rien sur le fil
/// du bureau, qui n'attend donc jamais. Rien ne s'ouvre pour autant.
#[test]
fn a_mute_service_delays_no_turn_of_the_desktop() {
    let rig = Rig::new();
    let windows = [rig.shell(), rig.shell()];
    let asked = || rig.wire.asked.borrow().len();
    rig.wire.mute.set(true);
    let before = asked();
    let [closed, cut] = windows;
    drop(closed);
    rig.lost.set(false);
    assert_eq!(rig.lock(), Ok(()));
    drop(cut);
    for _ in 0..50 {
        assert_eq!(rig.state(), Ok(KeyState::Locked));
        let mut keys = rig.keys.borrow_mut();
        let call = KeysCall::Unlock(b"phrase");
        let _ = keys.deadline(&call);
        assert_eq!(keys.start(call), Started::Done(Err(KeysError::Busy)));
        assert!(keys.poll().is_none());
        keys.abandon();
        drop(keys);
        assert!(matches!(rig.start(), Session::Waiting));
    }
    assert_eq!(asked(), before, "rien demandé depuis le bureau");
    // Le fil qui ferme ne tourne même pas : cela se dit quand même.
    assert_eq!(rig.shells.stuck(5), None);
    assert_eq!(rig.shells.stuck(5 + STUCK_NS), Some(Stuck::Volume));
    assert!(!rig.bury());
    rig.wire.mute.set(false);
    assert!(rig.bury());
    assert_eq!(rig.wire.service.borrow().1.ended.len(), 2);
    assert_eq!(rig.unlock(), Ok(()));
}

/// Les deux fils tels que le bureau les lance : un seul ferme, et dort sur une
/// sonnette lue avant son tour ; l'autre coupe pendant l'échange, puis juste
/// avant le sommeil. Aucune des deux coupures ne se perd.
#[test]
fn the_sleeping_thread_misses_no_cut() {
    static BELL: (Mutex<u32>, Condvar) = (Mutex::new(0), Condvar::new());
    /// `terminald` : à chaque appel il dit être en route, et attend.
    struct Door(mpsc::Sender<()>, mpsc::Receiver<()>);
    impl Timed for Door {
        fn exchange_within(
            &mut self,
            _: u32,
            _: &[u8],
            reply: &mut Vec<u8>,
            _: u64,
        ) -> Result<(), Unanswered> {
            self.0.send(()).unwrap();
            self.1.recv().unwrap();
            Reply::Done.encode(reply);
            Ok(())
        }
    }
    fn ring() {
        *BELL.0.lock().unwrap() += 1;
        BELL.1.notify_one();
    }
    /// Un shell est lancé, puis tout est coupé.
    fn launch_and_cut(shells: &'static Shells) {
        struct Opens;
        impl Timed for Opens {
            fn exchange_within(
                &mut self,
                _: u32,
                _: &[u8],
                reply: &mut Vec<u8>,
                _: u64,
            ) -> Result<(), Unanswered> {
                Reply::Opened(1).encode(reply);
                Ok(())
            }
        }
        let _ = Shell::open(Opens, shells, Volume::Memory).unwrap();
        shells.cut();
    }
    let shells: &'static Shells = Box::leak(Box::new(Shells::new(ring)));
    let (here, called) = mpsc::channel();
    let (go, wait) = mpsc::channel();
    let (settled, done) = mpsc::channel();
    let (sleep, may_sleep) = mpsc::channel::<()>();
    std::thread::spawn(move || {
        let mut door = Door(here, wait);
        loop {
            let bell = *BELL.0.lock().unwrap();
            if shells.bury(&mut door, 1) {
                settled.send(()).unwrap();
                // Il allait dormir : l'autre fil coupe à cet instant.
                if may_sleep.recv().is_err() {
                    return;
                }
            }
            let guard = BELL.0.lock().unwrap();
            drop(BELL.1.wait_while(guard, |now| *now == bell).unwrap());
        }
    });
    let soon = Duration::from_secs(20);
    done.recv_timeout(soon).expect("rien à fermer d'abord");
    launch_and_cut(shells);
    sleep.send(()).unwrap();
    called
        .recv_timeout(soon)
        .expect("coupé juste avant le sommeil");
    // En route : verrouillé de nouveau. Rien n'a été relancé depuis, l'appel
    // en cours vaut pour cette coupure aussi.
    shells.cut();
    assert!(shells.closing());
    go.send(()).unwrap();
    done.recv_timeout(soon).expect("acquitté");
    assert!(shells.settled());
    // Rouvert, relancé, coupé, le fil toujours avant son sommeil.
    launch_and_cut(shells);
    assert!(shells.closing());
    sleep.send(()).unwrap();
    called.recv_timeout(soon).expect("coupé une deuxième fois");
    go.send(()).unwrap();
    done.recv_timeout(soon).expect("acquitté");
    assert!(shells.settled());
}

/// Un acquittement ne vaut que pour la coupure d'avant l'appel : le volume
/// rouvert, un shell lancé puis coupé pendant qu'une fermeture est en route
/// reste à tuer. Le bureau ne fait pas s'imbriquer deux tours ; c'est la règle
/// du compte qui est éprouvée ici, au pire.
#[test]
fn an_answer_never_counts_for_a_later_cut() {
    struct Late<'a>(&'a Rig);
    impl Timed for Late<'_> {
        fn exchange_within(
            &mut self,
            label: u32,
            request: &[u8],
            reply: &mut Vec<u8>,
            wait: u64,
        ) -> Result<(), Unanswered> {
            let mut wire = self.0.wire.clone();
            wire.exchange_within(label, request, reply, wait)?;
            // La réponse est en route ; un autre tour l'a déjà eue, un shell
            // est relancé, puis le volume verrouillé.
            assert!(self.0.shells.bury(&mut wire, wait));
            drop(self.0.shell());
            assert_eq!(self.0.lock(), Ok(()));
            Ok(())
        }
    }
    let rig = Rig::new();
    rig.lost.set(false);
    drop(rig.shell());
    assert_eq!(rig.lock(), Ok(()));
    rig.state.set(KeyState::Unlocked);
    assert!(!rig.shells.bury(&mut Late(&rig), 1));
    assert!(rig.shells.closing());
    assert_eq!(rig.unlock(), Err(KeysError::Busy));
    assert!(rig.bury());
    assert_eq!(rig.unlock(), Ok(()));
}
