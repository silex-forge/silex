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

use ardoise_proto::{
    Client, Error, KeyState as Wire, Link, RECOVERY_LEN, Status, parse_recovery, recovery_text,
};
use jaspe_bureau::{KeyState, Keys, KeysError};

/// Le service des clés de Jaspe servi par le service de fichiers de la
/// partition d'essai.
pub struct ArdoiseKeys<L> {
    client: Client<L>,
}

impl<L> core::fmt::Debug for ArdoiseKeys<L> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("ArdoiseKeys").finish_non_exhaustive()
    }
}

impl<L: Link> ArdoiseKeys<L> {
    /// Sur ce lien vers le service (celui de la partition, pas le volume en
    /// mémoire).
    #[must_use]
    pub const fn new(link: L) -> Self {
        Self {
            client: Client::new(link),
        }
    }

    /// La réponse du service de fichiers, précisée par l'état des clés : un
    /// volume chiffré et fermé ouvre encore sa racine (seuls les domaines
    /// privés sont scellés), ou répond `Denied` quand une coupure l'a
    /// laissé sans `home` (Ardoise 0.21.3) ; il est dit [`Probe::Locked`]
    /// dès que les clés le disent fermé. Un état illisible alors que le
    /// service répond est relu jusqu'à `tries` fois, `pause` entre deux
    /// lectures : une erreur passagère ne laisse rien. Toujours illisible,
    /// il ne vaut jamais ouvert : [`Probe::KeysUnread`], un état à part,
    /// ni ouvert ni fermé. Un service muet le reste.
    pub fn refine(
        &mut self,
        probe: crate::files::Probe,
        tries: u32,
        mut pause: impl FnMut(),
    ) -> crate::files::Probe {
        use crate::files::Probe;
        for attempt in 1..=tries.max(1) {
            match self.state() {
                Ok(KeyState::Locked) => return Probe::Locked,
                Ok(KeyState::Clear | KeyState::Unlocked) => return probe,
                Err(_) if probe != Probe::Answers => return probe,
                Err(_) if attempt < tries => pause(),
                Err(_) => {}
            }
        }
        Probe::KeysUnread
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
        Ok(match self.client.key_state().map_err(refusal)? {
            Wire::Clear => KeyState::Clear,
            Wire::Locked => KeyState::Locked,
            Wire::Unlocked => KeyState::Unlocked,
        })
    }

    fn unlock(&mut self, phrase: &[u8]) -> Result<(), KeysError> {
        self.client.unlock(false, phrase).map_err(refusal)
    }

    /// Une clé mal formée n'est pas envoyée : elle n'ouvre rien.
    fn unlock_with_recovery(&mut self, key: &[u8]) -> Result<(), KeysError> {
        let Some(mut raw) = parse_recovery(key) else {
            return Err(KeysError::WrongSecret);
        };
        let outcome = self.client.unlock(true, &raw).map_err(refusal);
        wipe(&mut raw);
        outcome
    }

    fn activate(&mut self, phrase: &[u8]) -> Result<Vec<u8>, KeysError> {
        let mut raw: [u8; RECOVERY_LEN] = self.client.activate(phrase).map_err(refusal)?;
        let mut text = recovery_text(&raw);
        wipe(&mut raw);
        let shown = text.to_vec();
        wipe(&mut text);
        Ok(shown)
    }
}

/// Un service des clés dont chaque issue est dite par `say` (au journal du
/// noyau, pour les scénarios et le diagnostic) : l'état lu, déverrouillé
/// par la phrase ou par la clé de secours, secret refusé, volume protégé,
/// refus du service. Jamais un secret, ni sa longueur.
pub struct Told<K, F> {
    keys: K,
    say: F,
}

impl<K, F> core::fmt::Debug for Told<K, F> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("Told").finish_non_exhaustive()
    }
}

impl<K: Keys, F: FnMut(&[u8])> Told<K, F> {
    /// `keys`, dont les issues sont dites par `say`.
    pub const fn new(keys: K, say: F) -> Self {
        Self { keys, say }
    }

    fn refused(&mut self, error: KeysError) {
        (self.say)(match error {
            KeysError::WrongSecret => b"keys: wrong secret, still locked",
            KeysError::NoEntropy => b"keys: no entropy, nothing encrypted",
            KeysError::Denied => b"keys: refused to the desktop",
            KeysError::Unavailable => b"keys: key service unavailable",
        });
    }
}

impl<K: Keys, F: FnMut(&[u8])> Keys for Told<K, F> {
    fn state(&mut self) -> Result<KeyState, KeysError> {
        let state = self.keys.state();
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
        match outcome {
            Ok(()) => (self.say)(b"keys: unlocked by the passphrase"),
            Err(error) => self.refused(error),
        }
        outcome
    }

    fn unlock_with_recovery(&mut self, key: &[u8]) -> Result<(), KeysError> {
        let outcome = self.keys.unlock_with_recovery(key);
        match outcome {
            Ok(()) => (self.say)(b"keys: unlocked by the recovery key"),
            Err(error) => self.refused(error),
        }
        outcome
    }

    fn activate(&mut self, phrase: &[u8]) -> Result<Vec<u8>, KeysError> {
        let outcome = self.keys.activate(phrase);
        match &outcome {
            Ok(_) => (self.say)(b"keys: volume protected, recovery key shown"),
            Err(error) => self.refused(*error),
        }
        outcome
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
    use ardoise_proto::{DATA_MAX, RECOVERY_TEXT_LEN, Reply, Words};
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
        s.allow_derive();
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
        assert_eq!(k.refine(Probe::Answers, 1, || {}), Probe::Answers);
        k.activate(PHRASE).unwrap();
        drop(k);
        assert!(server.borrow_mut().take_reformatted());
        admit(&server);
        assert_eq!(
            keys(&server, BUREAU).0.refine(Probe::Answers, 1, || {}),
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
        assert_eq!(k.refine(Probe::Answers, 1, || {}), Probe::Locked);
        assert_eq!(k.refine(Probe::Silent, 1, || {}), Probe::Locked);
        down2.set(true);
        assert_eq!(k.refine(Probe::Answers, 1, || {}), Probe::KeysUnread);
        assert_eq!(k.refine(Probe::Silent, 1, || {}), Probe::Silent);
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
        let probe = k.refine(Probe::Answers, 3, || pauses += 1);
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
        assert_eq!(k.refine(Probe::Answers, 3, || {}), Probe::Locked);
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
                k.refine(Probe::Answers, 3, || pauses += 1),
                Probe::KeysUnread,
                "{status:?}"
            );
            assert_eq!(pauses, 2);
            assert_eq!(k.state(), Err(KeysError::Unavailable));
            assert_eq!(k.refine(Probe::Silent, 3, || {}), Probe::Silent);
            assert_eq!(k.refine(Probe::Locked, 3, || {}), Probe::Locked);
        }
        let server = serve(blank(), Some(6));
        let (mut k, left) = flaky(&server, 100);
        let probe = k.refine(Probe::Answers, 3, || {});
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
        assert_eq!(k.refine(probe, 1, || {}), Probe::Locked);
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
             keys: volume protected, recovery key shown\n\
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
}
