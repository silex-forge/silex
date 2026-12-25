//! `terminald` : lance le shell de chaque fenêtre de « Terminal » et sert
//! son pseudo-terminal.
//!
//! La logique est dans la bibliothèque ; ce fichier fait les appels au
//! noyau. Le service tient l'entrée `nacre` de l'image de démarrage (elle
//! seule, jamais l'image entière), un accès aux fichiers partagés et le
//! journal. Le shell reçoit deux poignées et rien d'autre : son terminal et
//! les fichiers partagés ; ni image de démarrage (il ne lance donc aucun
//! programme externe), ni journal, ni matériel, ni réseau.
#![no_std]
#![no_main]

extern crate alloc;

use alloc::vec::Vec;

use basalte_abi::BAND_APPLICATIONS;
use basalte_manifest::start::{START_BYTES, StartBlock, start_block_address};
use basalte_manifest::{Cap, StartWord};
use basalte_sys::heap::{ProcessHeap, heap_words};
use basalte_sys::spawn::{Command, Grant, Loader};
use basalte_sys::{
    ACCESS_READ, DUPLICATE_SET_TAG, INIT_SELF, MAX_MAP_PAGES, PROCESS_DEAD, Rights, clock_now,
    cycle_counter, debug_write, endpoint_revoke, handle_close, handle_duplicate, hardware_random,
    log_write, memory_map, notification_bind, notification_create, notify, process_exit,
    process_kill, process_quota, process_status, thread_yield,
};
use silex_messages::{
    Buffer, FilesWire, FilesWireUntil, receive_with_handle, reply_bytes, reply_with_handle,
};
use silex_pilotes::files::{Access, ArdoiseFiles};
use silex_pilotes::manifeste::service;
use silex_pilotes::shell::{CALL_WAIT_NS, FILES_WAIT_NS, FRAME, Refusal, Volume};
use silex_terminal::{Kernel, Terminals};

/// Borne du tas : l'affichage gardé de chaque fenêtre et sa session.
const HEAP_BYTES: usize = 2 << 20;

#[global_allocator]
static HEAP: ProcessHeap<{ heap_words(HEAP_BYTES) }> = ProcessHeap::new();

/// Code de sortie : bloc de départ illisible ou capacité absente.
const FAILED_BLOCK: u64 = 0xD2_0001;
/// L'entrée du shell dans l'image de démarrage.
const SHELL_ENTRY: &str = "nacre";
/// Où elle est projetée, en lecture.
const SHELL_VA: u64 = 64 << 30;
/// La fenêtre du chargeur (1 Gio), que rien d'autre n'occupe.
const SCRATCH_VA: u64 = 128 << 30;
const PAGE: u64 = 4096;
/// Quota d'un shell, pris sur celui du service (56 Mio).
const SHELL_PAGES: u64 = (56 << 20) / PAGE;
/// Bit de la notification de fin des shells.
const ENDED: u64 = 1;
const NS_PER_MS: u64 = 1_000_000;
/// Ce que la mort d'un shell tué est attendue sur place (ms), bien en deçà
/// de ce que le bureau attend une réponse ; au-delà, elle est redemandée.
const DEATH_WAIT_MS: u64 = 100;
const _: () = assert!(DEATH_WAIT_MS * 2 * NS_PER_MS < CALL_WAIT_NS);

/// Ce que tient une poignée de pseudo-terminal.
const GIVEN: Rights = Rights::TAGGED;

fn say(log: u64, text: &[u8]) {
    if log == 0 || log_write(log, text).is_err() {
        let _ = debug_write(b"terminald: ");
        let _ = debug_write(text);
        let _ = debug_write(b"\n");
    }
}

fn now_ms() -> u64 {
    clock_now(0).map_or(0, |ns| ns / NS_PER_MS)
}

/// Les appels au noyau du service.
struct Basalte {
    log: u64,
    endpoint: u64,
    messages: Buffer,
    /// Les fichiers partagés de la partition d'essai.
    files: u64,
    /// Ceux en mémoire, que le bureau montre quand la partition manque.
    memory: u64,
    /// L'exécutable du shell, s'il est dans l'image.
    shell: Option<&'static [u8]>,
    /// Levée à la fin de chaque shell, reçue avec les messages.
    ended: u64,
    loader: Loader,
}

impl Basalte {
    /// La poignée des fichiers de `volume`. La partition doit être lue
    /// ouverte à l'instant : fermée, muette ou d'état inconnu, aucun shell ne
    /// la reçoit, et la mémoire ne la remplace jamais.
    fn files_of(&self, volume: Volume) -> Result<u64, Refusal> {
        if volume == Volume::Memory {
            return Ok(self.memory);
        }
        let deadline = clock_now(0)
            .map_err(|_| Refusal::Launch)?
            .saturating_add(FILES_WAIT_NS);
        let mut files = ArdoiseFiles::new(FilesWireUntil {
            wire: FilesWire {
                buffer: self.messages,
                endpoint: self.files,
            },
            deadline,
        });
        match files.access() {
            Access::Open => Ok(self.files),
            Access::Locked => Err(Refusal::Locked),
            Access::Unknown => {
                say(
                    self.log,
                    b"shell not started: files service slow or failing",
                );
                Err(Refusal::Locked)
            }
        }
    }
}

impl Kernel for Basalte {
    fn launch(&mut self, base: u64, volume: Volume) -> Result<u64, Refusal> {
        let image = self.shell.ok_or(Refusal::NoShell)?;
        let files = self.files_of(volume)?;
        let tty = self.handle(base).ok_or(Refusal::Launch)?;
        let grants = [
            Grant {
                name: "tty",
                handle: tty,
                rights: u64::from(GIVEN.bits()),
            },
            Grant {
                name: "fs",
                handle: files,
                rights: u64::from((Rights::SEND | Rights::DUPLICATE).bits()),
            },
        ];
        let random = || hardware_random().unwrap_or_else(cycle_counter);
        let child = self.loader.spawn(&Command {
            image,
            quota: SHELL_PAGES,
            // Sous le bureau : une boucle sans fin du shell ne le fige pas.
            band: BAND_APPLICATIONS,
            end_notification: self.ended,
            end_bits: ENDED,
            grants: &grants,
            args: &[SHELL_ENTRY, "--norc", "--noprofile"],
            env: &[
                ("TERM", "xterm-256color"),
                ("PS1", "silex$ "),
                ("HOME", "/"),
                ("USER", "silex"),
            ],
            cwd: "/",
            random: [random(), random()],
        });
        // Le shell a sa copie ; un échec rend l'étiquette inutile.
        self.close(tty);
        match child {
            Ok(child) => {
                say(self.log, b"shell started");
                Ok(child.process)
            }
            Err(why) => {
                self.revoke(u64::MAX, base);
                say(self.log, b"FAILED shell not started:");
                say(self.log, why);
                Err(Refusal::Launch)
            }
        }
    }

    fn ended(&mut self, process: u64) -> bool {
        process_status(process).is_ok_and(|status| status.state & 0xFF == PROCESS_DEAD)
    }

    fn now(&self) -> u64 {
        now_ms()
    }

    fn gone(&mut self, process: u64) -> bool {
        // Le noyau tient en réserve à son compte le quota de chaque descendant
        // qui n'est pas démonté.
        self.ended(process) && process_quota(process).is_ok_and(|q| q.reserved == 0)
    }

    fn end(&mut self, process: u64) -> bool {
        if !self.gone(process) {
            // Déjà mort, ceux qu'il a créés et qui lui survivent.
            let killed = process_kill(process);
            // Le noyau démonte par pas, un à chaque cœur cédé ; mourant, un
            // processus n'exécute déjà plus rien.
            let start = now_ms();
            while !self.gone(process) {
                if killed.is_err() || now_ms().saturating_sub(start) >= DEATH_WAIT_MS {
                    say(
                        self.log,
                        if killed.is_err() {
                            b"FAILED shell not killed, the kernel refused; asked again".as_slice()
                        } else {
                            b"shell killed but not dead yet, asked again"
                        },
                    );
                    return false;
                }
                thread_yield();
            }
            say(self.log, b"shell killed and dead, its window was closed");
        } else {
            say(self.log, b"shell ended");
        }
        self.close(process);
        true
    }

    fn handle(&mut self, tag: u64) -> Option<u64> {
        handle_duplicate(
            self.endpoint,
            u64::from(GIVEN.bits()),
            tag,
            DUPLICATE_SET_TAG,
        )
        .ok()
    }

    fn notify(&mut self, note: u64, bits: u64) {
        let _ = notify(note, bits);
    }

    fn close(&mut self, handle: u64) {
        let _ = handle_close(handle);
    }

    fn revoke(&mut self, mask: u64, value: u64) {
        let _ = endpoint_revoke(self.endpoint, mask, value);
    }
}

/// L'entrée du shell, projetée en lecture ; `None` si l'image n'en a pas.
fn shell_entry(block: &StartBlock) -> Option<&'static [u8]> {
    let grant = block.entry(SHELL_ENTRY)?;
    let handle = u64::from(grant.handle?);
    let bytes = u64::from(grant.bytes);
    let pages = bytes.div_ceil(PAGE);
    // Le noyau projette au plus `MAX_MAP_PAGES` pages par appel.
    let mut done = 0;
    while done < pages {
        let count = (pages - done).min(MAX_MAP_PAGES);
        let at = SHELL_VA + done * PAGE;
        memory_map(u64::from(INIT_SELF), handle, at, done, count, ACCESS_READ).ok()?;
        done += count;
    }
    let bytes = usize::try_from(bytes).ok()?;
    // SAFETY: l'entrée vient d'être projetée en lecture à `SHELL_VA`, sur ses
    // pages entières, dont `bytes` octets sont les siens, pour la vie du
    // processus ; le noyau a scellé l'image, personne n'y écrit.
    Some(unsafe { core::slice::from_raw_parts(SHELL_VA as *const u8, bytes) })
}

#[unsafe(no_mangle)]
extern "C" fn basalte_main(word: u64) -> ! {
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
    let Some(endpoint) = block.handle(Cap::Receive).map(u64::from) else {
        say(log, b"no endpoint");
        process_exit(FAILED_BLOCK);
    };
    let ended = match notification_create() {
        Ok(ended) if notification_bind(ended, endpoint).is_ok() => ended,
        _ => {
            say(log, b"no notification");
            process_exit(FAILED_BLOCK);
        }
    };
    let shell = shell_entry(&block);
    say(
        log,
        if shell.is_some() {
            b"shell nacre in the boot image"
        } else {
            b"no shell in the boot image, terminals show the journal"
        },
    );
    let endpoint_of = |index: u8| block.handle(Cap::Endpoint(index)).map_or(0, u64::from);
    let mut kernel = Basalte {
        log,
        endpoint,
        messages: buffer,
        files: endpoint_of(service("fs")),
        memory: endpoint_of(service("memoire")),
        shell,
        ended,
        // SAFETY: la plage d'un gibioctet à `SCRATCH_VA` n'est projetée par
        // rien d'autre (binaire, pile et tas sont ailleurs, l'entrée du
        // shell à `SHELL_VA`), et ce chargeur est le seul du processus.
        loader: unsafe { Loader::new(SCRATCH_VA) },
    };
    // Relancé, il ne redonne pas les numéros de fenêtre d'avant.
    #[allow(clippy::cast_possible_truncation)]
    let mut terminals = Terminals::numbered_from(now_ms() as u32);
    let mut out = Vec::with_capacity(FRAME);
    loop {
        let deadline = terminals
            .deadline()
            .map_or(u64::MAX, |ms| ms.saturating_mul(NS_PER_MS));
        let asked = receive_with_handle(buffer, endpoint, deadline);
        if let Some((mut asked, note)) = asked {
            let given = terminals.serve(
                &mut kernel,
                asked.caller,
                asked.label,
                &asked.bytes,
                note,
                now_ms(),
                &mut out,
            );
            match given {
                Some(given) => {
                    let sent = reply_with_handle(buffer, asked.label, &out, given.handle, GIVEN);
                    terminals.replied(&mut kernel, given, sent);
                }
                None => {
                    if !reply_bytes(buffer, asked.label, &out) {
                        terminals.undelivered(&mut kernel, asked.caller, &out, now_ms());
                    }
                }
            }
            // Une ligne tapée peut être une phrase secrète.
            buffer.wipe();
            gres_wipe::wipe(&mut out);
            gres_wipe::wipe(&mut asked.bytes);
        }
        terminals.tick(&mut kernel, now_ms());
    }
}
