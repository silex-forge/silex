//! `arret` : éteint la machine à la demande du bureau, après avoir fait
//! éteindre la carte Wi-Fi.
//!
//! Le manifeste lui donne son point d'appel (`receive`), la capacité
//! d'arrêt (`power`), le droit d'appeler le pilote Wi-Fi
//! (`endpoint:wifi`) et son journal (`log`), chaque poignée lue par sa
//! capacité. Le bureau l'appelle à la place de tenir l'arrêt lui-même :
//! l'arrêt n'est qu'à ce service, qui ne fait rien d'autre.
//!
//! La carte doit être éteinte avant la machine : DMA arrêté, MAC éteinte.
//! Sinon, prêtée à QEMU, elle reste dans un état que Linux ne sait pas
//! reprendre, et elle ne survit pas à une remise à zéro. Sans carte ou
//! sans pilote, ou un pilote qui ne répond pas en 2 s (`call_until`,
//! Basalte 0.30.0), la machine s'éteint quand même (protocole :
//! [`silex_pilotes::arret`]).
#![no_std]
#![no_main]

use basalte_manifest::Cap;
use basalte_manifest::StartWord;
use basalte_manifest::start::{START_BYTES, StartBlock, start_block_address};
use basalte_sys::heap::{ProcessHeap, heap_words};
use basalte_sys::{
    Error, INFO_NOTIFICATION, POWER_OFF, call_until, clock_now, debug_write, log_write,
    message_info, process_exit, receive, reply, system_power,
};
use quartz_wire::{Call, Words, frames};
use silex_pilotes::arret::{self, Machine, Unanswered, WIFI_DEADLINE_NS};
use silex_pilotes::manifeste::service;

/// Borne du tas (un morceau de 2 Mio, l'unité de Basalte) : il ne grandit
/// qu'à la demande et rien n'est alloué ici, mais une bibliothèque liée
/// en demande un.
const HEAP_BYTES: usize = 2 << 20;

#[global_allocator]
static HEAP: ProcessHeap<{ heap_words(HEAP_BYTES) }> = ProcessHeap::new();

/// Code de sortie : bloc de départ illisible ou capacité absente.
const FAILED_BLOCK: u64 = 0xA1_0001;

/// Écrit une ligne au journal (`log`), préfixée par le noyau du nom du
/// service.
fn say(log: u64, text: &[u8]) {
    if log == 0 || log_write(log, text).is_err() {
        let _ = debug_write(b"arret: ");
        let _ = debug_write(text);
        let _ = debug_write(b"\n");
    }
}

/// Le pilote Wi-Fi et la machine, par les appels au noyau.
struct Basalte {
    power: u64,
    /// Point d'appel du pilote Wi-Fi.
    wifi: u64,
    /// Page du tampon de messages du fil (échéance de `call_until`).
    messages: u64,
}

impl Machine for Basalte {
    fn wifi_power_down(&mut self) -> Result<Words, Unanswered> {
        let info = message_info(0, 0, frames::LABEL, false);
        let deadline = clock_now(0).map_or(u64::MAX, |now| now.saturating_add(WIFI_DEADLINE_NS));
        // SAFETY: page du tampon de messages de ce seul fil, projetée en
        // lecture et écriture par `init` pour la vie du processus.
        match unsafe {
            call_until(
                self.messages,
                self.wifi,
                info,
                frames::power_down_request(),
                deadline,
            )
        } {
            Ok(answer) => Ok(answer.words),
            Err(Error::TimedOut) => Err(Unanswered::Late),
            Err(_) => Err(Unanswered::Gone),
        }
    }

    fn power_off(&mut self) -> u64 {
        // Ne revient que si la machine ne s'éteint pas.
        system_power(self.power, POWER_OFF).code()
    }
}

#[unsafe(no_mangle)]
extern "C" fn basalte_main(word: u64) -> ! {
    let messages = StartWord::decode(word).messages;
    if messages == 0 {
        say(0, b"no message buffer");
        process_exit(FAILED_BLOCK);
    }
    let address = start_block_address(messages);
    // SAFETY: `init` a projeté la page en lecture seule à l'adresse
    // convenue, avant de démarrer ce seul fil. On en lit l'en-tête.
    let bytes = unsafe { core::slice::from_raw_parts(address as *const u8, START_BYTES) };
    let Ok(block) = StartBlock::read(bytes) else {
        say(0, b"no start block");
        process_exit(FAILED_BLOCK);
    };
    let log = block.handle(Cap::Log).map_or(0, u64::from);
    let (Some(endpoint), Some(power)) = (block.handle(Cap::Receive), block.handle(Cap::Power))
    else {
        say(log, b"no endpoint or no power capability");
        process_exit(FAILED_BLOCK);
    };
    let mut machine = Basalte {
        power: u64::from(power),
        wifi: block
            .handle(Cap::Endpoint(service("wifi")))
            .map_or(0, u64::from),
        messages,
    };
    loop {
        let message = match receive(u64::from(endpoint), u64::MAX) {
            Ok(message) if message.info & INFO_NOTIFICATION != 0 => continue,
            Ok(message) => message,
            Err(_) => continue,
        };
        let asked = Call::from_info(message.label, message.info, message.words);
        let words = if arret::accepts(asked.label, asked.words, asked.bytes, asked.handles) {
            say(log, b"power off asked");
            arret::serve(&mut machine, &mut |line| say(log, line))
        } else {
            [Error::InvalidArgument.code(), 0, 0, 0]
        };
        // Un appelant mort entre-temps n'attend plus de réponse.
        let _ = reply(message_info(0, 0, arret::LABEL, false), words);
    }
}
