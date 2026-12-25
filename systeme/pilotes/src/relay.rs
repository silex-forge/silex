//! Les clés sans attente : le bureau pose ses demandes dans une boîte
//! ([`Board`]) et n'attend jamais ; un second fil de son processus, le fil
//! des clés, les y prend, appelle Ardoise et y pose les réponses ([`turn`]).
//!
//! Dériver une clé prend une seconde, resceller tous les fichiers peut
//! prendre bien plus : pendant ce temps le bureau reste servi, et l'on peut
//! verrouiller (Jaspe ferme ses vues aussitôt, le service oublie sa clé dès
//! qu'il a fini).
//!
//! **Une réponse ne sert que sa demande** : chacune a un numéro. Abandonnée,
//! sa réponse est jetée, une clé de secours mise à zéro d'abord. L'état et la
//! réponse d'une demande sont posés d'un seul geste : un « fait » à un
//! déverrouillage se lit toujours avec l'état « ouvert ».
//!
//! **L'ordre des demandes est tenu** : un verrouillage passe devant une
//! demande pas encore prise, qui est alors refusée ; elle aurait rouvert le
//! volume après lui. Déjà prise, elle est suivie du verrouillage avant que rien
//! d'autre soit dit ou servi : le bureau ne lit jamais « ouvert » après lui.

use alloc::vec::Vec;

use jaspe_bureau::{KeyState, Keys, KeysCall, KeysError, KeysReply, Started};

use crate::keys::{Doubt, PROOF_DEADLINE_MS, Pending, wipe};

/// La boîte partagée par les deux fils. Aucun ne la tient pendant un appel.
#[derive(Default)]
pub struct Board {
    /// Le numéro de la dernière demande.
    last: u64,
    /// La demande que le fil des clés n'a pas encore prise.
    job: Option<(u64, Pending)>,
    /// Le numéro de celle dont le bureau attend la réponse.
    awaited: Option<u64>,
    reply: Option<Result<KeysReply, KeysError>>,
    /// Un verrouillage est demandé.
    lock: bool,
    /// Le service est occupé par une demande ou un verrouillage.
    working: bool,
    /// Le refus du dernier verrouillage.
    refused: Option<KeysError>,
    /// La dernière lecture de l'état, et combien il y en a eu.
    state: Option<Result<KeyState, KeysError>>,
    reads: u32,
    doubt: Option<Doubt>,
}

impl core::fmt::Debug for Board {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("Board")
            .field("awaited", &self.awaited)
            .field("working", &self.working)
            .field("state", &self.state)
            .finish_non_exhaustive()
    }
}

/// L'issue d'une demande.
type Answer = Result<KeysReply, KeysError>;

/// Efface la clé de secours d'une réponse que personne ne lira.
fn discard(reply: Option<Answer>) {
    if let Some(Ok(KeysReply::Recovery(mut key) | KeysReply::Renewed(mut key, _))) = reply {
        wipe(&mut key);
    }
}

/// Ce que le fil des clés fait à un tour.
enum Task {
    Lock,
    Job(u64, Pending),
    Read,
}

impl Board {
    /// Boîte vide.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            last: 0,
            job: None,
            awaited: None,
            reply: None,
            lock: false,
            working: false,
            refused: None,
            state: None,
            reads: 0,
            doubt: None,
        }
    }

    /// Une demande ou un verrouillage attend le fil des clés.
    #[must_use]
    pub const fn waiting(&self) -> bool {
        self.lock || self.job.is_some()
    }

    fn take(&mut self) -> Task {
        let task = if core::mem::take(&mut self.lock) {
            Task::Lock
        } else if let Some((id, job)) = self.job.take() {
            Task::Job(id, job)
        } else {
            return Task::Read;
        };
        self.working = true;
        task
    }

    fn read(&mut self, state: Result<KeyState, KeysError>) {
        self.state = Some(state);
        self.reads = self.reads.wrapping_add(1);
        if state != Ok(KeyState::Unlocked) {
            self.refused = None;
        }
    }

    /// La réponse de la demande `id`, si elle est encore attendue.
    /// Sinon elle est rendue, à jeter hors du verrou.
    #[must_use]
    fn answer(&mut self, id: u64, reply: Answer) -> Option<Answer> {
        if self.awaited == Some(id) {
            self.reply = Some(reply);
            None
        } else {
            Some(reply)
        }
    }

    /// Le service a fini, son état vient d'être lu.
    fn rest(&mut self, state: Result<KeyState, KeysError>, refused: Option<KeysError>) {
        self.read(state);
        self.working = false;
        self.refused = refused;
        // Redemandé pendant la fermeture : c'est fait, rien n'a pu rouvrir le
        // volume depuis.
        self.lock &= state != Ok(KeyState::Locked);
    }
}

/// L'accès à la boîte, seul le temps de `f`.
pub trait Guarded {
    /// Appelle `f` sur la boîte.
    fn with<R>(&self, f: impl FnOnce(&mut Board) -> R) -> R;
}

/// Un tour du fil des clés : un verrouillage, sinon une demande, sinon une
/// lecture de l'état. `keys` répond sur place ; `doubt` : ce que la dernière
/// opération a laissé à dire.
pub fn turn<K: Keys>(board: &impl Guarded, keys: &mut K, doubt: impl Fn() -> Option<Doubt>) {
    match board.with(Board::take) {
        Task::Read => {
            let state = keys.state();
            board.with(|b| b.read(state));
        }
        Task::Lock => {
            let (state, refused) = shut(keys);
            board.with(|b| b.rest(state, refused));
        }
        Task::Job(id, job) => {
            let reply = match keys.start(job.call()) {
                Started::Done(reply) => reply,
                Started::Waiting => Err(KeysError::Lost),
            };
            let proof = matches!(
                job.call(),
                KeysCall::Unlock(_) | KeysCall::UnlockWithRecovery(_)
            );
            drop(job);
            // Une clé neuve n'existe nulle part ailleurs : elle est rendue avant
            // tout autre appel, quoi qu'on ait demandé entre-temps.
            let first = matches!(reply, Ok(KeysReply::Recovery(_)));
            let mut reply = Some(reply);
            if matches!(
                reply,
                Some(Ok(KeysReply::Recovery(_) | KeysReply::Renewed(..)))
            ) {
                discard(board.with(|b| {
                    if first {
                        // Le volume n'est plus en clair ; à verrouiller, il
                        // n'est pas dit ouvert non plus.
                        b.state = Some(if b.lock {
                            Err(KeysError::Unavailable)
                        } else {
                            Ok(KeyState::Unlocked)
                        });
                    }
                    b.answer(id, reply.take()?)
                }));
            }
            let doubt = doubt();
            let mut done = |b: &mut Board, state, refused| {
                b.rest(state, refused);
                b.doubt = doubt;
                let mut reply = reply.take()?;
                if proof && reply == Ok(KeysReply::Done) && state != Ok(KeyState::Unlocked) {
                    reply = Err(KeysError::Busy);
                }
                b.answer(id, reply)
            };
            // Verrouillé pendant qu'elle était en route : elle a pu ouvrir, il
            // se referme avant tout autre appel, et « ouvert » n'est pas dit.
            // Une fois : refusé, il est redemandé, et c'est l'affaire du tour
            // suivant.
            if !board.with(|b| b.lock) {
                let state = keys.state();
                let left = board.with(|b| (!b.lock).then(|| done(b, state, None)));
                if let Some(left) = left {
                    return discard(left);
                }
            }
            board.with(|b| b.lock = false);
            let (state, refused) = shut(keys);
            discard(board.with(|b| done(b, state, refused)));
        }
    }
}

/// Verrouille ; rend l'état d'après, et le refus si le volume reste ouvert.
fn shut<K: Keys>(keys: &mut K) -> (Result<KeyState, KeysError>, Option<KeysError>) {
    let outcome = keys.lock();
    let state = keys.state();
    let refused = outcome.err().filter(|_| state == Ok(KeyState::Unlocked));
    (state, refused)
}

/// Le service des clés du bureau : tout passe par la boîte, rien n'attend.
/// `wake` réveille le fil des clés.
pub struct Remote<G, W> {
    board: G,
    wake: W,
}

impl<G, W> core::fmt::Debug for Remote<G, W> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("Remote").finish_non_exhaustive()
    }
}

/// Le service est-il occupé par une demande de clés ? Tout autre appel à
/// Ardoise attendrait alors qu'elle finisse.
pub fn working(board: &impl Guarded) -> bool {
    board.with(|b| b.working || b.waiting())
}

/// Ce que les opérations de clés laissent à dire.
pub fn doubt(board: &impl Guarded) -> Option<Doubt> {
    board.with(|b| b.doubt)
}

/// Le dernier état lu, sans rien en déduire ni rien couper ; aucune lecture
/// encore : le service n'a pas répondu.
///
/// # Errors
/// Ce que cette lecture a rendu.
pub fn state(board: &impl Guarded) -> Result<KeyState, KeysError> {
    board.with(|b| b.state.unwrap_or(Err(KeysError::Unavailable)))
}

/// Combien de lectures de l'état ont été faites.
pub fn reads(board: &impl Guarded) -> u32 {
    board.with(|b| b.reads)
}

impl<G: Guarded, W: Fn()> Remote<G, W> {
    /// Sur cette boîte.
    pub const fn new(board: G, wake: W) -> Self {
        Self { board, wake }
    }
}

impl<G: Guarded, W: Fn()> Keys for Remote<G, W> {
    /// La dernière lecture ; aucune encore : le service n'a pas répondu.
    fn state(&mut self) -> Result<KeyState, KeysError> {
        state(&self.board)
    }

    /// Une demande qui attendrait sa réponse ne passe que par
    /// [`Keys::start`].
    fn unlock(&mut self, _: &[u8]) -> Result<(), KeysError> {
        Err(KeysError::Busy)
    }

    /// Voir [`Remote::unlock`].
    fn unlock_with_recovery(&mut self, _: &[u8]) -> Result<(), KeysError> {
        Err(KeysError::Busy)
    }

    /// Voir [`Remote::unlock`].
    fn activate(&mut self, _: &[u8]) -> Result<Vec<u8>, KeysError> {
        Err(KeysError::Busy)
    }

    /// Demandé, et rien de plus : `state` dira quand c'est fait. L'erreur est
    /// celle de l'essai précédent, si le volume est resté ouvert.
    fn lock(&mut self) -> Result<(), KeysError> {
        let (refused, withdrawn) = self.board.with(|b| {
            b.lock = true;
            let job = b.job.take();
            if job.is_some() {
                b.reply = Some(Err(KeysError::Busy));
            }
            (b.refused, job)
        });
        drop(withdrawn);
        (self.wake)();
        refused.map_or(Ok(()), Err)
    }

    fn start(&mut self, call: KeysCall<'_>) -> Started {
        if matches!(call, KeysCall::Lock) {
            return Started::Done(self.lock().map(|()| KeysReply::Done));
        }
        // Copiée avant : rien ne s'alloue ni ne s'efface sous le verrou.
        let mut job = Some(Pending::of(call));
        self.board.with(|b| {
            if b.awaited.is_none() {
                b.last += 1;
                b.awaited = Some(b.last);
                b.job = job.take().map(|job| (b.last, job));
            }
        });
        if job.is_some() {
            return Started::Done(Err(KeysError::Busy));
        }
        (self.wake)();
        Started::Waiting
    }

    fn poll(&mut self) -> Option<Result<KeysReply, KeysError>> {
        self.board.with(|b| {
            let reply = b.reply.take()?;
            b.awaited = None;
            Some(reply)
        })
    }

    /// Une clé de secours neuve ne se perd pas : sa demande n'a pas de
    /// limite. Le fil des clés répond toujours, mort ou silence du service
    /// compris (Ardoise est attendu [`crate::keys::ROTATE_WAIT_NS`] au plus).
    fn deadline(&self, call: &KeysCall<'_>) -> Option<u64> {
        match call {
            KeysCall::Activate(_) | KeysCall::NewRecovery(_) => None,
            _ => Some(PROOF_DEADLINE_MS),
        }
    }

    /// Toujours : la réponse qui viendrait porte un numéro que plus rien
    /// n'attend.
    fn abandon(&mut self) -> bool {
        let (job, reply) = self.board.with(|b| {
            b.awaited = None;
            (b.job.take(), b.reply.take())
        });
        drop(job);
        discard(reply);
        true
    }
}

#[cfg(test)]
mod tests {
    use alloc::rc::Rc;
    use core::cell::RefCell;

    use jaspe_bureau::Outcome;

    use super::*;

    const PHRASE: &[u8] = b"pierre a feu";
    const DONE: Option<Result<KeysReply, KeysError>> = Some(Ok(KeysReply::Done));

    #[derive(Clone, Default)]
    struct Local(Rc<RefCell<Board>>);

    impl Guarded for Local {
        fn with<R>(&self, f: impl FnOnce(&mut Board) -> R) -> R {
            f(&mut self.0.borrow_mut())
        }
    }

    /// Le service, et ce que le bureau fait pendant qu'il travaille.
    struct Service {
        state: Result<KeyState, KeysError>,
        refuses: Option<KeysError>,
        calls: Rc<RefCell<Vec<&'static str>>>,
        during: Option<fn(&mut Desk)>,
        /// À chaque fermeture, pendant qu'elle est en route.
        closing: Option<fn(&mut Desk)>,
        desk: Desk,
    }

    type Desk = Remote<Local, fn()>;

    impl Service {
        fn call(&mut self, name: &'static str) {
            self.calls.borrow_mut().push(name);
            if let Some(during) = self.during.take() {
                during(&mut self.desk);
            }
        }
    }

    impl Keys for Service {
        fn state(&mut self) -> Result<KeyState, KeysError> {
            self.state
        }
        fn unlock(&mut self, phrase: &[u8]) -> Result<(), KeysError> {
            self.call("unlock");
            if phrase != PHRASE {
                return Err(KeysError::WrongSecret);
            }
            self.state = Ok(KeyState::Unlocked);
            Ok(())
        }
        fn unlock_with_recovery(&mut self, key: &[u8]) -> Result<(), KeysError> {
            self.unlock(key)
        }
        fn activate(&mut self, _: &[u8]) -> Result<Vec<u8>, KeysError> {
            self.call("activate");
            self.state = Ok(KeyState::Unlocked);
            Ok(b"CLE-NEUVE".to_vec())
        }
        fn new_recovery(&mut self, _: &[u8]) -> Result<(Vec<u8>, Outcome), KeysError> {
            self.call("rotate");
            Ok((b"CLE-NEUVE".to_vec(), Outcome::Settled))
        }
        fn lock(&mut self) -> Result<(), KeysError> {
            self.call("lock");
            if let Some(closing) = self.closing {
                assert!(self.calls.borrow().len() < 9, "la boucle ne finit pas");
                closing(&mut self.desk);
            }
            if let Some(error) = self.refuses {
                return Err(error);
            }
            self.state = Ok(KeyState::Locked);
            Ok(())
        }
    }

    fn rig(state: KeyState) -> (Local, Desk, Service, Rc<RefCell<Vec<&'static str>>>) {
        let board = Local::default();
        let calls = Rc::<RefCell<Vec<_>>>::default();
        let mut service = Service {
            state: Ok(state),
            refuses: None,
            calls: Rc::clone(&calls),
            during: None,
            closing: None,
            desk: Remote::new(board.clone(), || {}),
        };
        let desk = Remote::new(board.clone(), (|| {}) as fn());
        turn(&board, &mut service, || None);
        (board, desk, service, calls)
    }

    /// Avant la première lecture l'état est une erreur, jamais une
    /// supposition ; ensuite, une demande rend la main, sa réponse vient avec
    /// l'état qui va avec, une fois.
    #[test]
    fn a_request_never_waits_and_its_answer_comes_with_the_state() {
        let mut blank = Remote::new(Local::default(), || {});
        assert_eq!(blank.state(), Err(KeysError::Unavailable));
        assert_eq!(blank.unlock(PHRASE), Err(KeysError::Busy));

        let (board, mut desk, mut service, _) = rig(KeyState::Locked);
        assert_eq!(desk.state(), Ok(KeyState::Locked));
        assert_eq!(desk.start(KeysCall::Unlock(PHRASE)), Started::Waiting);
        assert!(working(&board));
        assert_eq!(desk.poll(), None);
        assert_eq!(
            desk.start(KeysCall::Unlock(PHRASE)),
            Started::Done(Err(KeysError::Busy))
        );
        turn(&board, &mut service, || Some(Doubt::ReadOnly));
        assert!(!working(&board));
        assert_eq!(doubt(&board), Some(Doubt::ReadOnly));
        assert_eq!(desk.state(), Ok(KeyState::Unlocked));
        assert_eq!((desk.poll(), desk.poll()), (DONE, None));
    }

    /// « Verrouiller » pendant une rotation : le bureau n'attend pas, le
    /// verrouillage part dès qu'elle finit, et la clé neuve arrive quand même.
    #[test]
    fn a_lock_during_a_rotation_is_taken_and_the_new_key_still_comes() {
        let (board, mut desk, mut service, calls) = rig(KeyState::Unlocked);
        assert_eq!(desk.deadline(&KeysCall::NewRecovery(PHRASE)), None);
        assert_eq!(desk.start(KeysCall::NewRecovery(PHRASE)), Started::Waiting);
        service.during = Some(|desk| {
            for _ in 0..3 {
                assert_eq!(desk.lock(), Ok(()));
                assert_eq!(desk.state(), Ok(KeyState::Unlocked), "pas encore fait");
                assert_eq!(desk.poll(), None);
            }
        });
        turn(&board, &mut service, || None);
        assert!(!working(&board));
        assert_eq!(*calls.borrow(), ["rotate", "lock"]);
        assert_eq!(desk.state(), Ok(KeyState::Locked));
        assert_eq!(
            desk.poll(),
            Some(Ok(KeysReply::Renewed(
                b"CLE-NEUVE".to_vec(),
                Outcome::Settled
            )))
        );
        turn(&board, &mut service, || None);
        assert_eq!(calls.borrow().len(), 2, "verrouillé une fois");
    }

    /// Relecture de Silex 0.50.0 (codex, grave) : tant que la clé neuve n'est
    /// pas rendue, le bureau lit « ouvert » et redemande le verrouillage à
    /// chaque relevé, donc pendant chaque fermeture lente. La clé vient avant
    /// la première fermeture, et une fermeture constatée couvre ces demandes.
    #[test]
    fn a_new_key_comes_before_any_closing_however_often_it_is_asked() {
        for refuses in [None, Some(KeysError::Denied)] {
            let (board, mut desk, mut service, calls) = rig(KeyState::Unlocked);
            assert_eq!(desk.start(KeysCall::NewRecovery(PHRASE)), Started::Waiting);
            service.refuses = refuses;
            service.during = Some(|desk| assert_eq!(desk.lock(), Ok(())));
            service.closing = Some(|desk| {
                if desk.state() == Ok(KeyState::Unlocked) {
                    let _ = desk.lock();
                }
                if let Some(reply) = desk.poll() {
                    let key = b"CLE-NEUVE".to_vec();
                    assert_eq!(reply, Ok(KeysReply::Renewed(key, Outcome::Settled)));
                    desk.board.with(|b| b.reads = 1000);
                }
            });
            turn(&board, &mut service, || None);
            assert!(reads(&board) >= 1000, "clé lue pendant la fermeture");
            assert_eq!(*calls.borrow(), ["rotate", "lock"]);
            if refuses.is_none() {
                assert_eq!(desk.state(), Ok(KeyState::Locked));
                assert!(!working(&board), "demandes couvertes");
            } else {
                assert!(working(&board), "refusé : la demande reste");
            }
        }
    }

    /// Verrouillé pendant une première protection : la clé vient d'abord, et
    /// l'état d'avant (« en clair ») n'est plus lu : il rouvrirait le bureau.
    #[test]
    fn a_first_key_comes_too_and_the_clear_state_is_forgotten() {
        let (board, mut desk, mut service, calls) = rig(KeyState::Clear);
        assert_eq!(desk.start(KeysCall::Activate(PHRASE)), Started::Waiting);
        service.during = Some(|desk| assert_eq!(desk.lock(), Ok(())));
        service.closing = Some(|desk| {
            assert_eq!(desk.state(), Err(KeysError::Unavailable));
            let reply = desk.poll();
            assert_eq!(reply, Some(Ok(KeysReply::Recovery(b"CLE-NEUVE".to_vec()))));
        });
        turn(&board, &mut service, || None);
        assert_eq!(*calls.borrow(), ["activate", "lock"]);
        assert_eq!(desk.state(), Ok(KeyState::Locked));
        // Sans verrouillage, la clé vient avec le volume ouvert.
        let (board, mut desk, mut service, _) = rig(KeyState::Clear);
        assert_eq!(desk.start(KeysCall::Activate(PHRASE)), Started::Waiting);
        turn(&board, &mut service, || None);
        assert_eq!(desk.state(), Ok(KeyState::Unlocked));
        assert!(matches!(desk.poll(), Some(Ok(KeysReply::Recovery(_)))));
    }

    /// Verrouillé avant que la phrase soit prise : elle ne part pas, le volume
    /// ne se rouvre pas après le verrouillage. Une phrase tapée après, si.
    #[test]
    fn a_lock_goes_before_a_phrase_not_taken_yet() {
        let (board, mut desk, mut service, calls) = rig(KeyState::Unlocked);
        assert_eq!(desk.start(KeysCall::Unlock(PHRASE)), Started::Waiting);
        assert_eq!(desk.lock(), Ok(()));
        assert_eq!(desk.poll(), Some(Err(KeysError::Busy)));
        assert_eq!(desk.start(KeysCall::Unlock(PHRASE)), Started::Waiting);
        turn(&board, &mut service, || None);
        assert_eq!(desk.state(), Ok(KeyState::Locked));
        turn(&board, &mut service, || None);
        assert_eq!(*calls.borrow(), ["lock", "unlock"]);
        assert_eq!((desk.poll(), desk.state()), (DONE, Ok(KeyState::Unlocked)));
    }

    /// Verrouillé pendant qu'un service lent vérifie la phrase, sur un volume lu
    /// fermé : il ouvre, puis se referme avant de répondre à quiconque. Le
    /// bureau ne lit jamais « ouvert », et la phrase ne vaut rien.
    #[test]
    fn a_volume_never_stays_open_after_a_lock() {
        let (board, mut desk, mut service, calls) = rig(KeyState::Locked);
        assert_eq!(desk.start(KeysCall::Unlock(PHRASE)), Started::Waiting);
        service.during = Some(|desk| assert_eq!(desk.lock(), Ok(())));
        turn(&board, &mut service, || None);
        assert_eq!(*calls.borrow(), ["unlock", "lock"]);
        assert_eq!(service.state, Ok(KeyState::Locked));
        assert_eq!(desk.state(), Ok(KeyState::Locked));
        assert_eq!(desk.poll(), Some(Err(KeysError::Busy)));
        assert!(!working(&board));
        // Le service refuse de refermer : c'est dit, et redemandé.
        assert_eq!(desk.start(KeysCall::Unlock(PHRASE)), Started::Waiting);
        service.refuses = Some(KeysError::Denied);
        service.during = Some(|desk| assert_eq!(desk.lock(), Ok(())));
        turn(&board, &mut service, || None);
        assert_eq!(desk.state(), Ok(KeyState::Unlocked));
        assert_eq!(desk.lock(), Err(KeysError::Denied));
    }

    /// Une demande abandonnée pendant que le service y travaille : la suivante
    /// est acceptée, et n'entend que sa propre réponse.
    #[test]
    fn an_abandoned_answer_never_passes_for_the_next_one() {
        let (board, mut desk, mut service, _) = rig(KeyState::Locked);
        assert_eq!(desk.start(KeysCall::Unlock(PHRASE)), Started::Waiting);
        service.during = Some(|desk| {
            assert!(desk.abandon());
            assert_eq!(desk.start(KeysCall::Unlock(b"faux")), Started::Waiting);
        });
        turn(&board, &mut service, || None);
        assert_eq!(desk.poll(), None, "la réponse d'avant est jetée");
        turn(&board, &mut service, || None);
        assert_eq!(desk.poll(), Some(Err(KeysError::WrongSecret)));
        // Pas encore prise : elle ne part jamais.
        assert_eq!(desk.start(KeysCall::Unlock(PHRASE)), Started::Waiting);
        assert!(desk.abandon());
        assert!(!working(&board));
    }

    /// Un verrouillage refusé est dit au suivant, tant que le volume reste
    /// ouvert ; pas après.
    #[test]
    fn a_refused_lock_is_told_while_the_volume_stays_open() {
        let (board, mut desk, mut service, _) = rig(KeyState::Unlocked);
        service.refuses = Some(KeysError::Denied);
        assert_eq!(desk.lock(), Ok(()), "demandé");
        turn(&board, &mut service, || None);
        assert_eq!(desk.lock(), Err(KeysError::Denied));
        service.refuses = None;
        turn(&board, &mut service, || None);
        assert_eq!(desk.state(), Ok(KeyState::Locked));
        assert_eq!(desk.lock(), Ok(()));
        // En clair, rien à verrouiller : ce n'est pas un refus à dire.
        let (board, mut desk, mut service, _) = rig(KeyState::Clear);
        service.refuses = Some(KeysError::Unavailable);
        let _ = desk.lock();
        turn(&board, &mut service, || None);
        assert_eq!(desk.lock(), Ok(()));
    }

    /// La boîte ne montre aucun secret.
    #[test]
    fn nothing_secret_is_shown() {
        let (board, mut desk, ..) = rig(KeyState::Locked);
        let _ = desk.start(KeysCall::Unlock(PHRASE));
        let shown = alloc::format!("{:?} {desk:?}", board.0.borrow());
        assert!(!shown.contains("pierre"), "{shown}");
    }
}
