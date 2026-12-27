//! Les appels au noyau du bureau vers le moteur de rendu
//! (`silex_pilotes::rendu`) : `rendud`, `opaled`, et la mémoire de transfert
//! où le bureau pose des copies de ce qu'il confie.
//!
//! La mémoire de transfert est au bureau. Ce qu'il en prête est une mémoire
//! **dérivée**, en lecture, qu'il peut reprendre (`memory_revoke`) : au
//! retour de cet appel, plus aucun cœur ne la lit par le moteur, vivant ou
//! non. Le double envoyé n'a ni le droit d'écrire, ni celui de reprendre.
//!
//! À l'inverse, le moteur prête au bureau la mémoire des fenêtres partagées, que
//! le pilote de la carte peut reprendre à tout instant. Elle n'est projetée et
//! peinte que par l'étagère de Jaspe (`jaspe_lent::Shelf`), qui survit à la
//! reprise ; ici, seulement ses appels au noyau ([`Lender`]).

use alloc::boxed::Box;
use alloc::format;
use core::sync::atomic::{AtomicBool, Ordering, compiler_fence};

use basalte_sys::{
    ACCESS_READ, ACCESS_REVOCABLE, ACCESS_WRITE, INIT_SELF, MAX_MAP_PAGES, ObjectType, Rights,
    clock_now, handle_close, handle_duplicate, handle_info, memory_create, memory_derive,
    memory_map, memory_revoke, memory_unmap, thread_set_fault_handler,
};
use jaspe_gpu::engine::{self, Joined, Mapping};
use jaspe_lent::{Fault, Shelf, Stack};
use silex_messages::{Buffer, call_words};
use silex_pilotes::rendu::{CALL_WAIT_NS, Host, LABEL, Missed, ROOM, Words};

use crate::say;

/// Où la mémoire de transfert est projetée.
const TRANSFER_VA: u64 = 354 << 30;
const PAGE: u64 = 4096;
const PAGES: u64 = (ROOM as u64 * 4) / PAGE;

/// Où sont projetées les mémoires que prête le moteur : [`jaspe_lent::SLOTS`]
/// places de [`SHELF_SPAN`] octets, soit de 368 à 372 Gio. Rien d'autre n'y est :
/// les autres projections du bureau sont sous 362 Gio, son tas à 512.
const SHELF_VA: u64 = 368 << 30;
/// Plus que deux tampons du plus grand écran.
const SHELF_SPAN: u64 = 256 << 20;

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

/// Les appels au noyau de l'étagère des mémoires prêtées.
struct Lender;

// SAFETY: chaque méthode ne fait que l'appel du noyau qui porte son nom, sur ce
// processus, et rend son vrai résultat. `memory_map` projette ces pages à cette
// adresse, avec ces accès, ou rien ; `memory_unmap` rend le compte des pages
// qu'il vient de retirer ; `thread_set_fault_handler` fait reprendre ce fil à
// `entry` sur `stack`, l'adresse fautive dans `rdi`, l'instruction dans `rsi`.
// Le bureau n'a pas d'autre relais de faute, et rien d'autre ne projette ni ne
// retire dans la plage de l'étagère.
unsafe impl jaspe_lent::Kernel for Lender {
    fn bytes(&mut self, handle: u64) -> Option<u64> {
        let info = handle_info(handle, 0).ok()?;
        (info.word & 0xFF == ObjectType::Memory as u64).then_some(info.bytes)
    }

    fn map(&mut self, handle: u64, va: u64, first: u64, count: u64) -> bool {
        let access = ACCESS_READ | ACCESS_WRITE | ACCESS_REVOCABLE;
        memory_map(u64::from(INIT_SELF), handle, va, first, count, access).is_ok()
    }

    fn unmap(&mut self, va: u64, count: u64) -> Option<u64> {
        memory_unmap(u64::from(INIT_SELF), va, count).ok()
    }

    fn close(&mut self, handle: u64) {
        // Reprise par son auteur, elle est déjà morte.
        let _ = handle_close(handle);
    }

    fn relay(&mut self, entry: u64, stack: u64) -> bool {
        thread_set_fault_handler(entry, stack).is_ok()
    }

    fn most(&self) -> u64 {
        MAX_MAP_PAGES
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
    /// Les mémoires que prête le moteur.
    shelf: Shelf,
    #[cfg(feature = "essai-lent")]
    pause: crate::lent::Pause,
    #[cfg(feature = "essai-repris")]
    trap: crate::repris::Trap,
}

impl Kernel {
    /// # Safety
    /// Une seule fois par processus : l'étagère tient seule sa plage.
    pub unsafe fn new(buffer: Buffer, keeper: u64, notification: u64) -> Self {
        let stack = Box::leak(Box::new(Stack::new()));
        Self {
            buffer,
            keeper,
            notification,
            transfer: None,
            lent: None,
            witness: None,
            // SAFETY: la plage est multiple d'une page et rien d'autre du
            // bureau n'y est ([`SHELF_VA`]) ; cette étagère est la seule, par
            // le contrat de cette fonction.
            shelf: unsafe { Shelf::new(SHELF_VA, SHELF_SPAN, stack) },
            #[cfg(feature = "essai-lent")]
            pause: crate::lent::Pause::new(),
            #[cfg(feature = "essai-repris")]
            trap: crate::repris::Trap::new(),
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

    fn engine(
        &mut self,
        handle: u64,
        words: Words,
        joined: Joined,
        accept: bool,
    ) -> Result<(Words, Option<u64>), Missed> {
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
            accept,
            CALL_WAIT_NS,
        );
        #[cfg(feature = "essai-fluidite")]
        crate::mesure::called(start, "engine", words[0], (&answer).into());
        answer
    }

    /// L'image d'essai éprouve la copie, qui reste le repli.
    #[cfg(feature = "essai-lent")]
    fn shares(&self) -> bool {
        false
    }

    fn take(&mut self, number: u32, handle: u64, bytes: u64) -> Mapping {
        #[cfg(feature = "essai-repris")]
        let handle = self.trap.swap(number, handle, bytes);
        match self.shelf.take(&mut Lender, number, handle, bytes) {
            Ok(()) => Mapping::Done,
            Err(Fault::Left) => Mapping::Left,
            Err(_) => Mapping::Refused,
        }
    }

    fn paint(&mut self, number: u32, at: u64, stride: u32, width: usize, pixels: &[u32]) -> bool {
        #[cfg(feature = "essai-repris")]
        self.trap.painting(number);
        let place = (at, stride.into());
        let painted = self.shelf.paint(&mut Lender, number, place, width, pixels);
        if let Err(why) = painted {
            say(format!("engine: window not painted in its memory, {why:?}").as_bytes());
        }
        painted.is_ok()
    }

    fn unmap(&mut self, number: Option<u32>) -> bool {
        match number {
            Some(number) => self.shelf.drop(&mut Lender, number),
            None => self.shelf.clear(&mut Lender),
        }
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
