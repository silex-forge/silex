//! `retourd` : le retour d'une image d'essai lancée sans personne au clavier.
//!
//! ```text
//! caps = [endpoint:fs, power, log-read, log]
//! ```
//!
//! Il garde le journal du noyau dans un fichier de son dossier privé de la
//! partition d'essai, puis redémarre la machine à la fin d'un délai fixe,
//! compté de son départ, ou de la fin de la préparation d'une partition vierge
//! ([`silex_pilotes::retour`]). Ni écran, ni clavier, ni
//! dialogue ; aucun appel n'attend au-delà de la fin de l'essai.
//!
//! Ce qu'il ne couvre pas : un noyau figé ou en panique, `init` mort, ou ce
//! processus que rien ne fait plus tourner. Le bouton reste alors le seul
//! moyen.
//!
//! Il n'est que dans les images que `cargo xtask intel` construit : sa marque
//! le fait refuser par `cargo xtask cle`.
#![no_std]
#![no_main]

use core::cell::Cell;

use basalte_manifest::start::{START_BYTES, StartBlock, start_block_address};
use basalte_manifest::{Cap, StartWord};
use basalte_sys::heap::{ProcessHeap, heap_words};
use basalte_sys::{
    POWER_REBOOT, clock_now, debug_write, log_read, log_write, notification_create, process_exit,
    system_power, wait,
};
use silex_messages::{Buffer, FilesWire, FilesWireWithin};
use silex_pilotes::files::{ArdoiseFiles, patience};
use silex_pilotes::journal::{CHUNK, Chunk, KernelJournal, LogRead};
use silex_pilotes::manifeste::service;
use silex_pilotes::retour::{PERIOD_NS, Recorder, Schedule, within};

/// Marque d'une image d'essai, lisible dans le binaire : jamais dans l'image
/// d'une clé.
#[used]
static TEST_BUILD: [u8; 25] = *b"SILEX-TEST-BUILD: retourd";

/// Borne du tas (un morceau de 2 Mio, l'unité de Basalte) : le journal gardé
/// (128 Kio, et sa copie quand il grandit).
const HEAP_BYTES: usize = 2 << 20;

#[global_allocator]
static HEAP: ProcessHeap<{ heap_words(HEAP_BYTES) }> = ProcessHeap::new();

/// Code de sortie : bloc de départ illisible ou capacité absente.
const FAILED_BLOCK: u64 = 0xE1_0001;

/// Écrit une ligne au journal (`log`), préfixée par le noyau du nom du
/// service.
fn say(log: u64, text: &[u8]) {
    if log == 0 || log_write(log, text).is_err() {
        let _ = debug_write(b"retour: ");
        let _ = debug_write(text);
        let _ = debug_write(b"\n");
    }
}

/// L'horloge ; illisible, l'essai est fini : rien n'attendrait.
fn now() -> u64 {
    clock_now(0).unwrap_or(u64::MAX)
}

/// La capacité `log-read`.
struct KernelLog {
    handle: u64,
    buffer: Buffer,
}

impl LogRead for KernelLog {
    fn read(&mut self, cursor: u64, out: &mut [u8; CHUNK]) -> Option<Chunk> {
        let read = log_read(self.handle, cursor).ok()?;
        let len = usize::try_from(read.len).map_or(CHUNK, |n| n.min(CHUNK));
        Some(Chunk {
            len: self.buffer.take_into(len, out),
            next: read.next,
            lost: read.lost,
        })
    }
}

#[unsafe(no_mangle)]
extern "C" fn basalte_main(word: u64) -> ! {
    let mut schedule = Schedule::starting(now());
    let end = Cell::new(schedule.end());
    let messages = StartWord::decode(word).messages;
    let Some(buffer) = Buffer::new(messages) else {
        say(0, b"no message buffer");
        process_exit(FAILED_BLOCK);
    };
    let address = start_block_address(messages);
    // SAFETY: `init` a projeté la page en lecture seule à l'adresse
    // convenue, avant de démarrer ce seul fil. On en lit l'en-tête.
    let bytes = unsafe { core::slice::from_raw_parts(address as *const u8, START_BYTES) };
    let Ok(block) = StartBlock::read(bytes) else {
        say(0, b"no start block");
        process_exit(FAILED_BLOCK);
    };
    let log = block.handle(Cap::Log).map_or(0, u64::from);
    let (Some(power), Some(reader), Some(files)) = (
        block.handle(Cap::Power),
        block.handle(Cap::LogRead),
        block.handle(Cap::Endpoint(service("fs"))),
    ) else {
        say(log, b"a capability is missing");
        process_exit(FAILED_BLOCK);
    };
    let mut journal = KernelJournal::new(KernelLog {
        handle: u64::from(reader),
        buffer,
    });
    let mut files = ArdoiseFiles::new(FilesWireWithin {
        wire: FilesWire {
            buffer,
            endpoint: u64::from(files),
        },
        wait: |words, data: &[u8]| within(patience(words, data), now(), end.get()),
    });
    let mut recorder = Recorder::default();
    let mut keep = || {
        recorder.read(&mut journal);
        // Le service de fichiers lit la partition entière : il ne répondra
        // qu'après, et un redémarrage lui ferait tout recommencer.
        if recorder.volume_preparing() {
            if schedule.preparing(now()) {
                say(
                    log,
                    b"the volume is being prepared, not waited for: this trial kernel restarts at 240 s",
                );
            }
            end.set(schedule.end());
            return;
        }
        let access = files.access();
        if let Some(line) = recorder.save(access, &mut files) {
            say(log, line.as_bytes());
        }
    };
    let timer = notification_create().unwrap_or(0);
    say(log, b"trial image: the machine restarts by itself in 120 s");
    loop {
        // La dernière lecture part avant la fin : les appels aux fichiers
        // n'attendent plus après elle.
        let last = now() >= end.get().saturating_sub(2 * PERIOD_NS);
        if last {
            say(log, b"trial over, restarting the machine");
        }
        keep();
        if last {
            system_power(u64::from(power), POWER_REBOOT);
            say(log, b"FAILED: the machine did not restart");
            process_exit(FAILED_BLOCK);
        }
        let _ = wait(timer, now().saturating_add(PERIOD_NS));
    }
}
