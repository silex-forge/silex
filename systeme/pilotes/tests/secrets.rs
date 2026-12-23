//! Relecture de Silex 0.45.0, M1 : le client d'Ardoise que le bureau garde
//! toute la session (`ArdoiseKeys`) ne retient ni la phrase ni la clé de
//! secours dans ses tampons d'envoi et de réception, après une activation
//! ou un déverrouillage réussi ou refusé (Ardoise 0.21.5 les efface).
//!
//! Essai à part de la bibliothèque (qui interdit `unsafe`) : les tampons du
//! client sont privés, l'essai les relit en place par les adresses que le
//! lien a vues (`data` et `reply` sont ces deux tampons).

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use ardoise_proto::{DATA_MAX, Link, Reply, Status, Words, parse_recovery, recovery_text};
use jaspe_bureau::{KeyState, Keys, KeysError};
use silex_pilotes::keys::ArdoiseKeys;

/// Phrases et clé d'essai, publiques.
const PHRASE: &[u8] = b"phrase d'essai de l'assemblage";
const WRONG: &[u8] = b"fausse phrase d'essai du bureau";
const KEY: [u8; 32] = *b"cle de secours d'essai, 32 octet";
/// L'état « ouvert », tel que le service le rend.
const UNLOCKED: [u8; 1] = [ardoise_proto::KeyState::Unlocked.code()];

/// Un service qui rend dans l'ordre les réponses prévues, et retient où
/// sont les deux tampons du client.
struct Spy {
    answers: Rc<RefCell<Vec<Reply<'static>>>>,
    seen: Rc<Cell<(usize, usize)>>,
}

impl Link for Spy {
    type Error = ();

    fn call(
        &mut self,
        _: Words,
        data: &[u8],
        reply: &mut [u8; DATA_MAX],
    ) -> Result<(Words, usize), ()> {
        self.seen
            .set((data.as_ptr() as usize, reply.as_ptr() as usize));
        let answer = self.answers.borrow_mut().remove(0);
        answer.encode(reply).ok_or(())
    }
}

/// Les deux tampons du client, relus en place.
fn buffers(seen: &Cell<(usize, usize)>) -> Vec<u8> {
    let (out, inp) = seen.get();
    [out, inp]
        .iter()
        .flat_map(|&at| {
            // SAFETY: `at` est le début d'un tampon de `DATA_MAX` octets du
            // client (`Client::exchange` passe `&self.out[..len]` et
            // `&mut self.inp`), vivant et immobile tant que l'essai le
            // garde sur sa pile ; lecture seule d'octets initialisés, hors
            // de tout appel.
            (0..DATA_MAX).map(move |i| unsafe { ((at + i) as *const u8).read_volatile() })
        })
        .collect()
}

fn holds(bytes: &[u8], secret: &[u8]) -> bool {
    bytes.windows(secret.len()).any(|w| w == secret)
}

#[test]
fn no_secret_stays_in_the_kept_client() {
    let answers = Rc::new(RefCell::new(vec![
        Reply::Data(&KEY),
        Reply::Refused(Status::BadSecret),
        Reply::Done,
        Reply::Done,
        Reply::Data(&UNLOCKED),
    ]));
    let seen = Rc::new(Cell::new((0, 0)));
    let mut k = ArdoiseKeys::new(Spy {
        answers: Rc::clone(&answers),
        seen: Rc::clone(&seen),
    });
    let text = k.activate(PHRASE).unwrap();
    assert_eq!(parse_recovery(&text), Some(KEY));
    let text_form = recovery_text(&KEY);
    let after = buffers(&seen);
    for secret in [PHRASE, &KEY, &text_form] {
        assert!(!holds(&after, secret), "après l'activation");
    }
    assert_eq!(k.unlock(WRONG), Err(KeysError::WrongSecret));
    assert!(!holds(&buffers(&seen), WRONG), "après une phrase refusée");
    assert_eq!(k.unlock_with_recovery(&text), Ok(()));
    assert!(!holds(&buffers(&seen), &KEY), "après la clé de secours");
    assert_eq!(k.unlock(PHRASE), Ok(()));
    assert!(!holds(&buffers(&seen), PHRASE), "après la phrase");
    assert_eq!(k.state(), Ok(KeyState::Unlocked));
    assert!(answers.borrow().is_empty());
}
