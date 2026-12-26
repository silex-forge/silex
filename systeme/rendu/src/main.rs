//! `rendud` : garde le moteur de rendu par carte graphique (`opaled`
//! d'Opale) pour le bureau.
//!
//! La logique est dans la bibliothèque ; ce fichier fait les appels au
//! noyau. Le service tient l'entrée `opaled` de l'image de démarrage (elle
//! seule), le point d'appel du pilote de la carte, son journal, et son point
//! de réception, que le bureau seul appelle. Au moteur il ne donne que ce
//! qu'`init` lui aurait donné : un point de réception neuf, le pilote, le
//! journal.
//!
//! Le pilote ne sert l'accélération qu'au service que son manifeste nomme
//! (`endpoint:rendu` dans `[gpu]`), reconnu à l'étiquette de sa poignée ; le
//! moteur reçoit un double de celle-ci, qui la porte aussi.
#![no_std]
#![no_main]

extern crate alloc;

use basalte_abi::BAND_SESSION;
use basalte_elf::pie::Pie;
use basalte_manifest::start::{Grant, START_BYTES, StartBlock, start_block_address};
use basalte_manifest::{Cap, StartWord};
use basalte_sys::heap::{ProcessHeap, heap_words};
use basalte_sys::spawn::{Loader, Why, give};
use basalte_sys::{
    ACCESS_READ, DUPLICATE_SET_TAG, Error, INIT_SELF, MAX_MAP_PAGES, PROCESS_DEAD,
    PROCESS_SUPERVISOR, Rights, THREAD_SPEC_VERSION, ThreadSpec, clock_now, cycle_counter,
    debug_write, endpoint_create, handle_close, handle_duplicate, hardware_random, log_write,
    memory_create, memory_map, notification_bind, notification_create, notify, process_create,
    process_exit, process_grant, process_kill, process_name, process_quota, process_start,
    process_status, thread_create, thread_yield,
};
use quartz_wire::accel;
use silex_messages::{Buffer, call_words, receive_words, reply_words};
use silex_pilotes::manifeste::service;
use silex_pilotes::rendu::{LABEL, REFUSED};
use silex_rendu::{Engine, Keeper, Kernel};

/// Borne du tas : rien n'y est gardé.
const HEAP_BYTES: usize = 2 << 20;

#[global_allocator]
static HEAP: ProcessHeap<{ heap_words(HEAP_BYTES) }> = ProcessHeap::new();

/// Code de sortie : bloc de départ illisible ou capacité absente.
const FAILED_BLOCK: u64 = 0xD4_0001;
/// L'entrée du moteur dans l'image de démarrage.
const ENGINE_ENTRY: &str = "opaled";
/// Où elle est projetée, en lecture.
const ENGINE_VA: u64 = 64 << 30;
/// La fenêtre du chargeur (1 Gio), que rien d'autre n'occupe.
const SCRATCH_VA: u64 = 128 << 30;
const PAGE: u64 = 4096;
/// Quota du moteur, pris sur celui du service (48 Mio, demande AS-9 d'Opale).
const ENGINE_PAGES: u64 = (48 << 20) / PAGE;
/// Bit de la notification de fin du moteur.
const ENDED: u64 = 1;
const NS_PER_MS: u64 = 1_000_000;
/// Ce que la mort d'un moteur tué est attendue sur place (ms), moins que ce
/// que le bureau attend une réponse ; au-delà, elle est redemandée.
const DEATH_WAIT_MS: u64 = 3;
/// Ce que le pilote est attendu à chaque question (ns).
const DRIVER_WAIT_NS: u64 = 100 * NS_PER_MS;
/// Étiquette de la poignée que le bureau reçoit du moteur.
const DESKTOP_TAG: u64 = 1;
/// Image d'essai : l'âge auquel le premier moteur est tué (ms).
#[cfg(feature = "essai-mort")]
const TEST_DEATH_MS: u64 = 20_000;
/// Marque d'une image d'essai, lisible dans le binaire et dite au journal :
/// jamais dans l'image d'une clé.
#[cfg(feature = "essai-mort")]
#[used]
static TEST_BUILD: [u8; 34] = *b"SILEX-TEST-BUILD: rendu essai-mort";

fn say(log: u64, text: &[u8]) {
    if log == 0 || log_write(log, text).is_err() {
        let _ = debug_write(b"rendud: ");
        let _ = debug_write(text);
        let _ = debug_write(b"\n");
    }
}

fn now_ms() -> u64 {
    clock_now(0).map_or(0, |ns| ns / NS_PER_MS)
}

/// Où en est la question « la carte sait-elle dessiner ? » : une session
/// ouverte puis fermée chez le pilote, la seule façon qu'il ait de le dire.
#[derive(Clone, Copy)]
enum Probe {
    /// « Bonjour » à dire.
    Hello,
    /// Son issue à prendre.
    Opening,
    /// « Au revoir » à dire.
    Bye,
    /// Son issue à prendre.
    Closing,
}

/// Les appels au noyau du service.
struct Basalte {
    log: u64,
    /// Le pilote de la carte.
    gpu: u64,
    /// L'indice de ce service pour le bloc de départ du moteur.
    messages: Buffer,
    engine: Option<&'static [u8]>,
    /// Levée à la fin du moteur, reçue avec les messages.
    ended: u64,
    /// Une page payée ici : le témoin de vie du « bonjour ».
    witness: u64,
    probe: Probe,
    loader: Loader,
    #[cfg(feature = "essai-mort")]
    test_death: Option<(u64, u64)>,
    #[cfg(feature = "essai-mort")]
    test_done: bool,
}

const fn bits(rights: Rights) -> u64 {
    rights.bits() as u64
}

impl Basalte {
    /// Une demande au pilote ; son état, `None` sans réponse.
    fn driver(&self, op: u64, witness: bool) -> Option<u64> {
        let rights = Rights::READ.union(Rights::MAP).union(Rights::TRANSFER);
        let given = if witness {
            let double = handle_duplicate(self.witness, bits(rights), 0, 0).ok()?;
            Some((double, rights))
        } else {
            None
        };
        let words = [op, 0, 0, 0];
        let (words, stray) = call_words(
            self.messages,
            self.gpu,
            accel::LABEL,
            words,
            given,
            true,
            DRIVER_WAIT_NS,
        )
        .ok()?;
        if let Some(stray) = stray {
            let _ = handle_close(stray);
        }
        Some(words[0])
    }

    /// Construit le moteur dans `child`, processus créé, et le démarre : le
    /// bloc de départ est celui qu'`init` écrit pour `caps = [receive,
    /// endpoint:gpu, log]`, que le moteur lit et dont il suppose l'ordre.
    fn build(&mut self, child: u64, image: &[u8], endpoint: u64) -> Result<(), Why> {
        let pie = Pie::parse(image).map_err(|_| b"elf".as_slice())?;
        let random = || hardware_random().unwrap_or_else(cycle_counter);
        let loaded = self.loader.load(child, &pie, [random(), random()])?;
        let given = [
            (Cap::Receive, endpoint, Rights::RECEIVE),
            (Cap::Endpoint(service("gpu")), self.gpu, Rights::SEND),
            (Cap::Log, self.log, Rights::WRITE),
        ];
        let mut grants = [Grant::absent(Cap::Receive); 3];
        for (grant, (cap, handle, rights)) in grants.iter_mut().zip(given) {
            let at = process_grant(child, handle, bits(rights)).map_err(|_| b"grant".as_slice())?;
            let at = u32::try_from(at).map_err(|_| b"grant index".as_slice())?;
            *grant = Grant::entry(cap, at, 0);
        }
        let block = StartBlock::with_grants(None, grants).ok_or(b"start block".as_slice())?;
        let messages_va = loaded.layout.messages();
        self.loader
            .give_read_only(child, start_block_address(messages_va), 1, |page| {
                block.write(page).map(|_| ())
            })?;
        let messages = give(child, 1, messages_va)?;
        let word = StartWord {
            restarts: 0,
            init_word: 0,
            messages: messages_va,
        };
        let made = word
            .encode()
            .ok_or(b"start word".as_slice())
            .and_then(|arg| {
                let spec = ThreadSpec {
                    version: THREAD_SPEC_VERSION,
                    entry: loaded.layout.base + pie.entry(),
                    stack: loaded.layout.stack_top,
                    arg,
                    handles: messages,
                    fs_base: loaded.fs_base,
                    ..ThreadSpec::default()
                };
                thread_create(child, &spec).map_err(|_| b"thread".as_slice())
            });
        let _ = handle_close(messages);
        let _ = handle_close(made?);
        loop {
            match process_start(child) {
                Ok(()) => return Ok(()),
                Err(Error::WouldBlock) => {}
                Err(_) => return Err(b"start"),
            }
        }
    }

    fn try_launch(&mut self) -> Result<Engine, Why> {
        let image = self
            .engine
            .ok_or(b"no engine in the boot image".as_slice())?;
        let endpoint = endpoint_create().map_err(|_| b"endpoint".as_slice())?;
        // Le bureau et ce service n'en tiennent qu'un droit d'appeler : le
        // moteur seul reçoit, et sa mort fait échouer tout appel.
        let calls = handle_duplicate(
            endpoint,
            bits(Rights::TAGGED),
            DESKTOP_TAG,
            DUPLICATE_SET_TAG,
        );
        // La bande du bureau, pas celle des services : ce moteur attend la carte
        // en cédant le cœur en boucle, et un moteur qui tournerait à vide
        // figerait le bureau, qui doit pouvoir s'en passer.
        let child = process_create(
            ENGINE_PAGES,
            BAND_SESSION | PROCESS_SUPERVISOR,
            self.ended,
            ENDED,
        );
        let built = match (&child, &calls) {
            (Ok(child), Ok(_)) => {
                let _ = process_name(*child, ENGINE_ENTRY.as_bytes());
                self.build(*child, image, endpoint)
            }
            _ => Err(b"process".as_slice()),
        };
        let _ = handle_close(endpoint);
        match (built, child, calls) {
            (Ok(()), Ok(process), Ok(endpoint)) => Ok(Engine { process, endpoint }),
            (built, child, calls) => {
                for handle in [child, calls].into_iter().flatten() {
                    let _ = handle_close(handle);
                }
                Err(built.err().unwrap_or(b"process"))
            }
        }
    }
}

impl Kernel for Basalte {
    fn now(&self) -> u64 {
        now_ms()
    }

    fn card(&mut self) -> Option<bool> {
        let (op, witness) = match self.probe {
            Probe::Hello => (accel::OP_HELLO, true),
            Probe::Opening | Probe::Closing => (accel::OP_RESULT, false),
            Probe::Bye => (accel::OP_BYE, false),
        };
        // Sans réponse, ou « occupé » : la même question, plus tard.
        let status = self.driver(op, witness)?;
        match (self.probe, status) {
            (_, accel::STATUS_NONE) => {
                say(self.log, b"no card able to draw, no engine started");
                return Some(false);
            }
            (Probe::Hello, accel::STATUS_PENDING) => self.probe = Probe::Opening,
            (Probe::Hello | Probe::Opening, accel::STATUS_OK) => self.probe = Probe::Bye,
            (Probe::Bye, accel::STATUS_PENDING) => self.probe = Probe::Closing,
            (Probe::Bye | Probe::Closing, accel::STATUS_OK) => {
                say(self.log, b"card able to draw, engine started when asked");
                return Some(true);
            }
            (_, accel::STATUS_PENDING | accel::STATUS_BUSY) => {}
            _ => self.probe = Probe::Hello,
        }
        None
    }

    fn launch(&mut self) -> Option<Engine> {
        match self.try_launch() {
            Ok(engine) => {
                say(self.log, b"engine started");
                #[cfg(feature = "essai-mort")]
                if !self.test_done {
                    self.test_death = Some((engine.process, now_ms() + TEST_DEATH_MS));
                }
                Some(engine)
            }
            Err(why) => {
                say(self.log, b"FAILED engine not started:");
                say(self.log, why);
                None
            }
        }
    }

    fn gone(&mut self, process: u64) -> bool {
        let gone = process_status(process).is_ok_and(|s| s.state & 0xFF == PROCESS_DEAD)
            && process_quota(process).is_ok_and(|q| q.reserved == 0);
        if gone {
            say(self.log, b"engine dead");
        }
        gone
    }

    fn kill(&mut self, process: u64) -> bool {
        let killed = process_kill(process);
        let start = now_ms();
        while !self.gone(process) {
            if killed.is_err() || now_ms().saturating_sub(start) >= DEATH_WAIT_MS {
                say(self.log, b"engine asked to die, not dead yet");
                return false;
            }
            thread_yield();
        }
        true
    }

    fn double(&mut self, endpoint: u64) -> Option<u64> {
        let rights = Rights::SEND.union(Rights::TRANSFER);
        handle_duplicate(endpoint, bits(rights), 0, 0).ok()
    }

    fn notify(&mut self, note: u64, bits: u64) {
        let _ = notify(note, bits);
    }

    fn close(&mut self, handle: u64) {
        let _ = handle_close(handle);
    }
}

/// L'entrée du moteur, projetée en lecture ; `None` si l'image n'en a pas.
fn engine_entry(block: &StartBlock) -> Option<&'static [u8]> {
    let grant = block.entry(ENGINE_ENTRY)?;
    let handle = u64::from(grant.handle?);
    let bytes = u64::from(grant.bytes);
    let pages = bytes.div_ceil(PAGE);
    // Le noyau projette au plus `MAX_MAP_PAGES` pages par appel.
    let mut done = 0;
    while done < pages {
        let count = (pages - done).min(MAX_MAP_PAGES);
        let at = ENGINE_VA + done * PAGE;
        memory_map(u64::from(INIT_SELF), handle, at, done, count, ACCESS_READ).ok()?;
        done += count;
    }
    let bytes = usize::try_from(bytes).ok()?;
    // SAFETY: l'entrée vient d'être projetée en lecture à `ENGINE_VA`, sur ses
    // pages entières, dont `bytes` octets sont les siens, pour la vie du
    // processus ; le noyau a scellé l'image, personne n'y écrit.
    Some(unsafe { core::slice::from_raw_parts(ENGINE_VA as *const u8, bytes) })
}

fn fail(log: u64, why: &[u8]) -> ! {
    say(log, why);
    process_exit(FAILED_BLOCK)
}

#[unsafe(no_mangle)]
extern "C" fn basalte_main(word: u64) -> ! {
    let messages = StartWord::decode(word).messages;
    let Some(buffer) = Buffer::new(messages) else {
        fail(0, b"no message buffer");
    };
    let address = start_block_address(messages);
    // SAFETY: `init` a projeté la page en lecture seule à l'adresse
    // convenue, avant de démarrer ce seul fil. On en lit l'en-tête.
    let bytes = unsafe { core::slice::from_raw_parts(address as *const u8, START_BYTES) };
    let Ok(block) = StartBlock::read(bytes) else {
        fail(0, b"no start block");
    };
    let log = block.handle(Cap::Log).map_or(0, u64::from);
    let Some(endpoint) = block.handle(Cap::Receive).map(u64::from) else {
        fail(log, b"no endpoint");
    };
    let ended = match notification_create() {
        Ok(ended) if notification_bind(ended, endpoint).is_ok() => ended,
        _ => fail(log, b"no notification"),
    };
    let Ok(witness) = memory_create(1) else {
        fail(log, b"no witness page");
    };
    let engine = engine_entry(&block);
    if engine.is_none() {
        say(log, b"no engine in the boot image, the processor draws");
    }
    #[cfg(feature = "essai-mort")]
    say(log, TEST_BUILD.get(18..).unwrap_or_default());
    let mut kernel = Basalte {
        log,
        gpu: block
            .handle(Cap::Endpoint(service("gpu")))
            .map_or(0, u64::from),
        messages: buffer,
        engine,
        ended,
        witness,
        probe: Probe::Hello,
        // SAFETY: la plage d'un gibioctet à `SCRATCH_VA` n'est projetée par
        // rien d'autre (binaire, pile et tas sont ailleurs, l'entrée du
        // moteur à `ENGINE_VA`), et ce chargeur est le seul du processus.
        loader: unsafe { Loader::new(SCRATCH_VA) },
        #[cfg(feature = "essai-mort")]
        test_death: None,
        #[cfg(feature = "essai-mort")]
        test_done: false,
    };
    let mut keeper = Keeper::new(now_ms(), engine.is_some());
    loop {
        let deadline = keeper.deadline(now_ms());
        #[cfg(feature = "essai-mort")]
        let deadline = [deadline, kernel.test_death.map(|(_, at)| at)]
            .into_iter()
            .flatten()
            .min();
        let until = deadline.map_or(u64::MAX, |ms| ms.saturating_mul(NS_PER_MS));
        if let Some(asked) = receive_words(buffer, endpoint, until) {
            // Le tampon ne porte jamais d'octets de ces protocoles.
            let (words, given) = if asked.label == LABEL && !asked.bytes {
                keeper.serve(&mut kernel, asked.words, asked.handle)
            } else {
                if let Some(handle) = asked.handle {
                    let _ = handle_close(handle);
                }
                ([REFUSED, 0, 0, 0], None)
            };
            let given = given.map(|handle| (handle, Rights::SEND));
            if !reply_words(buffer, asked.label, words, given)
                && let Some((handle, _)) = given
            {
                // Le bureau n'attendait plus : il redemandera.
                let _ = handle_close(handle);
            }
        }
        #[cfg(feature = "essai-mort")]
        if let Some((process, at)) = kernel.test_death
            && now_ms() >= at
        {
            (kernel.test_death, kernel.test_done) = (None, true);
            say(log, b"TEST BUILD: engine killed without a word");
            let _ = process_kill(process);
        }
        keeper.tick(&mut kernel);
    }
}
