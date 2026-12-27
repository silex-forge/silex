//! Les appels au noyau du bureau vers le moteur de rendu
//! (`silex_pilotes::rendu`) : `rendud`, `opaled`, et la mémoire de transfert
//! où le bureau pose des copies de ce qu'il confie.
//!
//! La mémoire de transfert est au bureau. Ce qu'il en prête est une mémoire
//! **dérivée**, en lecture, qu'il peut reprendre (`memory_revoke`) : au
//! retour de cet appel, plus aucun cœur ne la lit par le moteur, vivant ou
//! non. Le double envoyé n'a ni le droit d'écrire, ni celui de reprendre.

use alloc::format;
use core::sync::atomic::{AtomicBool, Ordering, compiler_fence};

use basalte_sys::{
    ACCESS_READ, ACCESS_WRITE, INIT_SELF, MAX_MAP_PAGES, Rights, clock_now, handle_close,
    handle_duplicate, memory_create, memory_derive, memory_map, memory_revoke,
};
use jaspe_gpu::engine::{self, Joined};
use silex_messages::{Buffer, call_words};
use silex_pilotes::rendu::{CALL_WAIT_NS, Host, LABEL, Missed, ROOM, Words};

use crate::say;

/// Où la mémoire de transfert est projetée.
const TRANSFER_VA: u64 = 354 << 30;
const PAGE: u64 = 4096;
const PAGES: u64 = (ROOM as u64 * 4) / PAGE;

/// Ce que reçoit le moteur d'une mémoire du bureau.
const LENT: Rights = Rights::READ.union(Rights::MAP).union(Rights::TRANSFER);

/// Un verrouillage vient d'être demandé : la prochaine image du processeur, la
/// première quoi qu'on ait dit au moteur, est datée au journal (`carte`).
pub static LOCKING: AtomicBool = AtomicBool::new(false);

/// À chaque verrouillage, avant qu'il parte (`silex_pilotes::keys::Locks`).
pub fn locking() {
    if !LOCKING.swap(true, Ordering::Relaxed) {
        let now = clock_now(0).map_or(0, |ns| ns / 1_000_000);
        say(format!("lock asked at {now} ms").as_bytes());
    }
}

/// Le côté noyau du bureau.
pub struct Kernel {
    buffer: Buffer,
    /// Le point d'appel de `rendud`.
    keeper: u64,
    /// La notification du bureau, que `rendud` lève à la mort du moteur.
    notification: u64,
    /// La mémoire de transfert, projetée à [`TRANSFER_VA`] ; prise au premier
    /// besoin.
    transfer: Option<u64>,
    /// Ce qui en est prêté.
    lent: Option<u64>,
    /// Une page que le bureau paie et que personne ne peut reprendre : tant
    /// qu'elle vit, il vit.
    witness: Option<u64>,
    #[cfg(feature = "essai-lent")]
    pause: crate::lent::Pause,
}

impl Kernel {
    pub const fn new(buffer: Buffer, keeper: u64, notification: u64) -> Self {
        Self {
            buffer,
            keeper,
            notification,
            transfer: None,
            lent: None,
            witness: None,
            #[cfg(feature = "essai-lent")]
            pause: crate::lent::Pause::new(),
        }
    }

    /// La mémoire de transfert, créée et projetée s'il le faut.
    fn transfer(&mut self) -> Option<u64> {
        if self.transfer.is_none() {
            let memory = memory_create(PAGES).ok()?;
            let mut done = 0;
            while done < PAGES {
                let count = (PAGES - done).min(MAX_MAP_PAGES);
                let mapped = memory_map(
                    u64::from(INIT_SELF),
                    memory,
                    TRANSFER_VA + done * PAGE,
                    done,
                    count,
                    ACCESS_READ | ACCESS_WRITE,
                );
                if mapped.is_err() {
                    say(b"FAILED: engine transfer not mapped");
                    let _ = handle_close(memory);
                    return None;
                }
                done += count;
            }
            self.transfer = Some(memory);
        }
        self.transfer
    }

    /// Le double à envoyer ; `None` : la mémoire manque.
    fn double(&mut self, joined: Joined) -> Option<u64> {
        let source = match joined {
            Joined::Nothing => return None,
            Joined::Witness => {
                if self.witness.is_none() {
                    self.witness = memory_create(1).ok();
                }
                self.witness?
            }
            Joined::Transfer => {
                let transfer = self.transfer()?;
                if self.lent.is_none() {
                    let rights = LENT.union(Rights::DUPLICATE).union(Rights::REVOKE);
                    self.lent = memory_derive(transfer, 0, PAGES, u64::from(rights.bits()), 0).ok();
                }
                self.lent?
            }
        };
        handle_duplicate(source, u64::from(LENT.bits()), 0, 0).ok()
    }
}

impl Host for Kernel {
    fn keeper(&mut self, words: Words, note: bool) -> Result<(Words, Option<u64>), Missed> {
        let given = if note {
            let rights = Rights::SEND.union(Rights::TRANSFER);
            let double = handle_duplicate(self.notification, u64::from(rights.bits()), 0, 0);
            Some((double.map_err(|_| Missed::Late)?, Rights::SEND))
        } else {
            None
        };
        #[cfg(feature = "essai-fluidite")]
        let start = crate::mesure::now();
        let answer = call_words(
            self.buffer,
            self.keeper,
            LABEL,
            words,
            given,
            note,
            CALL_WAIT_NS,
        );
        #[cfg(feature = "essai-fluidite")]
        crate::mesure::called(start, "keeper", words[0], (&answer).into());
        answer
    }

    fn engine(&mut self, handle: u64, words: Words, joined: Joined) -> Result<Words, Missed> {
        #[cfg(feature = "essai-lent")]
        if self.pause.holds(&words) {
            return Err(Missed::Late);
        }
        let given = match (joined, self.double(joined)) {
            (Joined::Nothing, _) => None,
            (_, Some(double)) => Some((double, LENT)),
            // Mémoire épuisée : rien n'est parti, Jaspe renonce à l'échéance.
            (_, None) => return Err(Missed::Late),
        };
        #[cfg(feature = "essai-fluidite")]
        let start = crate::mesure::now();
        let answer = call_words(
            self.buffer,
            handle,
            engine::LABEL,
            words,
            given,
            false,
            CALL_WAIT_NS,
        );
        #[cfg(feature = "essai-fluidite")]
        crate::mesure::called(start, "engine", words[0], (&answer).into());
        answer.map(|(words, _)| words)
    }

    fn take_back(&mut self) {
        // Un refus ne peut dire que « déjà fait » : le droit est demandé à la
        // dérivation, sans lui rien n'est prêté.
        if let Some(lent) = self.lent.take()
            && memory_revoke(lent).is_err()
        {
            say(b"engine: lent memory already taken back");
        }
    }

    fn close(&mut self, engine: u64) {
        let _ = handle_close(engine);
    }

    fn write(&mut self, at: usize, words: &[u32]) {
        let Some(room) = ROOM.checked_sub(at) else {
            return;
        };
        if self.transfer().is_none() {
            return;
        }
        let count = words.len().min(room);
        // SAFETY: `at + count <= ROOM` mots, projetés en lecture et écriture à
        // `TRANSFER_VA` par `transfer` pour la vie du processus, alignés sur
        // 4 octets ; ce seul fil y écrit, et le moteur ne fait que lire.
        unsafe {
            core::ptr::copy_nonoverlapping(
                words.as_ptr(),
                (TRANSFER_VA as *mut u32).add(at),
                count,
            );
        }
    }

    fn wipe(&mut self) {
        // Jamais projetée, elle n'a rien à effacer.
        if self.transfer.is_none() {
            return;
        }
        for at in 0..ROOM / 2 {
            // SAFETY: comme `write` ; `ROOM` est pair et la page alignée.
            unsafe { (TRANSFER_VA as *mut u64).add(at).write_volatile(0) };
        }
        compiler_fence(Ordering::SeqCst);
    }

    fn now(&self) -> u64 {
        clock_now(0).map_or(0, |ns| ns / 1_000_000)
    }

    fn say(&mut self, line: &str) {
        say(line.as_bytes());
    }
}
