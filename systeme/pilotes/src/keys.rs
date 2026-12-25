//! Le service des clés d'Ardoise (demandes 16 à 21 du protocole SFS1,
//! réservées au client `+cles` de la table) vu par le dialogue de
//! déverrouillage de Jaspe (`jaspe_bureau::Keys`).
//!
//! **Secrets.** La phrase ne fait que passer : elle part telle quelle dans
//! la demande. La clé de secours tapée est relue en ses 32 octets
//! (`parse_recovery`), la clé rendue par l'activation mise en texte
//! (`recovery_text`). Les copies de travail de ce module sont effacées
//! par [`wipe`] dès qu'elles ont servi ; les tampons d'envoi et de
//! réception du client d'Ardoise, que le bureau garde toute la session,
//! sont effacés par le client lui-même après chaque demande à secret
//! (Ardoise 0.21.5 ; essai `tests/secrets.rs`). La
//! copie rendue au dialogue (`activate`) et le champ de saisie sont à
//! Jaspe. Rien n'est écrit au journal, et `Debug` ne montre rien.
//!
//! **État illisible.** Un état des clés qu'on ne lit pas ne vaut jamais
//! « ouvert », ni « fermé » : [`ArdoiseKeys::refine`] le relit quelques
//! fois au démarrage, puis le dit à part
//! ([`crate::files::Probe::KeysUnread`] : bandeau, rien de traité comme
//! ouvert). Le dialogue de Jaspe ne demande rien sur un état en erreur ;
//! il relit l'état à chaque ouverture depuis le lanceur et suit alors
//! l'état réel.

use alloc::vec::Vec;

use alloc::rc::Rc;
use ardoise_proto::{
    Client, Error, KeyState as Wire, Link, Old, RECOVERY_LEN, Status, parse_recovery, recovery_text,
};
use core::cell::Cell;

use jaspe_bureau::{KeyState, Keys, KeysCall, KeysError, KeysReply, Outcome, Started};

use crate::notice;
use crate::shell::Shells;

/// Ce que le disque a refusé pendant une opération de clés. Le dialogue de
/// Jaspe dit l'issue de l'opération, jusqu'à ce qu'elle soit lue ; il ne dit
/// pas que le volume ne s'écrit plus : c'est le bandeau, jusqu'à une
/// opération entièrement réussie ou au redémarrage.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Doubt {
    /// Le secret est changé ou l'issue n'est pas confirmée ; le volume ne
    /// s'écrit plus d'ici au redémarrage.
    ReadOnly,
    /// De même, et rien n'a changé : le dialogue ne montre qu'un refus.
    Refused,
}

impl Doubt {
    /// Le texte du bandeau.
    #[must_use]
    pub const fn text(self) -> &'static str {
        match self {
            Self::ReadOnly => notice::VOLUME_READ_ONLY,
            Self::Refused => notice::KEYS_NOT_CHANGED,
        }
    }
}

/// Ce que les opérations de clés laissent à dire, partagé entre
/// [`ArdoiseKeys`], qui le pose, le journal ([`Told`]) et le bandeau du
/// bureau.
#[derive(Debug, Default)]
pub struct Aftermath {
    last: Cell<Option<Doubt>>,
    shown: Cell<Option<Doubt>>,
}

impl Aftermath {
    /// Ce que le bandeau doit dire.
    #[must_use]
    pub fn band(&self) -> Option<Doubt> {
        self.shown.get()
    }

    /// Un secret est changé, d'issue `outcome`.
    fn changed(&self, outcome: Outcome) {
        let doubt = (outcome != Outcome::Settled).then_some(Doubt::ReadOnly);
        self.last.set(doubt);
        self.shown.set(doubt);
    }

    /// Une opération a été refusée par `error`. Sans refus du disque, le
    /// bandeau d'avant reste.
    fn refused<E>(&self, error: &Error<E>) {
        let doubt = matches!(error, Error::Refused(Status::Io | Status::Corrupted))
            .then_some(Doubt::Refused);
        self.last.set(doubt);
        if doubt.is_some() {
            self.shown.set(doubt);
        }
    }
}

/// L'issue d'une opération faite, dans les mots de Jaspe.
const fn outcome_of(old: Old) -> Outcome {
    match old {
        Old::Erased => Outcome::Settled,
        Old::Left => Outcome::OldLeft,
        Old::Unsettled => Outcome::Unconfirmed,
    }
}

/// Le refus d'un changement de phrase ou d'une rotation : une réponse perdue
/// (service mort en route) n'est pas un refus, l'issue est inconnue.
fn change_refusal<E>(error: Error<E>) -> KeysError {
    match error {
        Error::Link(_) | Error::Malformed => KeysError::Lost,
        error => refusal(error),
    }
}

/// Le service des clés de Jaspe servi par le service de fichiers de la
/// partition d'essai.
pub struct ArdoiseKeys<L> {
    client: Client<L>,
    aftermath: Rc<Aftermath>,
    /// Ce que le lien attend la prochaine réponse, au plus (ns).
    wait: Rc<Cell<u64>>,
}

/// Ce qu'une lecture de l'état attend, au plus (ns). Comme les suivantes,
/// cette attente est celle du fil des clés ([`crate::relay`]), jamais celle
/// du bureau.
pub const STATE_WAIT_NS: u64 = 2_000_000_000;
/// Ce qu'un verrouillage attend, au plus (ns) : la validation de ce qui
/// attend. Sans réponse, Jaspe le redemande.
pub const LOCK_WAIT_NS: u64 = 3_000_000_000;
/// Ce qu'une demande à secret attend, au plus (ns) : Argon2id, et la
/// validation de ce qui attend.
pub const KEYS_WAIT_NS: u64 = 60_000_000_000;
/// Ce qu'une activation ou une rotation attend, au plus (ns) : elle rescelle
/// chaque fichier, et cesser trop tôt de l'attendre perdrait la clé de
/// secours neuve.
pub const ROTATE_WAIT_NS: u64 = 3_600_000_000_000;

impl<L> core::fmt::Debug for ArdoiseKeys<L> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("ArdoiseKeys").finish_non_exhaustive()
    }
}

impl<L: Link> ArdoiseKeys<L> {
    /// Sur ce lien vers le service (celui de la partition, pas le volume en
    /// mémoire).
    #[must_use]
    pub fn new(link: L) -> Self {
        Self::waiting(link, Rc::default())
    }

    /// Comme [`ArdoiseKeys::new`], sur un lien qui n'attend jamais plus que
    /// `wait` (ns), écrit avant chaque demande. Une échéance passée est une
    /// réponse perdue : issue inconnue, état illisible.
    #[must_use]
    pub fn waiting(link: L, wait: Rc<Cell<u64>>) -> Self {
        Self {
            client: Client::new(link),
            aftermath: Rc::default(),
            wait,
        }
    }

    /// Le client, sa prochaine réponse attendue `wait` nanosecondes au plus.
    fn within(&mut self, wait: u64) -> &mut Client<L> {
        self.wait.set(wait);
        &mut self.client
    }

    /// Ce que ses opérations laissent en suspens, à partager avec
    /// [`Told::after`] et le bandeau du bureau.
    #[must_use]
    pub fn aftermath(&self) -> Rc<Aftermath> {
        Rc::clone(&self.aftermath)
    }
}

/// Le seul effacement de l'assemblage (clés, messages, réseau) : celui
/// d'Ardoise (écritures volatiles puis barrière du compilateur, que
/// l'optimisation ne peut ôter, même juste avant la fin de vie ou la
/// libération de la zone).
pub use ardoise_proto::wipe;

/// Ce que le dialogue entend d'un refus. Chaque `Status` a son bras, sans
/// bras par défaut : un `Status` neuf ne compile pas sans son sens.
fn refusal<E>(error: Error<E>) -> KeysError {
    match error {
        Error::Refused(status) => match status {
            // Phrase ou clé de secours qui n'ouvre rien.
            Status::BadSecret => KeysError::WrongSecret,
            Status::NoEntropy => KeysError::NoEntropy,
            // Pas le client des clés, ou poignée dérivée.
            Status::Denied => KeysError::Denied,
            // Déjà chiffré, rien à déverrouiller, phrase hors bornes, volume
            // abîmé ou en lecture seule… : le service ne sert pas la
            // demande, le dialogue n'a rien de plus juste à dire.
            Status::NotFound
            | Status::Exists
            | Status::NotADirectory
            | Status::NotAFile
            | Status::NotEmpty
            | Status::InvalidName
            | Status::NoSpace
            | Status::TooLarge
            | Status::QuotaExceeded
            | Status::ReadOnly
            | Status::InvalidMove
            | Status::Locked
            | Status::Integrity
            | Status::Corrupted
            | Status::Io
            // Opérations de clés seulement, qui la lisent avant.
            | Status::Unsettled
            | Status::Unsupported
            | Status::Limit
            | Status::TooManyHandles
            | Status::BadHandle
            | Status::BadRequest
            | Status::NotALink => KeysError::Unavailable,
        },
        Error::Unsendable | Error::Link(_) | Error::Malformed => KeysError::Unavailable,
    }
}

impl<L: Link> Keys for ArdoiseKeys<L> {
    fn state(&mut self) -> Result<KeyState, KeysError> {
        let state = self.within(STATE_WAIT_NS).key_state();
        Ok(match state.map_err(refusal)? {
            Wire::Clear => KeyState::Clear,
            Wire::Locked => KeyState::Locked,
            Wire::Unlocked => KeyState::Unlocked,
        })
    }

    fn unlock(&mut self, phrase: &[u8]) -> Result<(), KeysError> {
        self.within(KEYS_WAIT_NS)
            .unlock(false, phrase)
            .map_err(refusal)
    }

    /// Une clé mal formée n'est pas envoyée : elle n'ouvre rien.
    fn unlock_with_recovery(&mut self, key: &[u8]) -> Result<(), KeysError> {
        let Some(mut raw) = parse_recovery(key) else {
            return Err(KeysError::WrongSecret);
        };
        let outcome = self
            .within(KEYS_WAIT_NS)
            .unlock(true, &raw)
            .map_err(refusal);
        wipe(&mut raw);
        outcome
    }

    fn activate(&mut self, phrase: &[u8]) -> Result<Vec<u8>, KeysError> {
        let raw = self
            .within(ROTATE_WAIT_NS)
            .activate(phrase)
            .map_err(refusal)?;
        Ok(shown(raw))
    }

    fn change_passphrase(&mut self, old: &[u8], new: &[u8]) -> Result<Outcome, KeysError> {
        let outcome = match self.within(KEYS_WAIT_NS).change_passphrase(old, new) {
            Ok(old) => outcome_of(old),
            // Ardoise le rend par un refus : l'une des deux phrases ouvrira.
            Err(Error::Refused(Status::Unsettled)) => Outcome::Unconfirmed,
            Err(e) => {
                self.aftermath.refused(&e);
                return Err(change_refusal(e));
            }
        };
        self.aftermath.changed(outcome);
        Ok(outcome)
    }

    /// La rotation d'Ardoise sous la même phrase : clé maîtresse et clé de
    /// secours neuves, chaque fichier rescellé. La clé rendue est toujours
    /// montrée, même quand le disque n'a pas confirmé
    /// ([`Outcome::Unconfirmed`]) : si la rotation a tenu, c'est la seule
    /// qui vaille.
    fn new_recovery(&mut self, phrase: &[u8]) -> Result<(Vec<u8>, Outcome), KeysError> {
        match self.within(ROTATE_WAIT_NS).rotate(phrase, phrase) {
            Ok((raw, old)) => {
                let outcome = outcome_of(old);
                self.aftermath.changed(outcome);
                Ok((shown(raw), outcome))
            }
            // Issue incertaine et aucune clé à montrer : comme une réponse
            // perdue, l'ancienne ne vaut peut-être plus.
            Err(Error::Refused(Status::Unsettled)) => {
                self.aftermath.changed(Outcome::Unconfirmed);
                Err(KeysError::Lost)
            }
            Err(e) => {
                self.aftermath.refused(&e);
                Err(change_refusal(e))
            }
        }
    }

    /// Ardoise valide d'abord ce qui attend, puis oublie la clé du volume.
    fn lock(&mut self) -> Result<(), KeysError> {
        self.within(LOCK_WAIT_NS).lock().map_err(refusal)
    }
}

/// Le texte d'une clé de secours rendue, à montrer une fois ; les copies
/// brute et de travail sont effacées.
fn shown(mut raw: [u8; RECOVERY_LEN]) -> Vec<u8> {
    let mut text = recovery_text(&raw);
    wipe(&mut raw);
    let shown = text.to_vec();
    wipe(&mut text);
    shown
}

/// Relit l'état des clés pour préciser la réponse du service de fichiers :
/// un volume chiffré et fermé ouvre encore sa racine (seuls les domaines
/// privés sont scellés), ou répond `Denied` quand une coupure l'a laissé
/// sans `home` (Ardoise 0.21.3) ; il est dit [`Probe::Locked`] dès que les
/// clés le disent fermé. Un état illisible alors que le service répond est
/// relu jusqu'à `tries` fois, `pause` entre deux lectures : une erreur
/// passagère ne laisse rien. Toujours illisible, il ne vaut jamais
/// ouvert : [`Probe::KeysUnread`], un état à part, ni ouvert ni fermé. Un
/// service muet le reste. `state` rend à chaque appel une lecture neuve.
///
/// [`Probe::Locked`]: crate::files::Probe::Locked
/// [`Probe::KeysUnread`]: crate::files::Probe::KeysUnread
pub fn refine(
    mut state: impl FnMut() -> Result<KeyState, KeysError>,
    probe: crate::files::Probe,
    tries: u32,
    mut pause: impl FnMut(),
) -> crate::files::Probe {
    use crate::files::Probe;
    for attempt in 1..=tries.max(1) {
        match state() {
            Ok(KeyState::Locked) => return Probe::Locked,
            Ok(KeyState::Clear | KeyState::Unlocked) => return probe,
            Err(_) if probe != Probe::Answers => return probe,
            Err(_) if attempt < tries => pause(),
            Err(_) => {}
        }
    }
    Probe::KeysUnread
}

/// Une demande, sans ses secrets : ce que `Told` dit de son issue.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Asked {
    Unlock,
    Recovery,
    Activate,
    Change,
    NewRecovery,
    Lock,
}

impl Asked {
    const fn of(call: &KeysCall<'_>) -> Self {
        match call {
            KeysCall::Unlock(_) => Self::Unlock,
            KeysCall::UnlockWithRecovery(_) => Self::Recovery,
            KeysCall::Activate(_) => Self::Activate,
            KeysCall::ChangePassphrase { .. } => Self::Change,
            KeysCall::NewRecovery(_) => Self::NewRecovery,
            KeysCall::Lock => Self::Lock,
        }
    }

    /// Ce que le journal dit d'une demande qui a réussi.
    const fn done(self) -> &'static [u8] {
        match self {
            Self::Unlock => b"keys: unlocked by the passphrase",
            Self::Recovery => b"keys: unlocked by the recovery key",
            Self::Activate => b"keys: volume protected, recovery key received",
            Self::Change => b"keys: passphrase changed, recovery key unchanged",
            Self::NewRecovery => b"keys: new recovery key received, the old one opens nothing",
            Self::Lock => b"keys: locked on demand, volume closed",
        }
    }
}

/// Un service des clés dont chaque issue est dite par `say` (au journal du
/// noyau, pour les scénarios et le diagnostic) : l'état lu, déverrouillé
/// par la phrase ou par la clé de secours, secret refusé, volume protégé,
/// phrase changée, clé de secours neuve, verrouillé, refus du service. Il
/// vit dans le fil des clés ([`crate::relay`]) : chaque ligne s'écrit quand
/// la chose est faite, pas quand le bureau l'apprend. Jamais un secret, ni
/// sa longueur. Chaque demande passe au service : aucune n'a le
/// refus par défaut du trait.
pub struct Told<K, F> {
    keys: K,
    say: F,
    /// Le dernier état dit : relu sans changement, il n'est pas redit.
    last: Option<Result<KeyState, KeysError>>,
    /// Ce que la dernière opération de clés a laissé en suspens.
    aftermath: Rc<Aftermath>,
}

impl<K, F> core::fmt::Debug for Told<K, F> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("Told").finish_non_exhaustive()
    }
}

impl<K: Keys, F: FnMut(&[u8])> Told<K, F> {
    /// `keys`, dont les issues sont dites par `say`.
    pub fn new(keys: K, say: F) -> Self {
        Self::after(keys, say, Rc::default())
    }

    /// Comme [`Told::new`] ; dit aussi ce que les opérations de clés
    /// laissent en suspens ([`ArdoiseKeys::aftermath`]).
    pub const fn after(keys: K, say: F, aftermath: Rc<Aftermath>) -> Self {
        Self {
            keys,
            say,
            last: None,
            aftermath,
        }
    }

    fn refused(&mut self, error: KeysError) {
        (self.say)(match error {
            KeysError::Lost => b"keys: answer lost, outcome unknown",
            KeysError::WrongSecret => b"keys: wrong secret, still locked",
            KeysError::NoEntropy => b"keys: no entropy, nothing encrypted",
            KeysError::Denied => b"keys: refused to the desktop",
            KeysError::Unavailable => b"keys: key service unavailable",
            KeysError::Busy => b"keys: busy, request not sent",
        });
    }

    /// Dit la fin de `asked` ; `result` porte l'issue d'un changement de
    /// phrase ou de clé de secours, `None` pour toute autre demande.
    fn tell(&mut self, asked: Asked, result: Result<Option<Outcome>, KeysError>) {
        let changes = matches!(asked, Asked::Change | Asked::NewRecovery);
        let refused = changes && self.aftermath.last.get() == Some(Doubt::Refused);
        match result {
            Ok(Some(Outcome::OldLeft)) => {
                (self.say)(b"keys: changed, old secret NOT erased from the disk");
            }
            Ok(Some(Outcome::Unconfirmed)) => (self.say)(if asked == Asked::Change {
                b"keys: passphrase change NOT confirmed by the disk".as_slice()
            } else {
                b"keys: recovery key change NOT confirmed by the disk, new key received"
            }),
            Ok(Some(Outcome::Settled) | None) => (self.say)(asked.done()),
            Err(KeysError::Lost) if asked == Asked::Change => {
                (self.say)(b"keys: passphrase change without an answer, outcome unknown");
            }
            Err(KeysError::Lost) if asked == Asked::NewRecovery => (self.say)(
                b"keys: recovery key change without an answer, outcome unknown, no key received",
            ),
            Err(KeysError::Unavailable) if refused => {
                (self.say)(b"keys: not changed, the disk refused");
            }
            Err(error) => self.refused(error),
        }
    }
}

impl<K: Keys, F: FnMut(&[u8])> Keys for Told<K, F> {
    fn state(&mut self) -> Result<KeyState, KeysError> {
        let state = self.keys.state();
        if self.last.replace(state) == Some(state) {
            return state;
        }
        match state {
            Ok(KeyState::Clear) => (self.say)(b"keys: volume in clear"),
            Ok(KeyState::Locked) => (self.say)(b"keys: volume locked"),
            Ok(KeyState::Unlocked) => (self.say)(b"keys: volume open"),
            Err(error) => self.refused(error),
        }
        state
    }

    fn unlock(&mut self, phrase: &[u8]) -> Result<(), KeysError> {
        let outcome = self.keys.unlock(phrase);
        self.tell(
            Asked::Unlock,
            outcome.as_ref().map(|_| None).map_err(|e| *e),
        );
        outcome
    }

    fn unlock_with_recovery(&mut self, key: &[u8]) -> Result<(), KeysError> {
        let outcome = self.keys.unlock_with_recovery(key);
        self.tell(
            Asked::Recovery,
            outcome.as_ref().map(|_| None).map_err(|e| *e),
        );
        outcome
    }

    fn activate(&mut self, phrase: &[u8]) -> Result<Vec<u8>, KeysError> {
        let outcome = self.keys.activate(phrase);
        self.tell(
            Asked::Activate,
            outcome.as_ref().map(|_| None).map_err(|e| *e),
        );
        outcome
    }

    fn change_passphrase(&mut self, old: &[u8], new: &[u8]) -> Result<Outcome, KeysError> {
        let outcome = self.keys.change_passphrase(old, new);
        self.tell(Asked::Change, outcome.map(Some));
        outcome
    }

    fn new_recovery(&mut self, phrase: &[u8]) -> Result<(Vec<u8>, Outcome), KeysError> {
        let outcome = self.keys.new_recovery(phrase);
        self.tell(
            Asked::NewRecovery,
            outcome.as_ref().map(|(_, o)| Some(*o)).map_err(|e| *e),
        );
        outcome
    }

    fn lock(&mut self) -> Result<(), KeysError> {
        let outcome = self.keys.lock();
        self.tell(Asked::Lock, outcome.as_ref().map(|_| None).map_err(|e| *e));
        outcome
    }
}

/// Délai le plus long entre deux essais de secret (ms).
pub const PAUSE_MAX_MS: u64 = 30_000;

/// Ce que le dialogue de Jaspe attend une réponse (ms) : le délai entre deux
/// essais, l'attente du service, et une marge. Le fil des clés répond donc
/// toujours avant, ne serait-ce qu'une réponse perdue.
pub const PROOF_DEADLINE_MS: u64 = PAUSE_MAX_MS + KEYS_WAIT_NS / 1_000_000 + 10_000;

/// Pas du compteur de secours de [`Paced`] quand l'horloge ne répond pas :
/// chaque consultation compte pour 100 ms.
pub const FALLBACK_STEP_MS: u64 = 100;

/// Le délai (ms) imposé avant l'essai qui suit `failures` secrets refusés
/// d'affilée : aucun avant le premier refus, puis 1 s, doublé à chaque
/// refus, jamais plus de [`PAUSE_MAX_MS`].
#[must_use]
pub const fn pause_after(failures: u32) -> u64 {
    if failures == 0 {
        return 0;
    }
    let doubled = if failures > 16 {
        u64::MAX
    } else {
        1_000_u64 << (failures - 1)
    };
    if doubled > PAUSE_MAX_MS {
        PAUSE_MAX_MS
    } else {
        doubled
    }
}

/// La demande vérifie-t-elle un secret ? Celles-là seules attendent.
const fn checks(asked: Asked) -> bool {
    !matches!(asked, Asked::Activate | Asked::Lock)
}

/// Une demande mise en attente, de son délai ou du fil des clés : les
/// secrets prêtés par le dialogue y sont copiés (le dialogue efface les
/// siens dès que `start` rend la main), chacun en une seule allocation de
/// sa taille exacte, effacée par [`wipe`] dès qu'elle a servi ou qu'elle
/// est abandonnée.
pub(crate) struct Pending {
    asked: Asked,
    first: Vec<u8>,
    second: Vec<u8>,
}

impl Pending {
    /// Copie exacte, sans réallocation : une seule place à effacer.
    fn copy(secret: &[u8]) -> Vec<u8> {
        let mut copy = Vec::with_capacity(secret.len());
        copy.extend_from_slice(secret);
        copy
    }

    /// La demande, secrets copiés.
    pub(crate) fn of(call: KeysCall<'_>) -> Self {
        let asked = Asked::of(&call);
        let (first, second) = match call {
            KeysCall::Unlock(s)
            | KeysCall::UnlockWithRecovery(s)
            | KeysCall::NewRecovery(s)
            | KeysCall::Activate(s) => (s, &[][..]),
            KeysCall::ChangePassphrase { old, new } => (old, new),
            KeysCall::Lock => (&[][..], &[][..]),
        };
        Self {
            asked,
            first: Self::copy(first),
            second: Self::copy(second),
        }
    }

    /// La demande, sur les copies.
    pub(crate) fn call(&self) -> KeysCall<'_> {
        match self.asked {
            Asked::Unlock => KeysCall::Unlock(&self.first),
            Asked::Recovery => KeysCall::UnlockWithRecovery(&self.first),
            Asked::NewRecovery => KeysCall::NewRecovery(&self.first),
            Asked::Change => KeysCall::ChangePassphrase {
                old: &self.first,
                new: &self.second,
            },
            Asked::Activate => KeysCall::Activate(&self.first),
            Asked::Lock => KeysCall::Lock,
        }
    }

    #[cfg(test)]
    fn parts(&self) -> [&Vec<u8>; 2] {
        [&self.first, &self.second]
    }

    fn wipe(&mut self) {
        wipe(&mut self.first);
        wipe(&mut self.second);
    }
}

impl Drop for Pending {
    fn drop(&mut self) {
        self.wipe();
    }
}

/// Un service des clés qui impose un délai croissant entre deux essais de
/// secret ([`pause_after`]) : Ardoise ne limite pas les essais, et chacun
/// coûte environ 0,5 s d'Argon2id. L'essai qui arrive trop tôt attend son
/// tour sans figer le bureau : `start` rend [`Started::Waiting`] et la
/// réponse vient par `poll` une fois le délai passé (le dialogue dit
/// « Vérification… ») ; un appel direct trop tôt est refusé
/// ([`KeysError::Busy`]). Le compte des refus est en mémoire : un
/// redémarrage le remet à zéro. `clock` rend l'heure monotone en ms.
pub struct Paced<K, C> {
    keys: K,
    clock: C,
    failures: u32,
    /// Heure avant laquelle aucun secret n'est essayé.
    next: u64,
    /// Dernière heure connue : la plus grande lue, ou celle du compteur de
    /// secours quand l'horloge ne répond pas (jamais en arrière).
    seen: u64,
    pending: Option<Pending>,
    /// La demande a été passée au service, qui répondra par `poll`.
    passed: Option<Asked>,
    /// La demande en attente a été annulée par un verrouillage : elle
    /// aurait rouvert le volume après lui.
    cancelled: bool,
}

impl<K, C> core::fmt::Debug for Paced<K, C> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("Paced")
            .field("failures", &self.failures)
            .field("next", &self.next)
            .finish_non_exhaustive()
    }
}

impl<K: Keys, C: FnMut() -> Option<u64>> Paced<K, C> {
    /// `keys`, essais de secret espacés selon `clock` (millisecondes ;
    /// `None` : horloge illisible).
    pub const fn new(keys: K, clock: C) -> Self {
        Self {
            keys,
            clock,
            failures: 0,
            next: 0,
            seen: 0,
            pending: None,
            passed: None,
            cancelled: false,
        }
    }

    /// Compte l'issue d'une demande qui vérifie un secret.
    fn count<T>(&mut self, asked: Asked, outcome: &Result<T, KeysError>) {
        if !checks(asked) {
            return;
        }
        match outcome {
            Ok(_) => self.failures = 0,
            Err(KeysError::WrongSecret) => {
                self.failures = self.failures.saturating_add(1);
                // Horloge illisible au refus : le délai maximal, jamais
                // aucun.
                let (now, read) = self.now();
                let pause = if read {
                    pause_after(self.failures)
                } else {
                    PAUSE_MAX_MS
                };
                self.next = now.saturating_add(pause);
            }
            Err(_) => {}
        }
    }

    /// L'heure, et si elle a été lue. Horloge illisible : le compteur de
    /// secours avance de [`FALLBACK_STEP_MS`] à chaque consultation, si
    /// bien qu'une attente finit toujours (jamais infinie), après au moins
    /// autant de tours que le délai en compte.
    fn now(&mut self) -> (u64, bool) {
        match (self.clock)() {
            Some(read) => {
                self.seen = self.seen.max(read);
                (self.seen, true)
            }
            None => {
                self.seen = self.seen.saturating_add(FALLBACK_STEP_MS);
                (self.seen, false)
            }
        }
    }

    /// Trop tôt pour essayer un secret ?
    fn early(&mut self) -> bool {
        self.now().0 < self.next
    }

    /// Passe `call` au service et compte son issue.
    fn pass(&mut self, call: KeysCall<'_>) -> Started {
        let asked = Asked::of(&call);
        let started = self.keys.start(call);
        match &started {
            Started::Done(outcome) => self.count(asked, outcome),
            Started::Waiting => self.passed = Some(asked),
        }
        started
    }

    fn direct<T>(
        &mut self,
        asked: Asked,
        call: impl FnOnce(&mut K) -> Result<T, KeysError>,
    ) -> Result<T, KeysError> {
        if self.pending.is_some() || self.passed.is_some() || (checks(asked) && self.early()) {
            return Err(KeysError::Busy);
        }
        let outcome = call(&mut self.keys);
        self.count(asked, &outcome);
        outcome
    }
}

impl<K: Keys, C: FnMut() -> Option<u64>> Keys for Paced<K, C> {
    fn state(&mut self) -> Result<KeyState, KeysError> {
        self.keys.state()
    }

    fn unlock(&mut self, phrase: &[u8]) -> Result<(), KeysError> {
        self.direct(Asked::Unlock, |k| k.unlock(phrase))
    }

    fn unlock_with_recovery(&mut self, key: &[u8]) -> Result<(), KeysError> {
        self.direct(Asked::Recovery, |k| k.unlock_with_recovery(key))
    }

    fn activate(&mut self, phrase: &[u8]) -> Result<Vec<u8>, KeysError> {
        self.direct(Asked::Activate, |k| k.activate(phrase))
    }

    fn change_passphrase(&mut self, old: &[u8], new: &[u8]) -> Result<Outcome, KeysError> {
        self.direct(Asked::Change, |k| k.change_passphrase(old, new))
    }

    fn new_recovery(&mut self, phrase: &[u8]) -> Result<(Vec<u8>, Outcome), KeysError> {
        self.direct(Asked::NewRecovery, |k| k.new_recovery(phrase))
    }

    /// Jamais retenu, ni par le délai ni par une demande en vol.
    fn lock(&mut self) -> Result<(), KeysError> {
        self.cancelled |= self.pending.take().is_some();
        self.keys.lock()
    }

    fn deadline(&self, call: &KeysCall<'_>) -> Option<u64> {
        self.keys.deadline(call)
    }

    fn abandon(&mut self) -> bool {
        let gone = self.passed.is_none() || self.keys.abandon();
        if gone {
            self.pending = None;
            self.passed = None;
            self.cancelled = false;
        }
        gone
    }

    fn start(&mut self, call: KeysCall<'_>) -> Started {
        if self.pending.is_some() || self.passed.is_some() || self.cancelled {
            return Started::Done(Err(KeysError::Busy));
        }
        if checks(Asked::of(&call)) && self.early() {
            self.pending = Some(Pending::of(call));
            return Started::Waiting;
        }
        self.pass(call)
    }

    fn poll(&mut self) -> Option<Result<KeysReply, KeysError>> {
        if core::mem::take(&mut self.cancelled) {
            return Some(Err(KeysError::Busy));
        }
        if let Some(asked) = self.passed {
            let outcome = self.keys.poll()?;
            self.passed = None;
            self.count(asked, &outcome);
            return Some(outcome);
        }
        if self.pending.is_none() || self.early() {
            return None;
        }
        let pending = self.pending.take()?;
        let started = self.pass(pending.call());
        drop(pending);
        match started {
            Started::Done(outcome) => Some(outcome),
            Started::Waiting => None,
        }
    }
}

/// Image d'essai seulement (scénario `cles-illisibles`) : les `left`
/// premières lectures de l'état échouent comme un service des clés qui ne
/// répond pas ; tout le reste passe tel quel. Ardoise ne sait pas rendre
/// son état illisible sur commande : c'est le bureau d'essai qui le fait.
pub struct FailingReads<K> {
    keys: K,
    left: u32,
}

impl<K> core::fmt::Debug for FailingReads<K> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("FailingReads")
            .field("left", &self.left)
            .finish_non_exhaustive()
    }
}

impl<K: Keys> FailingReads<K> {
    /// `keys`, dont les `left` premières lectures de l'état échouent.
    pub const fn new(keys: K, left: u32) -> Self {
        Self { keys, left }
    }
}

impl<K: Keys> Keys for FailingReads<K> {
    fn state(&mut self) -> Result<KeyState, KeysError> {
        if self.left > 0 {
            self.left -= 1;
            return Err(KeysError::Unavailable);
        }
        self.keys.state()
    }

    fn unlock(&mut self, phrase: &[u8]) -> Result<(), KeysError> {
        self.keys.unlock(phrase)
    }

    fn unlock_with_recovery(&mut self, key: &[u8]) -> Result<(), KeysError> {
        self.keys.unlock_with_recovery(key)
    }

    fn activate(&mut self, phrase: &[u8]) -> Result<Vec<u8>, KeysError> {
        self.keys.activate(phrase)
    }

    fn change_passphrase(&mut self, old: &[u8], new: &[u8]) -> Result<Outcome, KeysError> {
        self.keys.change_passphrase(old, new)
    }

    fn new_recovery(&mut self, phrase: &[u8]) -> Result<(Vec<u8>, Outcome), KeysError> {
        self.keys.new_recovery(phrase)
    }

    fn lock(&mut self) -> Result<(), KeysError> {
        self.keys.lock()
    }
}

/// Un service des clés qui note dans `read` qu'une lecture de l'état a
/// réussi : le bureau retire alors le bandeau « état des clés illisible »
/// posé au démarrage. Tout le reste passe tel quel.
pub struct Heard<K> {
    keys: K,
    read: Rc<Cell<bool>>,
}

impl<K> core::fmt::Debug for Heard<K> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("Heard").finish_non_exhaustive()
    }
}

impl<K: Keys> Heard<K> {
    /// `keys`, dont chaque lecture réussie de l'état est notée dans `read`.
    pub const fn new(keys: K, read: Rc<Cell<bool>>) -> Self {
        Self { keys, read }
    }
}

impl<K: Keys> Keys for Heard<K> {
    fn state(&mut self) -> Result<KeyState, KeysError> {
        let state = self.keys.state();
        if state.is_ok() {
            self.read.set(true);
        }
        state
    }

    fn unlock(&mut self, phrase: &[u8]) -> Result<(), KeysError> {
        self.keys.unlock(phrase)
    }

    fn unlock_with_recovery(&mut self, key: &[u8]) -> Result<(), KeysError> {
        self.keys.unlock_with_recovery(key)
    }

    fn activate(&mut self, phrase: &[u8]) -> Result<Vec<u8>, KeysError> {
        self.keys.activate(phrase)
    }

    fn change_passphrase(&mut self, old: &[u8], new: &[u8]) -> Result<Outcome, KeysError> {
        self.keys.change_passphrase(old, new)
    }

    fn new_recovery(&mut self, phrase: &[u8]) -> Result<(Vec<u8>, Outcome), KeysError> {
        self.keys.new_recovery(phrase)
    }

    fn lock(&mut self) -> Result<(), KeysError> {
        self.keys.lock()
    }

    fn start(&mut self, call: KeysCall<'_>) -> Started {
        self.keys.start(call)
    }

    fn poll(&mut self) -> Option<Result<KeysReply, KeysError>> {
        self.keys.poll()
    }

    fn deadline(&self, call: &KeysCall<'_>) -> Option<u64> {
        self.keys.deadline(call)
    }

    fn abandon(&mut self) -> bool {
        self.keys.abandon()
    }
}

/// Les shells suivent le verrou, que tient Jaspe et lui seul : son automate
/// dit si le bureau est ouvert ou fermé, et quelle preuve l'ouvre. Rien ici
/// n'en juge ni ne change l'état lu.
///
/// À chaque verrouillage, et dès qu'un état lu ouvert ne l'est plus, les
/// shells sont coupés de leur fenêtre et leur mort demandée ; un autre fil
/// l'obtient ([`Shells::bury`]). D'ici là aucun secret n'est passé au
/// service : la preuve que Jaspe attend ne peut pas venir, et le volume ne se
/// rouvre pas devant eux. **Rien ici n'attend** : l'avancement se lit.
///
/// Un état lu fermé après avoir pu être ouvert est noté dans `locked` : le
/// bureau fait alors oublier à `reglagesd` ce qu'il a lu du volume.
pub struct Locks<K> {
    keys: K,
    locked: Rc<Cell<bool>>,
    shells: &'static Shells,
    /// Le dernier état lu était « ouvert ».
    open: bool,
    /// Le volume a pu être lu depuis qu'il a été dit fermé.
    read: bool,
}

impl<K> core::fmt::Debug for Locks<K> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("Locks").finish_non_exhaustive()
    }
}

impl<K: Keys> Locks<K> {
    /// `keys`, dont les verrouillages font fermer `shells`.
    pub const fn new(keys: K, locked: Rc<Cell<bool>>, shells: &'static Shells) -> Self {
        Self {
            keys,
            locked,
            shells,
            open: false,
            read: false,
        }
    }

    /// Un secret peut-il être essayé ? Les shells d'avant le verrouillage
    /// doivent être morts.
    fn may_open(&self) -> Result<(), KeysError> {
        if self.shells.closing() {
            Err(KeysError::Busy)
        } else {
            Ok(())
        }
    }
}

impl<K: Keys> Keys for Locks<K> {
    fn state(&mut self) -> Result<KeyState, KeysError> {
        let state = self.keys.state();
        if matches!(state, Ok(KeyState::Clear | KeyState::Unlocked)) {
            self.open = true;
            self.read = true;
        } else if core::mem::take(&mut self.open) {
            self.shells.cut();
        }
        if state == Ok(KeyState::Locked) && core::mem::take(&mut self.read) {
            self.locked.set(true);
        }
        state
    }

    fn unlock(&mut self, phrase: &[u8]) -> Result<(), KeysError> {
        self.may_open()?;
        self.keys.unlock(phrase)
    }

    fn unlock_with_recovery(&mut self, key: &[u8]) -> Result<(), KeysError> {
        self.may_open()?;
        self.keys.unlock_with_recovery(key)
    }

    fn activate(&mut self, phrase: &[u8]) -> Result<Vec<u8>, KeysError> {
        self.may_open()?;
        self.keys.activate(phrase)
    }

    fn change_passphrase(&mut self, old: &[u8], new: &[u8]) -> Result<Outcome, KeysError> {
        self.keys.change_passphrase(old, new)
    }

    fn new_recovery(&mut self, phrase: &[u8]) -> Result<(Vec<u8>, Outcome), KeysError> {
        self.keys.new_recovery(phrase)
    }

    fn lock(&mut self) -> Result<(), KeysError> {
        // La demande part d'abord ; elle n'attend rien.
        let outcome = self.keys.lock();
        self.shells.cut();
        outcome
    }

    fn start(&mut self, call: KeysCall<'_>) -> Started {
        if matches!(
            call,
            KeysCall::Unlock(_) | KeysCall::UnlockWithRecovery(_) | KeysCall::Activate(_)
        ) && let Err(e) = self.may_open()
        {
            return Started::Done(Err(e));
        }
        self.keys.start(call)
    }

    fn poll(&mut self) -> Option<Result<KeysReply, KeysError>> {
        self.keys.poll()
    }

    fn deadline(&self, call: &KeysCall<'_>) -> Option<u64> {
        self.keys.deadline(call)
    }

    fn abandon(&mut self) -> bool {
        self.keys.abandon()
    }
}

#[cfg(test)]
mod tests {
    extern crate std;
    use alloc::format;
    use alloc::rc::Rc;
    use alloc::string::String;
    use core::cell::{Cell, RefCell};

    use ardoise_core::{
        BuildOptions, Dir, EntropySource, Entry, FsWriter, MemDevice, RandomError, WriteOptions,
        build,
    };
    use ardoise_proto::{DATA_MAX, Hidden, RECOVERY_TEXT_LEN, Reply, Words};
    use ardoise_serve::{ArdoiseVolume, Server, parse_table};

    use super::*;

    type Shared = Rc<RefCell<Server<ArdoiseVolume<MemDevice>>>>;

    /// Table d'essai : le bureau est le client des clés, `reseau` non.
    const TABLE: &[u8] = b"17:bureau:partage+cles:2G/200000;15:reseau:prive:256K/32:.reseau";
    const BUREAU: u64 = 17;
    const RESEAU: u64 = 15;
    /// Phrases d'essai publiques.
    const PHRASE: &[u8] = b"phrase d'essai de l'assemblage";

    /// Le vrai serveur d'Ardoise dans le processus de l'essai.
    struct Loop {
        server: Shared,
        caller: u64,
        down: Rc<Cell<bool>>,
    }

    impl Link for Loop {
        type Error = ();

        fn call(
            &mut self,
            words: Words,
            data: &[u8],
            reply: &mut [u8; DATA_MAX],
        ) -> Result<(Words, usize), ()> {
            if self.down.get() {
                return Err(());
            }
            Ok(self
                .server
                .borrow_mut()
                .serve(self.caller, words, data, 1_000, reply))
        }
    }

    /// Un service qui refuse tout d'un même statut.
    struct Refusing(Status);

    impl Link for Refusing {
        type Error = ();

        fn call(
            &mut self,
            _: Words,
            _: &[u8],
            reply: &mut [u8; DATA_MAX],
        ) -> Result<(Words, usize), ()> {
            Reply::Refused(self.0).encode(reply).ok_or(())
        }
    }

    /// Un service qui rend dans l'ordre les réponses prévues.
    struct Scripted(Vec<Reply<'static>>);

    impl Link for Scripted {
        type Error = ();

        fn call(
            &mut self,
            _: Words,
            _: &[u8],
            reply: &mut [u8; DATA_MAX],
        ) -> Result<(Words, usize), ()> {
            self.0.remove(0).encode(reply).ok_or(())
        }
    }

    /// Chaque issue d'Ardoise 0.22.0 a la sienne chez Jaspe, dont le
    /// dialogue a les mots ; la clé neuve est rendue même sans confirmation.
    /// Le bandeau dit le refus du disque. Une autre demande ne le fait pas taire,
    /// une opération entièrement réussie le lève.
    #[test]
    fn what_a_key_change_leaves_behind_is_told() {
        const RAW: [u8; 32] = [7; 32];
        let new_key = |old| Reply::NewKey {
            key: Hidden(&RAW),
            old,
        };
        let (said, say) = journal();
        let inner = ArdoiseKeys::new(Scripted(alloc::vec![
            new_key(Old::Unsettled),
            Reply::Refused(Status::BadSecret),
            new_key(Old::Left),
            Reply::Refused(Status::Unsettled),
            Reply::Refused(Status::Unsettled),
            Reply::Rekeyed(Old::Left),
            Reply::Refused(Status::Io),
            Reply::Refused(Status::ReadOnly),
            Reply::Rekeyed(Old::Erased),
        ]));
        let aftermath = inner.aftermath();
        let mut k = Told::after(inner, say, Rc::clone(&aftermath));
        let key = recovery_text(&RAW).to_vec();
        for (outcome, band) in [
            (Ok((key.clone(), Outcome::Unconfirmed)), Doubt::ReadOnly),
            (Err(KeysError::WrongSecret), Doubt::ReadOnly),
            (Ok((key, Outcome::OldLeft)), Doubt::ReadOnly),
            (Err(KeysError::Lost), Doubt::ReadOnly),
        ] {
            assert_eq!(k.new_recovery(PHRASE), outcome);
            assert_eq!(aftermath.band(), Some(band));
        }
        for (outcome, band) in [
            (Ok(Outcome::Unconfirmed), Some(Doubt::ReadOnly)),
            (Ok(Outcome::OldLeft), Some(Doubt::ReadOnly)),
            (Err(KeysError::Unavailable), Some(Doubt::Refused)),
            (Err(KeysError::Unavailable), Some(Doubt::Refused)),
            (Ok(Outcome::Settled), None),
        ] {
            assert_eq!(k.change_passphrase(PHRASE, PHRASE), outcome);
            assert_eq!(aftermath.band(), band);
        }
        assert_eq!(
            String::from_utf8(said.borrow().clone()).unwrap(),
            "keys: recovery key change NOT confirmed by the disk, new key received\n\
             keys: wrong secret, still locked\n\
             keys: changed, old secret NOT erased from the disk\n\
             keys: recovery key change without an answer, outcome unknown, no key received\n\
             keys: passphrase change NOT confirmed by the disk\n\
             keys: changed, old secret NOT erased from the disk\n\
             keys: not changed, the disk refused\n\
             keys: key service unavailable\n\
             keys: passphrase changed, recovery key unchanged\n"
        );
    }

    /// Le service meurt pendant un changement de clé : l'issue est inconnue,
    /// et dite telle par le dialogue seul, qui reste jusqu'à ce qu'elle soit
    /// lue ; une demande qui n'est pas partie est un refus.
    #[test]
    fn an_answer_lost_during_a_key_change_is_told_as_unknown() {
        struct Dead;
        impl Link for Dead {
            type Error = ();
            fn call(
                &mut self,
                _: Words,
                _: &[u8],
                _: &mut [u8; DATA_MAX],
            ) -> Result<(Words, usize), ()> {
                Err(())
            }
        }
        let (said, say) = journal();
        let inner = ArdoiseKeys::new(Dead);
        let aftermath = inner.aftermath();
        let mut k = Told::after(inner, say, Rc::clone(&aftermath));
        assert_eq!(k.new_recovery(&[]), Err(KeysError::Unavailable));
        assert_eq!(aftermath.band(), None);
        assert_eq!(k.new_recovery(PHRASE), Err(KeysError::Lost));
        assert_eq!(k.change_passphrase(PHRASE, PHRASE), Err(KeysError::Lost));
        assert_eq!(aftermath.band(), None);
        assert_eq!(
            String::from_utf8(said.borrow().clone()).unwrap(),
            "keys: key service unavailable\n\
             keys: recovery key change without an answer, outcome unknown, no key received\n\
             keys: passphrase change without an answer, outcome unknown\n"
        );
    }

    /// Aléa d'essai à graine fixée (SplitMix64) ; `None` : aucun aléa.
    struct Fixed(Option<u64>);

    impl EntropySource for Fixed {
        fn fill(&mut self, out: &mut [u8]) -> Result<(), RandomError> {
            let Some(state) = self.0.as_mut() else {
                return Err(RandomError);
            };
            for chunk in out.chunks_mut(8) {
                *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
                let mut z = *state;
                z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
                z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
                z ^= z >> 31;
                let bytes = z.to_le_bytes();
                chunk.copy_from_slice(bytes.get(..chunk.len()).unwrap_or_default());
            }
            Ok(())
        }
    }

    fn blank() -> MemDevice {
        let mut device = MemDevice::new(2048);
        let opts = BuildOptions {
            total_blocks: 2048,
            uuid: [7; 16],
            time: 1,
            reserved_blocks: None,
        };
        let mut root = Dir::new();
        root.entries
            .insert(b"home".to_vec(), Entry::Dir(Dir::new()));
        build(&mut device, &root, &opts).unwrap();
        device
    }

    /// Ce que fait `ardoised` au démarrage, et après un reformatage.
    fn admit(server: &Shared) {
        let table = parse_table(TABLE).unwrap();
        let mut s = server.borrow_mut();
        s.allow_derive(1);
        for admission in &table {
            s.admit(admission, 5).unwrap();
        }
        // Verrouillé, un compte chiffré à faire attend le déverrouillage
        // (« applied once unlocked »), comme dans `ardoised` 0.21.3.
        let locked = s.key_state() == Ok(Wire::Locked);
        for accounted in s.account(&table, 5) {
            assert!(locked || accounted.result.is_ok());
        }
        s.commit().unwrap();
    }

    fn serve(device: MemDevice, entropy: Option<u64>) -> Shared {
        let mut w = FsWriter::mount(device, WriteOptions::default()).unwrap();
        // Comme `ardoised` : une source qui ne fournit rien est refusée, le
        // volume reste sans aléa.
        let set = w.set_entropy(alloc::boxed::Box::new(Fixed(entropy)));
        assert_eq!(set.is_ok(), entropy.is_some());
        let server = Rc::new(RefCell::new(Server::new(ArdoiseVolume::new(w))));
        admit(&server);
        server
    }

    /// Redémarrage : le même disque, monté de nouveau (verrouillé s'il est
    /// chiffré).
    fn reboot(server: Shared) -> Shared {
        let device = Rc::try_unwrap(server)
            .ok()
            .unwrap()
            .into_inner()
            .into_volume()
            .into_writer()
            .into_device();
        serve(device, Some(9))
    }

    fn keys(server: &Shared, caller: u64) -> (ArdoiseKeys<Loop>, Rc<Cell<bool>>) {
        let down = Rc::new(Cell::new(false));
        let link = Loop {
            server: Rc::clone(server),
            caller,
            down: Rc::clone(&down),
        };
        (ArdoiseKeys::new(link), down)
    }

    /// Activer rend la clé de secours en texte (16 groupes de 4 chiffres
    /// hexadécimaux), que le service relit ; le volume est ensuite ouvert.
    #[test]
    fn activation_gives_the_recovery_text_and_leaves_the_volume_open() {
        let server = serve(blank(), Some(1));
        let (mut k, _) = keys(&server, BUREAU);
        assert_eq!(k.state(), Ok(KeyState::Clear));
        let text = k.activate(PHRASE).unwrap();
        assert_eq!(text.len(), RECOVERY_TEXT_LEN);
        assert_eq!(text.iter().filter(|b| **b == b'-').count(), 15);
        assert!(parse_recovery(&text).is_some());
        assert!(server.borrow_mut().take_reformatted());
        admit(&server);
        assert_eq!(k.state(), Ok(KeyState::Unlocked));
        // Une seconde activation est refusée : déjà chiffré.
        assert_eq!(k.activate(PHRASE), Err(KeysError::Unavailable));
    }

    /// Un volume fermé ouvre encore sa racine (seuls les domaines privés
    /// sont scellés) : la réponse du service de fichiers ne suffit pas,
    /// l'état des clés tranche. En clair, ouvert ou muet, rien ne change.
    #[test]
    fn a_locked_volume_is_told_by_the_key_state_not_by_the_files_answer() {
        use crate::files::{ArdoiseFiles, Probe};
        let server = serve(blank(), Some(2));
        let (mut k, down) = keys(&server, BUREAU);
        assert_eq!(
            refine(|| k.state(), Probe::Answers, 1, || {}),
            Probe::Answers
        );
        k.activate(PHRASE).unwrap();
        drop(k);
        assert!(server.borrow_mut().take_reformatted());
        admit(&server);
        assert_eq!(
            refine(|| keys(&server, BUREAU).0.state(), Probe::Answers, 1, || {}),
            Probe::Answers
        );
        let server = reboot(server);
        let link = Loop {
            server: Rc::clone(&server),
            caller: BUREAU,
            down: Rc::new(Cell::new(false)),
        };
        assert_eq!(ArdoiseFiles::new(link).probe(), Probe::Answers);
        let (mut k, down2) = keys(&server, BUREAU);
        assert_eq!(
            refine(|| k.state(), Probe::Answers, 1, || {}),
            Probe::Locked
        );
        assert_eq!(refine(|| k.state(), Probe::Silent, 1, || {}), Probe::Locked);
        down2.set(true);
        assert_eq!(
            refine(|| k.state(), Probe::Answers, 1, || {}),
            Probe::KeysUnread
        );
        assert_eq!(refine(|| k.state(), Probe::Silent, 1, || {}), Probe::Silent);
        drop(down);
    }

    /// L'effacement unique de l'assemblage met chaque octet à zéro.
    #[test]
    fn wipe_zeroes_every_byte() {
        let mut bytes = [0x5A_u8; 300];
        wipe(&mut bytes);
        assert!(bytes.iter().all(|&b| b == 0));
        wipe(&mut []);
    }

    /// Un lien dont les `fails` premiers appels échouent, puis qui sert.
    struct Flaky {
        inner: Loop,
        fails: Rc<Cell<u32>>,
    }

    impl Link for Flaky {
        type Error = ();

        fn call(
            &mut self,
            words: Words,
            data: &[u8],
            reply: &mut [u8; DATA_MAX],
        ) -> Result<(Words, usize), ()> {
            if self.fails.get() > 0 {
                self.fails.set(self.fails.get() - 1);
                return Err(());
            }
            self.inner.call(words, data, reply)
        }
    }

    fn flaky(server: &Shared, fails: u32) -> (ArdoiseKeys<Flaky>, Rc<Cell<u32>>) {
        let left = Rc::new(Cell::new(fails));
        let link = Flaky {
            inner: Loop {
                server: Rc::clone(server),
                caller: BUREAU,
                down: Rc::new(Cell::new(false)),
            },
            fails: Rc::clone(&left),
        };
        (ArdoiseKeys::new(link), left)
    }

    /// Une erreur passagère sur un volume en clair : relu, il est suivi tel
    /// qu'il est (en clair, ni fermé ni illisible : pas de bandeau, pas de
    /// phrase demandée).
    #[test]
    fn a_passing_error_on_a_clear_volume_is_read_again_and_followed() {
        use crate::files::{Probe, VolumeCase};
        let server = serve(blank(), Some(6));
        let (mut k, _) = flaky(&server, 2);
        let mut pauses = 0;
        let probe = refine(|| k.state(), Probe::Answers, 3, || pauses += 1);
        assert_eq!(probe, Probe::Answers);
        assert_eq!(pauses, 2);
        assert_eq!(VolumeCase::of(probe, ""), VolumeCase::Kept);
        assert_eq!(VolumeCase::of(probe, "").band(), None);
        assert_eq!(k.state(), Ok(KeyState::Clear));
    }

    /// Une erreur passagère sur un volume fermé : relu, il est fermé, et le
    /// dialogue demande la phrase.
    #[test]
    fn a_passing_error_on_a_locked_volume_is_read_again_as_locked() {
        use crate::files::Probe;
        let server = serve(blank(), Some(6));
        let (mut k, _) = keys(&server, BUREAU);
        k.activate(PHRASE).unwrap();
        drop(k);
        assert!(server.borrow_mut().take_reformatted());
        admit(&server);
        let server = reboot(server);
        let (mut k, _) = flaky(&server, 1);
        assert_eq!(
            refine(|| k.state(), Probe::Answers, 3, || {}),
            Probe::Locked
        );
        assert_eq!(k.state(), Ok(KeyState::Locked));
    }

    /// Un état durablement illisible ne vaut jamais « ouvert » : après les
    /// essais, la racine qui répond est tenue pour fermée
    /// ([`Probe::KeysUnread`] : bandeau), et l'état reste une erreur pour le
    /// dialogue, qui ne demande rien ; dès qu'une lecture réussit (au
    /// lanceur), l'état réel est suivi.
    #[test]
    fn a_lasting_unreadable_state_never_counts_as_open() {
        use crate::files::{Probe, VolumeCase};
        for status in [Status::BadRequest, Status::Io, Status::Unsupported] {
            let mut k = ArdoiseKeys::new(Refusing(status));
            let mut pauses = 0;
            assert_eq!(
                refine(|| k.state(), Probe::Answers, 3, || pauses += 1),
                Probe::KeysUnread,
                "{status:?}"
            );
            assert_eq!(pauses, 2);
            assert_eq!(k.state(), Err(KeysError::Unavailable));
            assert_eq!(refine(|| k.state(), Probe::Silent, 3, || {}), Probe::Silent);
            assert_eq!(refine(|| k.state(), Probe::Locked, 3, || {}), Probe::Locked);
        }
        let server = serve(blank(), Some(6));
        let (mut k, left) = flaky(&server, 100);
        let probe = refine(|| k.state(), Probe::Answers, 3, || {});
        assert_eq!(probe, Probe::KeysUnread);
        assert!(VolumeCase::of(probe, "").band().is_some());
        assert_ne!(k.state(), Ok(KeyState::Unlocked));
        left.set(0);
        assert_eq!(k.state(), Ok(KeyState::Clear));
    }

    /// Coupure après l'activation, avant la réadmission : le volume fermé
    /// n'a pas `home`. Ardoise (0.21.3) admet le bureau sans `home` et
    /// répond `Denied`, pas `Locked`, à ses demandes de fichiers : la
    /// réponse des fichiers ne dit pas « fermé », l'état des clés le dit,
    /// le bureau propose de déverrouiller ; la phrase ouvre, la
    /// réadmission refait `home`.
    #[test]
    fn a_locked_volume_without_home_still_offers_the_unlock() {
        use crate::files::{ArdoiseFiles, Probe};
        let server = serve(blank(), Some(2));
        let (mut k, _) = keys(&server, BUREAU);
        k.activate(PHRASE).unwrap();
        drop(k);
        // Pas de réadmission : la coupure tombe avant.
        let server = reboot(server);
        let link = || Loop {
            server: Rc::clone(&server),
            caller: BUREAU,
            down: Rc::new(Cell::new(false)),
        };
        // La réponse des fichiers seule ne dit jamais « fermé ».
        let probe = ArdoiseFiles::new(link()).probe();
        assert_ne!(probe, Probe::Locked);
        let mut k = ArdoiseKeys::new(link());
        assert_eq!(k.state(), Ok(KeyState::Locked));
        assert_eq!(refine(|| k.state(), probe, 1, || {}), Probe::Locked);
        k.unlock(PHRASE).unwrap();
        assert!(server.borrow_mut().take_readmission().is_some());
        admit(&server);
        assert_eq!(ArdoiseFiles::new(link()).probe(), Probe::Answers);
    }

    /// Au redémarrage le volume est fermé ; une phrase fausse, une clé de
    /// secours mal formée ou fausse n'ouvrent rien ; la phrase juste, ou la
    /// clé de secours juste (en minuscules, avec des espaces), ouvrent.
    #[test]
    fn after_a_restart_only_the_right_phrase_or_recovery_key_opens() {
        let server = serve(blank(), Some(2));
        let (mut k, _) = keys(&server, BUREAU);
        let text = k.activate(PHRASE).unwrap();
        drop(k);
        assert!(server.borrow_mut().take_reformatted());
        admit(&server);
        let server = reboot(server);
        let (mut k, _) = keys(&server, BUREAU);
        assert_eq!(k.state(), Ok(KeyState::Locked));
        assert_eq!(
            k.unlock(b"pas la bonne phrase"),
            Err(KeysError::WrongSecret)
        );
        assert_eq!(k.unlock_with_recovery(b"1234"), Err(KeysError::WrongSecret));
        let mut wrong = text.clone();
        let last = wrong.last_mut().unwrap();
        *last = if *last == b'0' { b'1' } else { b'0' };
        assert_eq!(k.unlock_with_recovery(&wrong), Err(KeysError::WrongSecret));
        assert_eq!(k.state(), Ok(KeyState::Locked));
        let typed = format!(" {} ", core::str::from_utf8(&text).unwrap().to_lowercase());
        assert_eq!(k.unlock_with_recovery(typed.as_bytes()), Ok(()));
        assert_eq!(k.state(), Ok(KeyState::Unlocked));
        drop(k);
        let server = reboot(server);
        let (mut k, _) = keys(&server, BUREAU);
        assert_eq!(k.state(), Ok(KeyState::Locked));
        assert_eq!(k.unlock(PHRASE), Ok(()));
        assert_eq!(k.state(), Ok(KeyState::Unlocked));
    }

    /// Sans aléa, rien n'est chiffré et le volume reste en clair.
    #[test]
    fn without_entropy_nothing_is_encrypted() {
        let server = serve(blank(), None);
        let (mut k, _) = keys(&server, BUREAU);
        assert_eq!(k.activate(PHRASE), Err(KeysError::NoEntropy));
        assert!(!server.borrow_mut().take_reformatted());
        assert_eq!(k.state(), Ok(KeyState::Clear));
    }

    /// Seul le client des clés en parle ; un service muet est dit
    /// indisponible.
    #[test]
    fn another_client_is_denied_and_a_dead_service_is_unavailable() {
        let server = serve(blank(), Some(3));
        let (mut other, _) = keys(&server, RESEAU);
        assert_eq!(other.state(), Err(KeysError::Denied));
        assert_eq!(other.activate(PHRASE), Err(KeysError::Denied));
        let (mut k, down) = keys(&server, BUREAU);
        down.set(true);
        assert_eq!(k.state(), Err(KeysError::Unavailable));
        assert_eq!(k.unlock(PHRASE), Err(KeysError::Unavailable));
    }

    /// Chaque issue est dite, jamais un secret : ni la phrase, ni la clé
    /// de secours rendue ou tapée.
    #[test]
    fn each_outcome_is_told_and_no_secret_is() {
        let said: Rc<RefCell<Vec<u8>>> = Rc::default();
        let server = serve(blank(), Some(4));
        let (inner, _) = keys(&server, BUREAU);
        let log = Rc::clone(&said);
        let mut k = Told::new(inner, move |line: &[u8]| {
            let mut log = log.borrow_mut();
            log.extend_from_slice(line);
            log.push(b'\n');
        });
        assert_eq!(k.state(), Ok(KeyState::Clear));
        let text = k.activate(PHRASE).unwrap();
        drop(k);
        assert!(server.borrow_mut().take_reformatted());
        admit(&server);
        let server = reboot(server);
        let (inner, _) = keys(&server, BUREAU);
        let log = Rc::clone(&said);
        let mut k = Told::new(inner, move |line: &[u8]| {
            let mut log = log.borrow_mut();
            log.extend_from_slice(line);
            log.push(b'\n');
        });
        assert_eq!(k.state(), Ok(KeyState::Locked));
        assert_eq!(k.unlock(b"fausse phrase"), Err(KeysError::WrongSecret));
        assert_eq!(k.unlock_with_recovery(&text), Ok(()));
        let journal = String::from_utf8(said.borrow().clone()).unwrap();
        assert_eq!(
            journal,
            "keys: volume in clear\n\
             keys: volume protected, recovery key received\n\
             keys: volume locked\n\
             keys: wrong secret, still locked\n\
             keys: unlocked by the recovery key\n"
        );
        let bytes = said.borrow();
        for secret in [PHRASE, b"fausse phrase".as_slice(), &text, &text[..4]] {
            assert!(!bytes.windows(secret.len()).any(|w| w == secret));
        }
        assert_eq!(format!("{k:?}"), "Told { .. }");
    }

    /// Un volume protégé puis ouvert, comme après l'activation au bureau.
    fn protected(seed: u64) -> (Shared, Vec<u8>) {
        let server = serve(blank(), Some(seed));
        let (mut k, _) = keys(&server, BUREAU);
        let text = k.activate(PHRASE).unwrap();
        drop(k);
        assert!(server.borrow_mut().take_reformatted());
        admit(&server);
        (server, text)
    }

    /// Changer la phrase : l'actuelle est vérifiée, la neuve ouvre au
    /// redémarrage, l'ancienne plus ; la clé de secours reste valable.
    #[test]
    fn a_changed_phrase_opens_and_the_old_one_no_longer_does() {
        const NEW: &[u8] = b"autre phrase d'essai publique";
        let (server, text) = protected(11);
        let (mut k, _) = keys(&server, BUREAU);
        assert_eq!(
            k.change_passphrase(b"pas la bonne", NEW),
            Err(KeysError::WrongSecret)
        );
        assert_eq!(k.change_passphrase(PHRASE, NEW), Ok(Outcome::Settled));
        drop(k);
        let server = reboot(server);
        let (mut k, _) = keys(&server, BUREAU);
        assert_eq!(k.unlock(PHRASE), Err(KeysError::WrongSecret));
        assert_eq!(k.unlock(NEW), Ok(()));
        drop(k);
        let server = reboot(server);
        let (mut k, _) = keys(&server, BUREAU);
        assert_eq!(k.unlock_with_recovery(&text), Ok(()));
    }

    /// La phrase la plus longue que le champ de Jaspe laisse taper
    /// (`jaspe_widgets::MAX_PHRASE`, borne du champ masqué) passe jusqu'à
    /// Ardoise : elle active, se change en une autre
    /// aussi longue (les deux dans une seule demande), et ouvre après un
    /// redémarrage. Ardoise n'en prend pas plus.
    #[test]
    fn the_longest_phrase_the_field_takes_is_one_ardoise_takes() {
        assert_eq!(jaspe_widgets::MAX_PHRASE, ardoise_proto::PHRASE_MAX);
        let long = [b'a'; jaspe_widgets::MAX_PHRASE];
        let other = [b'b'; jaspe_widgets::MAX_PHRASE];
        let server = serve(blank(), Some(13));
        let (mut k, _) = keys(&server, BUREAU);
        let text = k.activate(&long).unwrap();
        drop(k);
        assert!(server.borrow_mut().take_reformatted());
        admit(&server);
        let (mut k, _) = keys(&server, BUREAU);
        assert_eq!(k.change_passphrase(&long, &other), Ok(Outcome::Settled));
        drop(k);
        let server = reboot(server);
        let (mut k, _) = keys(&server, BUREAU);
        assert_eq!(k.unlock(&long), Err(KeysError::WrongSecret));
        assert_eq!(k.unlock(&other), Ok(()));
        drop(k);
        let server = reboot(server);
        let (mut k, _) = keys(&server, BUREAU);
        assert_eq!(k.unlock_with_recovery(&text), Ok(()));
    }

    /// Une clé de secours neuve : la phrase est vérifiée, l'ancienne clé
    /// n'ouvre plus rien, la neuve ouvre, la phrase reste la même.
    #[test]
    fn a_new_recovery_key_replaces_the_old_one() {
        let (server, old) = protected(12);
        let (mut k, _) = keys(&server, BUREAU);
        assert_eq!(k.new_recovery(b"pas la bonne"), Err(KeysError::WrongSecret));
        let (new, outcome) = k.new_recovery(PHRASE).unwrap();
        assert_eq!(outcome, Outcome::Settled);
        assert_eq!(new.len(), RECOVERY_TEXT_LEN);
        assert!(parse_recovery(&new).is_some());
        assert_ne!(new, old);
        drop(k);
        let server = reboot(server);
        let (mut k, _) = keys(&server, BUREAU);
        assert_eq!(k.unlock_with_recovery(&old), Err(KeysError::WrongSecret));
        assert_eq!(k.unlock_with_recovery(&new), Ok(()));
        drop(k);
        let server = reboot(server);
        let (mut k, _) = keys(&server, BUREAU);
        assert_eq!(k.unlock(PHRASE), Ok(()));
    }

    /// Verrouiller à la demande : l'état dit fermé, la phrase rouvre.
    #[test]
    fn locking_on_demand_closes_until_the_phrase() {
        let (server, _) = protected(13);
        let (mut k, _) = keys(&server, BUREAU);
        assert_eq!(k.state(), Ok(KeyState::Unlocked));
        assert_eq!(k.lock(), Ok(()));
        assert_eq!(k.state(), Ok(KeyState::Locked));
        assert_eq!(k.unlock(PHRASE), Ok(()));
        assert_eq!(k.state(), Ok(KeyState::Unlocked));
        // Un volume en clair n'a rien à oublier : il reste en clair (Jaspe
        // ne propose « Verrouiller » que sur un volume protégé).
        let clear = serve(blank(), Some(14));
        let (mut k, _) = keys(&clear, BUREAU);
        let _ = k.lock();
        assert_eq!(k.state(), Ok(KeyState::Clear));
    }

    /// Le journal d'un service des clés, partagé avec l'essai.
    type Said = Rc<RefCell<Vec<u8>>>;

    fn journal() -> (Said, impl FnMut(&[u8])) {
        let said: Rc<RefCell<Vec<u8>>> = Rc::default();
        let log = Rc::clone(&said);
        (said, move |line: &[u8]| {
            let mut log = log.borrow_mut();
            log.extend_from_slice(line);
            log.push(b'\n');
        })
    }

    /// `Told` passe chaque demande au service (sans quoi Jaspe aurait le
    /// refus par défaut) et dit chaque issue, sans secret.
    #[test]
    fn told_passes_every_request_and_says_each_outcome() {
        use jaspe_bureau::{KeysCall, KeysReply, Started};
        const NEW: &[u8] = b"autre phrase d'essai publique";
        let (server, _) = protected(15);
        let (said, say) = journal();
        let (inner, _) = keys(&server, BUREAU);
        let mut k = Told::new(inner, say);
        assert_eq!(k.change_passphrase(PHRASE, NEW), Ok(Outcome::Settled));
        let (shown, _) = k.new_recovery(NEW).unwrap();
        assert_eq!(k.lock(), Ok(()));
        assert_eq!(
            k.start(KeysCall::Unlock(b"fausse phrase")),
            Started::Done(Err(KeysError::WrongSecret))
        );
        assert_eq!(
            k.start(KeysCall::Unlock(NEW)),
            Started::Done(Ok(KeysReply::Done))
        );
        assert_eq!(k.poll(), None);
        let journal = String::from_utf8(said.borrow().clone()).unwrap();
        assert_eq!(
            journal,
            "keys: passphrase changed, recovery key unchanged\n\
             keys: new recovery key received, the old one opens nothing\n\
             keys: locked on demand, volume closed\n\
             keys: wrong secret, still locked\n\
             keys: unlocked by the passphrase\n"
        );
        let bytes = said.borrow();
        for secret in [PHRASE, NEW, &shown, &shown[..4]] {
            assert!(!bytes.windows(secret.len()).any(|w| w == secret));
        }
    }

    /// Un service des clés d'essai, qui compte ce qu'on lui demande.
    #[derive(Default)]
    struct Later {
        asked: Rc<Cell<u32>>,
        unlocked: Rc<Cell<u32>>,
        locks: Rc<Cell<u32>>,
        secret: Rc<RefCell<Vec<u8>>>,
    }

    use jaspe_bureau::{KeysCall, KeysReply, Started};

    impl Keys for Later {
        fn state(&mut self) -> Result<KeyState, KeysError> {
            Ok(KeyState::Locked)
        }
        fn unlock(&mut self, phrase: &[u8]) -> Result<(), KeysError> {
            self.asked.set(self.asked.get() + 1);
            *self.secret.borrow_mut() = phrase.to_vec();
            if phrase == PHRASE {
                self.unlocked.set(self.unlocked.get() + 1);
                Ok(())
            } else {
                Err(KeysError::WrongSecret)
            }
        }
        fn unlock_with_recovery(&mut self, key: &[u8]) -> Result<(), KeysError> {
            self.unlock(key)
        }
        fn activate(&mut self, _: &[u8]) -> Result<Vec<u8>, KeysError> {
            Err(KeysError::Denied)
        }
        fn lock(&mut self) -> Result<(), KeysError> {
            self.locks.set(self.locks.get() + 1);
            Ok(())
        }
    }

    /// Un état relu sans changement n'est dit qu'une fois (« Réglages ›
    /// Sécurité » le relit à chaque tour du bureau) ; un changement, ou une
    /// erreur après lui, est dit.
    #[test]
    fn a_state_read_again_unchanged_is_said_once() {
        let (said, say) = journal();
        let server = serve(blank(), Some(18));
        let (inner, down) = keys(&server, BUREAU);
        let mut k = Told::new(inner, say);
        for _ in 0..5 {
            assert_eq!(k.state(), Ok(KeyState::Clear));
        }
        down.set(true);
        for _ in 0..3 {
            assert!(k.state().is_err());
        }
        down.set(false);
        assert_eq!(k.state(), Ok(KeyState::Clear));
        let journal = String::from_utf8(said.borrow().clone()).unwrap();
        assert_eq!(
            journal,
            "keys: volume in clear\n\
             keys: key service unavailable\n\
             keys: volume in clear\n"
        );
    }

    /// Le délai entre deux essais : aucun avant le premier refus, puis 1 s,
    /// 2 s, 4 s… jamais plus de 30 s.
    #[test]
    fn the_pause_grows_with_each_wrong_secret_and_is_capped() {
        assert_eq!(pause_after(0), 0);
        assert_eq!(pause_after(1), 1_000);
        assert_eq!(pause_after(2), 2_000);
        assert_eq!(pause_after(3), 4_000);
        assert_eq!(pause_after(5), 16_000);
        assert_eq!(pause_after(6), PAUSE_MAX_MS);
        assert_eq!(pause_after(u32::MAX), PAUSE_MAX_MS);
    }

    /// Après un secret refusé, l'essai suivant attend son délai sans figer
    /// le bureau (`Waiting`, réponse par `poll` une fois le délai passé) ;
    /// le secret prêté est copié et la copie effacée ; un succès remet le
    /// compte à zéro.
    #[test]
    fn a_wrong_secret_delays_the_next_try_without_freezing() {
        let now = Rc::new(Cell::new(10_000_u64));
        let clock = Rc::clone(&now);
        let inner = Later::default();
        let asked = Rc::clone(&inner.asked);
        let seen = Rc::clone(&inner.secret);
        let mut k = Paced::new(inner, move || Some(clock.get()));
        // Le premier essai part tout de suite.
        assert_eq!(
            k.start(KeysCall::Unlock(b"faux 1")),
            Started::Done(Err(KeysError::WrongSecret))
        );
        // Le deuxième attend 1 s.
        let mut lent = b"faux 2".to_vec();
        assert_eq!(k.start(KeysCall::Unlock(&lent)), Started::Waiting);
        wipe(&mut lent);
        assert_eq!(asked.get(), 1);
        assert_eq!(k.poll(), None);
        // Une autre demande pendant l'attente : refusée, rien ne part.
        assert_eq!(
            k.start(KeysCall::Unlock(PHRASE)),
            Started::Done(Err(KeysError::Busy))
        );
        now.set(10_999);
        assert_eq!(k.poll(), None);
        now.set(11_000);
        assert_eq!(k.poll(), Some(Err(KeysError::WrongSecret)));
        // La copie gardée pendant l'attente était bien le secret prêté.
        assert_eq!(seen.borrow().as_slice(), b"faux 2");
        assert_eq!(asked.get(), 2);
        // Le troisième attend 2 s ; l'appel direct est refusé avant.
        assert_eq!(k.unlock(PHRASE), Err(KeysError::Busy));
        assert_eq!(asked.get(), 2);
        now.set(13_000);
        assert_eq!(k.unlock(PHRASE), Ok(()));
        // Remis à zéro : l'essai suivant part tout de suite.
        assert_eq!(
            k.start(KeysCall::Unlock(b"faux 3")),
            Started::Done(Err(KeysError::WrongSecret))
        );
        assert_eq!(k.state(), Ok(KeyState::Locked));
    }

    /// Verrouiller n'attend ni le délai ni la réponse d'une demande ; l'essai
    /// qui attendait son délai est annulé, il aurait rouvert le volume.
    #[test]
    fn a_lock_passes_the_pause_and_cancels_the_try_behind_it() {
        let inner = Later::default();
        let (asked, locks) = (Rc::clone(&inner.asked), Rc::clone(&inner.locks));
        let now = Rc::new(Cell::new(1_000_u64));
        let clock = Rc::clone(&now);
        let mut k = Paced::new(inner, move || Some(clock.get()));
        let _ = k.start(KeysCall::Unlock(b"faux"));
        assert_eq!(k.start(KeysCall::Unlock(PHRASE)), Started::Waiting);
        assert_eq!((k.lock(), k.lock()), (Ok(()), Ok(())));
        assert_eq!(locks.get(), 2);
        now.set(60_000);
        assert_eq!(k.poll(), Some(Err(KeysError::Busy)));
        assert_eq!((k.poll(), asked.get()), (None, 1));
        // Abandonnée pendant son délai, elle ne part jamais.
        let _ = k.start(KeysCall::Unlock(b"faux"));
        assert_eq!(k.start(KeysCall::Unlock(PHRASE)), Started::Waiting);
        assert!(k.abandon());
        now.set(120_000);
        assert_eq!((k.poll(), asked.get()), (None, 2));
    }

    /// La copie d'un secret mis en attente est faite sans réallocation (une
    /// seule place à effacer) et effacée en entier (`Drop` appelle le même
    /// effacement) ; seules les demandes qui vérifient un secret attendent.
    #[test]
    fn a_broken_clock_applies_the_longest_pause_counted_by_turns() {
        // L'horloge répond, puis se tait au moment du refus.
        let now = Rc::new(Cell::new(Some(5_000_u64)));
        let clock = Rc::clone(&now);
        let inner = Later::default();
        let asked = Rc::clone(&inner.asked);
        let mut k = Paced::new(inner, move || clock.get());
        now.set(None);
        assert_eq!(
            k.start(KeysCall::Unlock(b"faux 1")),
            Started::Done(Err(KeysError::WrongSecret))
        );
        // Jamais zéro : l'essai suivant attend, même sans horloge.
        assert_eq!(k.start(KeysCall::Unlock(b"faux 2")), Started::Waiting);
        assert_eq!(k.poll(), None);
        // Jamais infini : chaque tour sans horloge avance le compteur de
        // secours ; le délai maximal passé, l'essai part.
        let turns = PAUSE_MAX_MS / FALLBACK_STEP_MS + 2;
        let mut answered = None;
        for _ in 0..turns {
            if let Some(outcome) = k.poll() {
                answered = Some(outcome);
                break;
            }
        }
        assert_eq!(answered, Some(Err(KeysError::WrongSecret)));
        assert_eq!(asked.get(), 2);
        // Pas avant le délai maximal : au moins PAUSE_MAX_MS de tours.
        let mut k = Paced::new(Later::default(), || None);
        let _ = k.start(KeysCall::Unlock(b"faux"));
        assert_eq!(k.start(KeysCall::Unlock(b"faux")), Started::Waiting);
        for _ in 0..(PAUSE_MAX_MS / FALLBACK_STEP_MS - 2) {
            assert_eq!(k.poll(), None);
        }
        // L'horloge revenue reprend la main, sans revenir en arrière.
        let back = Rc::new(Cell::new(None));
        let read = Rc::clone(&back);
        let mut k = Paced::new(Later::default(), move || read.get());
        let _ = k.start(KeysCall::Unlock(b"faux"));
        back.set(Some(1));
        assert_eq!(k.start(KeysCall::Unlock(b"faux")), Started::Waiting);
        back.set(Some(PAUSE_MAX_MS + 1_000));
        assert_eq!(k.poll(), Some(Err(KeysError::WrongSecret)));
    }

    #[test]
    fn a_waiting_secret_is_copied_once_and_wiped() {
        let mut pending = Pending::of(KeysCall::ChangePassphrase {
            old: b"ancienne phrase",
            new: b"nouvelle phrase",
        });
        assert_eq!(pending.parts().map(|p| p.capacity()), [15, 15]);
        pending.wipe();
        assert!(pending.parts().iter().all(|p| p.iter().all(|&b| b == 0)));
    }

    /// `Heard` note qu'une lecture de l'état a réussi : le bandeau « état
    /// illisible » peut partir ; une erreur ne note rien.
    #[test]
    fn heard_notes_a_successful_read() {
        let read = Rc::new(Cell::new(false));
        let mut k = Heard::new(ArdoiseKeys::new(Refusing(Status::Io)), Rc::clone(&read));
        assert!(k.state().is_err());
        assert!(!read.get());
        let server = serve(blank(), Some(16));
        let (inner, _) = keys(&server, BUREAU);
        let mut k = Heard::new(inner, Rc::clone(&read));
        assert_eq!(k.state(), Ok(KeyState::Clear));
        assert!(read.get());
        // Il passe tout le reste au service.
        let (server, _) = protected(17);
        let (inner, _) = keys(&server, BUREAU);
        let mut k = Heard::new(inner, Rc::new(Cell::new(false)));
        assert_eq!(k.lock(), Ok(()));
        assert_eq!(
            k.start(KeysCall::Unlock(PHRASE)),
            Started::Done(Ok(KeysReply::Done))
        );
    }

    /// Un volume lu fermé après avoir été lu ouvert est noté, une fois : à la
    /// demande, ou parce que le service a redémarré. Ni une panne, ni un
    /// volume jamais vu ouvert ne le sont : `reglagesd` attendrait le même
    /// service, ou n'a rien à oublier.
    #[test]
    fn a_volume_read_closed_is_noted_once() {
        let (server, _) = protected(29);
        let (inner, down) = keys(&server, BUREAU);
        let (mut other, _) = keys(&server, BUREAU);
        assert_eq!(other.lock(), Ok(()));
        let locked = Rc::new(Cell::new(false));
        let mut k = Locks::new(
            inner,
            Rc::clone(&locked),
            alloc::boxed::Box::leak(alloc::boxed::Box::default()),
        );
        assert_eq!(k.state(), Ok(KeyState::Locked));
        assert!(!locked.get(), "jamais vu ouvert");
        assert_eq!(k.unlock(PHRASE), Ok(()));
        assert_eq!(k.state(), Ok(KeyState::Unlocked));
        down.set(true);
        assert_eq!(
            k.lock(),
            Err(KeysError::Unavailable),
            "l'erreur telle quelle"
        );
        assert!(k.state().is_err());
        assert!(!locked.get(), "rien de constaté");
        down.set(false);
        assert_eq!(k.lock(), Ok(()));
        assert_eq!(k.state(), Ok(KeyState::Locked));
        assert!(locked.replace(false));
        assert_eq!(k.state(), Ok(KeyState::Locked));
        assert!(!locked.get(), "une seule fois");
        assert_eq!(k.unlock(PHRASE), Ok(()));
        assert_eq!(k.state(), Ok(KeyState::Unlocked));
        assert_eq!(other.lock(), Ok(()));
        assert_eq!(k.state(), Ok(KeyState::Locked));
        assert!(locked.get(), "passage à fermé");
    }

    /// Le bureau d'essai rend l'état illisible pour `left` lectures, puis le
    /// service est suivi ; au démarrage, cela fait `KeysUnread`, et la
    /// lecture suivante réussie est notée par `Heard`.
    #[test]
    fn failing_reads_make_the_state_unreadable_then_follow_it() {
        use crate::files::Probe;
        let server = serve(blank(), Some(19));
        let (inner, _) = keys(&server, BUREAU);
        let read = Rc::new(Cell::new(false));
        let mut k = Heard::new(FailingReads::new(inner, 4), Rc::clone(&read));
        assert_eq!(
            refine(|| k.state(), Probe::Answers, 3, || {}),
            Probe::KeysUnread
        );
        assert!(k.state().is_err());
        assert!(!read.get());
        assert_eq!(k.state(), Ok(KeyState::Clear));
        assert!(read.get());
        // Rien d'autre n'est touché.
        assert!(k.activate(PHRASE).is_ok());
    }

    /// Le sens de chaque refus, et rien des secrets dans `Debug`.
    #[test]
    fn each_refusal_has_its_meaning() {
        for (status, said) in [
            (Status::BadSecret, KeysError::WrongSecret),
            (Status::NoEntropy, KeysError::NoEntropy),
            (Status::Denied, KeysError::Denied),
            (Status::Exists, KeysError::Unavailable),
            (Status::Unsupported, KeysError::Unavailable),
            (Status::Corrupted, KeysError::Unavailable),
        ] {
            let mut k = ArdoiseKeys::new(Refusing(status));
            assert_eq!(k.unlock(PHRASE), Err(said), "{status:?}");
        }
        let k = ArdoiseKeys::new(Refusing(Status::Locked));
        assert_eq!(format!("{k:?}"), "ArdoiseKeys { .. }");
    }

    /// Chaque demande dit d'avance ce qu'elle attend.
    #[test]
    fn no_request_waits_for_ever() {
        struct Slow {
            wait: Rc<Cell<u64>>,
            seen: Rc<RefCell<Vec<u64>>>,
            mute: Rc<Cell<bool>>,
        }
        impl Link for Slow {
            type Error = ();
            fn call(
                &mut self,
                _: Words,
                _: &[u8],
                reply: &mut [u8; DATA_MAX],
            ) -> Result<(Words, usize), ()> {
                self.seen.borrow_mut().push(self.wait.replace(0));
                if self.mute.get() {
                    return Err(());
                }
                Reply::Data(&[Wire::Unlocked.code()])
                    .encode(reply)
                    .ok_or(())
            }
        }
        let wait = Rc::new(Cell::new(0));
        let seen = Rc::new(RefCell::new(Vec::new()));
        let mute = Rc::new(Cell::new(true));
        let link = Slow {
            wait: Rc::clone(&wait),
            seen: Rc::clone(&seen),
            mute: Rc::clone(&mute),
        };
        let mut k = ArdoiseKeys::waiting(link, wait);
        assert!(k.state().is_err() && k.state().is_err());
        mute.set(false);
        assert_eq!(k.state(), Ok(KeyState::Unlocked));
        assert_eq!(k.state(), Ok(KeyState::Unlocked));
        mute.set(true);
        assert_eq!(k.lock(), Err(KeysError::Unavailable));
        assert!(k.unlock(PHRASE).is_err() && k.activate(PHRASE).is_err());
        assert_eq!(k.change_passphrase(PHRASE, PHRASE), Err(KeysError::Lost));
        assert_eq!(k.new_recovery(PHRASE), Err(KeysError::Lost));
        assert_eq!(
            *seen.borrow(),
            [
                STATE_WAIT_NS,
                STATE_WAIT_NS,
                STATE_WAIT_NS,
                STATE_WAIT_NS,
                LOCK_WAIT_NS,
                KEYS_WAIT_NS,
                ROTATE_WAIT_NS,
                KEYS_WAIT_NS,
                ROTATE_WAIT_NS,
            ]
        );
    }

    /// Un volume fermé laisse ouvrir sa racine et la dit présente : seule la
    /// recherche d'un nom dit qu'il est fermé.
    #[test]
    fn a_closed_volume_is_seen_closed_by_a_files_client() {
        use crate::files::{Access, ArdoiseFiles, Probe};
        let (server, _) = protected(77);
        let mut files = ArdoiseFiles::new(Loop {
            server: Rc::clone(&server),
            caller: BUREAU,
            down: Rc::default(),
        });
        assert_eq!(files.access(), Access::Open);
        let (mut k, _) = keys(&server, BUREAU);
        assert_eq!(k.lock(), Ok(()));
        assert_eq!(files.probe(), Probe::Answers);
        assert_eq!(files.access(), Access::Locked);
        assert_eq!(k.unlock(PHRASE), Ok(()));
        assert_eq!(files.access(), Access::Open);
    }
}
