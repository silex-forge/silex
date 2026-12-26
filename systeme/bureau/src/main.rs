//! Le premier bureau de Silex : le bureau de Jaspe (`jaspe-bureau`) dessiné
//! dans le tampon d'écran reçu de Basalte, clavier et souris lus auprès des
//! pilotes de Quartz — PS/2 (`quartz-ps2d`) et USB (`quartz-xhcid`), un
//! processus chacun — par le protocole des entrées (`quartz_wire::input`).
//!
//! Le manifeste ne confie à ce processus que le tampon d'écran, son
//! journal et des points d'appel : les deux pilotes d'entrées, les deux
//! services de fichiers d'Ardoise (`ardoised` sur la partition d'essai, et
//! en mémoire), le pilote de la carte graphique, l'inventaire de Quartz
//! (« Matériel »), `reglagesd` (Réglages), `reseau` (son panneau Réseau) et
//! `arret`, `rendud`, et deux lectures du noyau, à lui seul : les statistiques du
//! système (`stats`, pour « Moniteur ») et la relecture du journal
//! (`log-read`, pour « Terminal »). Chaque poignée est lue par sa capacité ([`Handles`]), jamais
//! par son rang. Aucun port, aucune ligne d'interruption, aucun
//! périphérique. Le tampon d'écran
//! hérité du micrologiciel est tenu par le compositeur lui-même (décision
//! du 2026-12-13 : un processus relais n'ajouterait aucune isolation).
//!
//! Une carte graphique (pilote virtio-gpu de Quartz, `quartz_wire::gpu`)
//! prend le relais dès qu'elle répond (`carte`, conduite par
//! `jaspe_gpu::Output` dans la session de Jaspe) : le bureau, toujours
//! composé sur processeur et opaque, est recopié dans l'image qu'elle
//! prête, seules les zones changées sont présentées, le curseur est
//! matériel ; à une autre définition ou un pilote relancé, tout est
//! recomposé ; quand elle se tait, le bureau revient au tampon du
//! micrologiciel et la reprend quand elle répond de nouveau.
//!
//! Avec une carte qui sait dessiner (Venus, sous QEMU) et le réglage allumé,
//! Jaspe confie des copies de ses couches à Opale (`moteur`,
//! `silex_pilotes::rendu`), dont `rendud` garde le processus ; le bureau reste
//! seul maître de l'écran et revient au processeur au moindre doute.
//!
//! Ses lignes d'état passent par le journal de service de Basalte
//! (capacité `log`) : elles s'écrivent aussi sous un noyau livré. Le bouton
//! d'arrêt du panneau éteint la machine par le service `arret`, qui fait
//! d'abord éteindre la carte Wi-Fi (`silex_pilotes::arret`).
//!
//! Le bureau s'affiche toujours. Chaque pilote dit ce qu'il a trouvé
//! (protocole des entrées, version 2) ; le bureau annonce l'ensemble à
//! Jaspe — un clavier est là dès qu'un pilote en a un —, et sans clavier
//! ni souris un bandeau le dit sur les dernières lignes de l'écran
//! (`silex_pilotes::notice`). Un pilote qui ne répond pas ne compte plus ;
//! relancé, il est retrouvé seul : le bureau lit au moins toutes les
//! 200 ms.
#![no_std]
#![no_main]

extern crate alloc;

mod carte;
mod cles;
#[cfg(feature = "essai-compte")]
mod compte;
mod coquilles;
mod fils;
mod moteur;

use alloc::boxed::Box;
use alloc::collections::VecDeque;
use alloc::format;
use alloc::rc::Rc;
use alloc::string::String;
use alloc::vec::Vec;
use core::cell::{Cell, RefCell};
use core::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use basalte_abi::{BUFFER_HANDLES, BUFFER_RIGHTS};
use basalte_manifest::start::{START_BYTES, StartBlock, start_block_address};
use basalte_manifest::{Cap, StartWord};
use basalte_sys::heap::{ProcessHeap, heap_words};
use basalte_sys::{
    ACCESS_READ, ACCESS_WRITE, Error, INIT_SELF, LOG_LINE_MAX, MAX_MAP_PAGES, Rights, call,
    call_until, clock_now, debug_write, handle_close, handle_duplicate, handle_info, log_read,
    log_write, memory_map, message_info, notification_create, process_exit, stats_read, wait,
};
use carte::GpuCard;
use coquilles::SHELLS;
use jaspe_bureau::terminal::{Journal as _, JournalSession, TermSession};
use jaspe_bureau::{
    ABOUT, DeviceEvent, Files, Inventory, Keys, Layout, Look, MetricsSource, Platform, Request,
    Sample, Screen, Section, Services, Setup, Time, scale_for,
};
use jaspe_desktop::EngineNews;
use jaspe_geom::{Rect, Size};
use jaspe_gpu::Card;
use jaspe_gpu::engine::Engine;
use jaspe_raster::Pixels;
use jaspe_reglages::Settings;
use quartz_fb::Geometry;
use quartz_wire::Words;
use quartz_wire::input::{Client, Event, Link, Presence};
use silex_messages::{Buffer, BytesWire, BytesWireWithin, FilesWire, FilesWireWithin};
use silex_pilotes::arret;
use silex_pilotes::files::{ArdoiseFiles, Probe, VolumeCase, patience};
use silex_pilotes::input::{Found, Translator};
use silex_pilotes::inventory::{Inputs, MachineInventory, ScreenFacts, Shown};
use silex_pilotes::journal::{self, Chunk, KernelJournal, LogRead};
use silex_pilotes::keys::{Doubt, Heard, Locks, Paced, STATE_WAIT_NS, refine};
use silex_pilotes::manifeste::service;
use silex_pilotes::mesures::{self, KernelMetrics, PAGE_BYTES, Stats};
use silex_pilotes::notice;
use silex_pilotes::octets::{Bytes, REGLAGES_LABEL, RESEAU_LABEL, Unanswered};
use silex_pilotes::relay;
use silex_pilotes::rendu::Remote;
use silex_pilotes::reseau::{Band, Downgrades, STATE_LABEL, State, Watch};
use silex_pilotes::screen::{Area, Scanout, fill, geometry, present_band, present_in};
use silex_pilotes::settings::{Ask, LockNotice, LockTold, about_lines};
use silex_pilotes::shell::{self, Fallback, Session, Stuck};

/// Borne du tas : le tas de processus de Basalte grandit à la demande
/// jusque-là, débité du quota du manifeste (à garder en accord).
const HEAP_BYTES: usize = 232 << 20;

#[global_allocator]
static HEAP: ProcessHeap<{ heap_words(HEAP_BYTES) }> = ProcessHeap::new();
/// Nombre de pilotes d'entrées.
const SOURCES: usize = 2;

/// Image d'essai : ce que le bureau attend après chaque objet qu'il copie (ns).
#[cfg(feature = "essai-compte")]
const COPY_PAUSE_NS: u64 = 100_000_000;

/// Marque d'une image d'essai, lisible dans le binaire et dite au journal :
/// jamais dans l'image d'une clé.
#[cfg(feature = "essai-plein")]
#[used]
static TEST_BUILD: [u8; 36] = *b"SILEX-TEST-BUILD: bureau essai-plein";
/// Délai de sûreté laissé aux pilotes, au démarrage, pour dire ce qu'ils
/// ont trouvé : l'attente cesse dès qu'un pilote a quelque chose ou que
/// tous ont parlé (le pilote USB ne parle qu'après sa première passe) ; ce
/// délai ne s'écoule en entier que si un pilote reste muet.
const SETTLE_NS: u64 = 8_000 * NS_PER_MS;
/// Pas de cette attente.
const SETTLE_STEP_NS: u64 = 100 * NS_PER_MS;

/// Adresse où le tampon d'écran est projeté.
const SCREEN_VA: u64 = 344 << 30;
/// Nanosecondes par milliseconde.
const NS_PER_MS: u64 = 1_000_000;
/// Plus longue attente sans lire le pilote : relancé, il ne connaît plus
/// son abonné et ne le réveille pas.
const POLL_NS: u64 = 200 * NS_PER_MS;
/// Ce que le bureau attend le service de fichiers au démarrage, avant d'être
/// servi : le service monte ou formate d'abord son volume. Ensuite,
/// [`patience`].
const FILES_START_NS: u64 = 30_000 * NS_PER_MS;
/// Ce qu'il attend `reglagesd` et `reseau`, au plus.
const SERVICE_WAIT_NS: u64 = 10_000 * NS_PER_MS;
/// Les mêmes attentes pendant une opération de clés : le service de fichiers
/// ne répond à personne d'autre d'ici à sa fin, et ceux qui l'attendent non
/// plus. Le bureau reste servi, l'application dit que rien ne répond.
const WORKING_WAIT_NS: u64 = 50 * NS_PER_MS;
/// Après un tel silence, le temps sans réessayer.
const WORKING_REST_NS: u64 = 500 * NS_PER_MS;
/// Ce que l'arrêt attend la dernière validation du volume, au plus.
const KEEPER_WAIT_NS: u64 = 10_000 * NS_PER_MS;
/// Tous les combien une fenêtre de « Terminal » qui attend redemande son
/// shell.
const SHELL_AGAIN_NS: u64 = 500 * NS_PER_MS;
/// Tous les combien l'état de `reseau` est relu.
const NETWORK_STATE_NS: u64 = 1_000 * NS_PER_MS;
/// Ce que la boucle du bureau attend cette réponse, au plus : moins d'une
/// image. `reseau` attend presque toujours une demande et répond aussitôt ;
/// manquée, la question est reposée au tour suivant de ce rythme.
const NETWORK_POLL_NS: u64 = 5 * NS_PER_MS;
/// La même attente après un refus que l'utilisateur vient de recevoir.
const NETWORK_WAIT_NS: u64 = 250 * NS_PER_MS;
/// Lectures de l'état des clés au démarrage quand il est illisible, et
/// la pause entre deux (relecture de Silex 0.45.0).
const KEY_STATE_TRIES: u32 = 3;
/// Pause entre deux lectures de l'état des clés.
const KEY_STATE_PAUSE_NS: u64 = 200 * NS_PER_MS;
/// Pas de l'attente d'une lecture neuve de cet état, au démarrage.
const FRESH_STEP_NS: u64 = 5 * NS_PER_MS;
/// Image d'essai : le fichier du volume qui rend l'état des clés illisible
/// au démarrage.
#[cfg(feature = "essai-plein")]
const UNREADABLE_MARK: &str = ".essai-cles-illisibles";
/// Lectures de l'état qui échouent alors : les trois du démarrage, puis
/// vingt secondes de celles du bureau, qui relit l'état quatre fois par
/// seconde (Jaspe 0.73.0).
#[cfg(feature = "essai-plein")]
const UNREADABLE_READS: u32 = KEY_STATE_TRIES + 80;
/// Événements pris au pilote par tour : un pilote bavard ne retient pas
/// le bureau.
const PUMP_MAX: u32 = 1024;

/// Codes de sortie, un par cause.
const FAILED_BLOCK: u64 = 0xB0_0002;
const FAILED_NOTIFICATION: u64 = 0xB0_0008;
const FAILED_NO_SCREEN: u64 = 0xB0_0004;
const FAILED_GEOMETRY: u64 = 0xB0_0005;
const FAILED_MAP: u64 = 0xB0_0006;
const FAILED_STOPPED: u64 = 0xB0_0007;
const FAILED_KEYS: u64 = 0xB0_000A;
const FAILED_DESKTOP: u64 = 0xB0_0001;

/// Poignée du journal de service (capacité `log`) ; 0 tant qu'elle n'est
/// pas lue du bloc de départ, ou si le manifeste ne la donne pas.
static LOG: AtomicU64 = AtomicU64::new(0);

/// Écrit la ligne `bureau: <text>` au journal du noyau. Par la capacité
/// `log`, dans tout noyau ; sans elle, par l'appel de développement, que
/// seul un noyau de débogage accepte. Un refus est ignoré.
fn say(text: &[u8]) {
    match LOG.load(Ordering::Relaxed) {
        0 => {
            let _ = debug_write(b"bureau: ");
            let _ = debug_write(text);
            let _ = debug_write(b"\n");
        }
        log => {
            let _ = log_write(log, text);
        }
    }
}

/// Écrit une ligne faite de `parts` mis bout à bout (une ligne du journal
/// par appel : elle se compose avant).
fn say_parts(parts: &[&[u8]]) {
    let mut line = [0u8; LOG_LINE_MAX as usize];
    let mut len = 0;
    for byte in parts.iter().copied().flatten() {
        if let Some(slot) = line.get_mut(len) {
            *slot = *byte;
            len += 1;
        }
    }
    say(line.get(..len).unwrap_or_default());
}

fn fail(why: &[u8], code: u64) -> ! {
    say_parts(&[b"FAILED ", why]);
    process_exit(code)
}

/// Un lien du bureau vers un service de fichiers, et ce qu'il attend.
type FilesLink = FilesWireWithin<fn([u64; 4], &[u8]) -> u64>;

/// Le bureau est servi : plus rien n'y attend aussi longtemps qu'au démarrage.
static SERVED: AtomicBool = AtomicBool::new(false);

/// Ce que le prochain appel au service de fichiers attend.
fn files_wait(words: [u64; 4], data: &[u8]) -> u64 {
    if cles::working() {
        WORKING_WAIT_NS
    } else if SERVED.load(Ordering::Relaxed) {
        patience(words, data)
    } else {
        FILES_START_NS
    }
}

/// Ce que le prochain appel à `reglagesd` ou à `reseau` attend, et le repos
/// après un silence.
fn service_wait() -> (u64, u64) {
    if cles::working() {
        (WORKING_WAIT_NS, WORKING_REST_NS)
    } else {
        (SERVICE_WAIT_NS, 0)
    }
}

/// Les poignées du bureau, chacune lue dans le bloc de départ par sa
/// capacité, jamais par son rang ; 0 pour une capacité que le manifeste
/// ne donne pas : l'appel est refusé et le service se dit absent.
#[derive(Clone, Copy)]
struct Handles {
    /// Le tampon d'écran hérité du micrologiciel (`framebuffer`).
    framebuffer: u64,
    /// Les pilotes d'entrées : nom au journal, point d'appel, bit levé dans
    /// la notification du bureau.
    inputs: [(&'static [u8], u64, u64); SOURCES],
    /// Le service de fichiers d'Ardoise sur la partition d'essai.
    files: u64,
    /// Le service de fichiers en mémoire, pris si le premier ne répond pas.
    memory: u64,
    /// Le pilote de la carte graphique.
    gpu: u64,
    /// L'inventaire de Quartz (« Matériel »).
    inventory: u64,
    /// Le magasin des réglages.
    reglages: u64,
    /// Le gestionnaire de réseau (panneau Réseau).
    reseau: u64,
    /// L'arrêt de la machine.
    arret: u64,
    /// Les disques et le micrologiciel décrits (« Matériel »).
    materiel: u64,
    /// Le shell des fenêtres de « Terminal ».
    terminal: u64,
    /// Le gardien du moteur de rendu (`rendud`).
    rendu: u64,
    /// Les statistiques du système (`stats`, Basalte 0.32.0), pour
    /// « Moniteur ».
    stats: u64,
    /// La relecture du journal du noyau (`log-read`, Basalte 0.31.0), pour
    /// « Terminal ».
    log_read: u64,
}

impl Handles {
    fn read(block: &StartBlock) -> Self {
        let cap = |cap: Cap| block.handle(cap).map_or(0, u64::from);
        let endpoint = |index: u8| cap(Cap::Endpoint(index));
        Self {
            framebuffer: cap(Cap::Framebuffer),
            inputs: [
                (b"ps2", endpoint(service("ps2")), 1),
                (b"usb", endpoint(service("xhci")), 2),
            ],
            files: endpoint(service("fs")),
            memory: endpoint(service("memoire")),
            gpu: endpoint(service("gpu")),
            inventory: endpoint(service("inventory")),
            reglages: endpoint(service("reglages")),
            reseau: endpoint(service("reseau")),
            arret: endpoint(service("arret")),
            materiel: endpoint(service("materiel")),
            terminal: endpoint(service("terminal")),
            rendu: endpoint(service("rendu")),
            stats: cap(Cap::Stats),
            log_read: cap(Cap::LogRead),
        }
    }
}

/// Ce que l'ouverture de « Matériel » attend chacun de ses trois services,
/// au plus (ns) : un service bloqué ne gèle pas le bureau. `materiel`
/// attend lui-même le relais du disque une seconde.
const HARDWARE_WAIT_NS: u64 = 2_000 * NS_PER_MS;

/// La fin des trois attentes d'une lecture de « Matériel », l'une après
/// l'autre : ce qu'un service n'a pas pris reste au suivant.
#[derive(Clone)]
struct HardwareClock(Rc<Cell<u64>>);

impl HardwareClock {
    /// Une lecture commence. Sans horloge, aucune attente.
    fn start(&self) {
        self.0.set(clock_now(0).unwrap_or(0));
    }

    /// L'échéance du service de ce rang (1, 2 ou 3).
    fn deadline(&self, rank: u64) -> u64 {
        self.0
            .get()
            .saturating_add(rank.saturating_mul(HARDWARE_WAIT_NS))
    }
}

/// Le point d'appel vers un service d'inventaire de Quartz (modèle :
/// `quartz_rt::InventoryLink`), à échéance.
struct InventoryWire {
    endpoint: u64,
    /// Page du tampon de messages du fil (échéance de `call_until`).
    messages: u64,
    clock: HardwareClock,
    rank: u64,
}

impl quartz_wire::inventory::Link for InventoryWire {
    type Error = Error;

    fn call(&mut self, label: u32, words: Words) -> Result<Words, Error> {
        let info = message_info(0, 0, label, false);
        let deadline = self.clock.deadline(self.rank);
        // SAFETY: page du tampon de messages de ce seul fil, projetée en
        // lecture et écriture par `init` pour la vie du processus.
        unsafe { call_until(self.messages, self.endpoint, info, words, deadline) }
            .map(|reply| reply.words)
    }
}

/// L'état de `reseau`, attendu `wait` nanosecondes au plus.
fn network_state(mut wire: BytesWire, wait: u64) -> Option<State> {
    let deadline = clock_now(0).ok()?.saturating_add(wait);
    let mut reply = Vec::new();
    wire.exchange_until(STATE_LABEL, &[], &mut reply, deadline)
        .ok()?;
    State::decode(&reply)
}

/// Le point d'appel vers `materiel`, à échéance.
struct HardwareWire {
    wire: BytesWire,
    clock: HardwareClock,
}

impl silex_pilotes::octets::Wire for HardwareWire {
    fn exchange(
        &mut self,
        label: u32,
        request: &[u8],
        reply: &mut Vec<u8>,
    ) -> Result<(), Unanswered> {
        let deadline = self.clock.deadline(3);
        self.wire.exchange_until(label, request, reply, deadline)
    }
}

/// L'inventaire de « Matériel », dont chaque lecture dit au journal
/// combien de lignes les disques, l'USB et le micrologiciel ont rendues.
struct CountedInventory {
    inner: MachineInventory<InventoryWire, HardwareWire>,
    clock: HardwareClock,
}

impl Inventory for CountedInventory {
    fn read(&mut self, line: &mut dyn FnMut(Section, &str, &str)) {
        let mut shown = Shown::default();
        self.clock.start();
        self.inner.read(&mut |section, label, value| {
            shown.count(section, value);
            line(section, label, value);
        });
        say(shown.line().as_bytes());
    }
}

/// Le point d'appel vers un pilote d'entrées : les deux appels au noyau
/// du protocole (modèle : `quartz_rt::InputLink`).
struct Wire {
    /// Notification du bureau, que le pilote lève.
    notification: u64,
    /// Page du tampon de messages du fil.
    messages: u64,
    /// Point d'appel du pilote.
    endpoint: u64,
}

impl Wire {
    /// Écrit `bytes` à l'octet `at` du tampon de messages.
    fn write(&mut self, at: u64, bytes: &[u8]) {
        for (offset, byte) in (at..).zip(bytes) {
            // SAFETY: `at` et la longueur sont des constantes de l'ABI,
            // dans la page du tampon de messages qu'`init` a projetée en
            // lecture et écriture pour la vie du processus à l'adresse du
            // mot de départ ; ce seul fil y écrit, hors de tout appel.
            unsafe { ((self.messages + offset) as *mut u8).write_volatile(*byte) };
        }
    }
}

impl Link for Wire {
    type Error = Error;

    fn call(&mut self, label: u32, words: Words) -> Result<Words, Error> {
        call(self.endpoint, message_info(0, 0, label, false), words).map(|reply| reply.words)
    }

    fn call_with_notification(&mut self, label: u32, words: Words) -> Result<Words, Error> {
        // Un double part avec le message ; le bureau garde sa notification.
        let rights = u64::from(Rights::SEND.union(Rights::TRANSFER).bits());
        let double = handle_duplicate(self.notification, rights, 0, 0)?;
        // Une poignée qui ne tient pas dans 32 bits n'existe pas : 0 est
        // refusé par le noyau.
        let handle = u32::try_from(double).unwrap_or(0);
        self.write(BUFFER_HANDLES, &handle.to_le_bytes());
        self.write(BUFFER_RIGHTS, &Rights::SEND.bits().to_le_bytes());
        let reply = call(self.endpoint, message_info(0, 1, label, false), words);
        if reply.is_err() {
            // Tout ou rien : le double n'est pas parti.
            let _ = handle_close(double);
        }
        reply.map(|reply| reply.words)
    }
}

/// Le tampon d'écran projeté à [`SCREEN_VA`].
struct Display {
    geometry: Geometry,
    /// Mots de 32 bits projetés.
    words: usize,
    /// Part de l'écran laissée au bureau : les lignes sous elle portent
    /// le bandeau quand il y en a un.
    area: Area,
    /// Une zone au moins a été présentée.
    shown: bool,
}

/// Plus grande image que le bureau tient (largeur, hauteur) : l'image de
/// l'écran et celle d'une fenêtre agrandie sont chacune une allocation de
/// quatre octets par point, à tenir dans [`HEAP_BYTES`]. Un écran plus
/// grand garde le bureau au milieu.
const MAX_DESKTOP: (u32, u32) = (3840, 2160);

/// Fond posé avant la première image du bureau, `0xAARRGGBB`.
const BACKDROP: u32 = 0xFF16_181D;

impl Display {
    /// Couvre tout l'écran du fond d'attente.
    fn clear(&mut self) {
        let geometry = self.geometry;
        fill(BACKDROP, &geometry, self);
    }

    /// Pose le bandeau `text` sur les dernières lignes de l'écran, que le
    /// bureau n'écrit plus. Un écran trop petit n'a pas de bandeau.
    fn notice(&mut self, text: &str) {
        let geometry = self.geometry;
        let rows = notice::rows_above(geometry.height());
        if rows == geometry.height() {
            return;
        }
        let Some(px) = notice::render(geometry.width(), text) else {
            return;
        };
        let width = geometry.width();
        if let Ok(band) = Pixels::new(&px, width, notice::HEIGHT, width as usize) {
            self.area.height = self.area.height.min(rows.saturating_sub(self.area.top));
            present_band(&band, &geometry, self);
        }
    }

    /// Fixe la part de l'écran donnée au bureau : tout l'écran, moins le
    /// bandeau s'il y en a un (`banded`), dans la limite de
    /// [`MAX_DESKTOP`]. Vrai si le bureau est réduit par cette limite.
    fn settle(&mut self, banded: bool) -> bool {
        let (width, height) = (self.geometry.width(), self.geometry.height());
        let rows = if banded {
            notice::rows_above(height)
        } else {
            height
        };
        self.area = Area::centered(width, rows, MAX_DESKTOP);
        self.area.width < width || self.area.height < rows
    }
}

impl Scanout for Display {
    fn write(&mut self, first: usize, words: &[u32]) {
        let Some(end) = first.checked_add(words.len()) else {
            return;
        };
        if end > self.words {
            return;
        }
        for (i, word) in words.iter().enumerate() {
            // SAFETY: `first + i < self.words`, mots projetés en lecture et
            // écriture à `SCREEN_VA` par `map_screen`, alignés sur 4
            // octets ; mémoire de périphérique : écriture volatile.
            unsafe { (SCREEN_VA as *mut u32).add(first + i).write_volatile(*word) };
        }
    }
}

impl Screen for Display {
    fn size(&self) -> Size {
        Size::new(self.area.width, self.area.height)
    }

    fn present(&mut self, frame: &Pixels<'_>, rect: Rect) {
        let geometry = self.geometry;
        let area = self.area;
        present_in(frame, rect, &geometry, &area, self);
        if !self.shown {
            self.shown = true;
            say(b"first frame");
        }
    }
}

/// Vérifie la géométrie annoncée contre l'objet reçu et projette tout le
/// tampon.
fn map_screen(block: &StartBlock, framebuffer: u64) -> Display {
    let Some(g) = block.framebuffer else {
        fail(b"no screen", FAILED_NO_SCREEN);
    };
    let info = handle_info(framebuffer, 0).unwrap_or_else(|_| fail(b"screen", FAILED_GEOMETRY));
    let geometry = geometry(g.width, g.height, g.stride, g.format, info.bytes)
        .unwrap_or_else(|_| fail(b"screen geometry", FAILED_GEOMETRY));
    let bytes = u64::from(geometry.bytes());
    let pages = bytes.div_ceil(4096);
    let mut done = 0;
    while done < pages {
        let n = (pages - done).min(MAX_MAP_PAGES);
        if memory_map(
            u64::from(INIT_SELF),
            framebuffer,
            SCREEN_VA + done * 4096,
            done,
            n,
            ACCESS_READ | ACCESS_WRITE,
        )
        .is_err()
        {
            fail(b"screen mapping", FAILED_MAP);
        }
        done += n;
    }
    Display {
        geometry,
        words: (bytes / 4) as usize,
        area: Area::centered(geometry.width(), geometry.height(), MAX_DESKTOP),
        shown: false,
    }
}
/// Un pilote d'entrées : son point d'appel, son client du protocole et son
/// traducteur (les boutons tenus sont ceux de sa souris).
struct Source {
    /// Nom du pilote dans le journal.
    name: &'static [u8],
    wire: Wire,
    client: Client,
    translator: Translator,
    /// Le pilote a répondu à la dernière lecture.
    answering: bool,
}

/// Ce que le bureau de Jaspe attend du système.
struct Desk {
    display: Display,
    /// Les pilotes d'entrées, dans l'ordre des capacités du manifeste.
    sources: [Source; SOURCES],
    /// Ce qu'ils disent avoir trouvé, combiné.
    found: Found<SOURCES>,
    /// Ce que chacun dit, pour l'inventaire de « Matériel ».
    inputs: Rc<Cell<Inputs>>,
    events: VecDeque<DeviceEvent>,
    /// Un bandeau a été posé : les dernières lignes ne sont plus au bureau.
    noticed: bool,
    /// Le délai laissé aux pilotes au démarrage est passé.
    started: bool,
    /// Notification du bureau, que les pilotes lèvent.
    notification: u64,
    /// Le service de fichiers de la partition d'essai, s'il est celui du
    /// bureau : l'arrêt lui fait valider ce qu'il tient avant d'éteindre.
    keeper: Option<ArdoiseFiles<FilesLink>>,
    /// La carte graphique : le bureau y compose quand elle répond.
    gpu: GpuCard,
    /// Le moteur de rendu, s'il y en a un.
    engine: Remote<moteur::Kernel>,
    /// Point d'appel du service d'arrêt.
    arret: u64,
    /// Page du tampon de messages du fil (échéance de `call_until`).
    messages: u64,
    /// Le bandeau « état des clés illisible » est à l'écran.
    unread_band: bool,
    /// Une lecture de l'état des clés a réussi depuis le démarrage
    /// (`silex_pilotes::keys::Heard`).
    keys_read: Rc<Cell<bool>>,
    /// Ce que le bureau a appris du réseau (`silex_pilotes::reseau`).
    network: Rc<Watch>,
    /// Le dernier bandeau du réseau écrit au journal.
    network_said: Option<Band>,
    /// Le bandeau des clés ou du réseau qui est à l'écran.
    told_band: Option<String>,
    /// Le journal dit qu'un shell ne meurt pas.
    stuck_said: Option<Stuck>,
    /// Quand relire l'état de `reseau` (ns).
    network_next: u64,
    /// Le point d'appel de `reseau`.
    reseau: BytesWire,
    /// Le volume a été lu fermé depuis le dernier avis à `reglagesd`
    /// (`silex_pilotes::keys::Locks`).
    locked_now: Rc<Cell<bool>>,
    /// L'avis de verrouillage à `reglagesd`, retenté tant qu'il n'a pas
    /// abouti.
    lock_notice: LockNotice,
    /// Le magasin des réglages, partagé avec Jaspe.
    settings: Option<Rc<RefCell<dyn Settings>>>,
}

impl Desk {
    /// Après « Verrouiller maintenant » : `reglagesd` est prié de relire,
    /// ce qui, le volume fermé, lui fait oublier ce qu'il en a lu
    /// (`silex_pilotes::settings::forget_when_closed`) jusqu'à la relecture
    /// qui suit le déverrouillage.
    fn forget_on_lock(&mut self) {
        let settings = self.settings.as_ref();
        let told = self.lock_notice.turn(&self.locked_now, || match settings {
            None => Ask::NoService,
            Some(s) => match s.try_borrow_mut() {
                Err(_) => Ask::Busy,
                Ok(mut s) => {
                    if s.reload().is_ok() {
                        Ask::Forgotten
                    } else {
                        Ask::NoAnswer
                    }
                }
            },
        });
        let Some(told) = told else {
            return;
        };
        say(match told {
            LockTold::Forgotten => {
                b"keys: lock noted, reglagesd asked to forget the volume".as_slice()
            }
            LockTold::GaveUp => b"keys: lock noted, reglagesd did not answer",
            LockTold::NoService => b"keys: lock noted, no settings service to tell",
        });
    }

    /// Retire le bandeau « état des clés illisible » dès qu'une lecture de
    /// l'état réussit (le bureau la refait quatre fois par seconde) : la part de
    /// l'écran revient au bureau, que Jaspe redessine en entier.
    fn lift_unread_band(&mut self) {
        if self.unread_band && self.keys_read.get() {
            self.unread_band = false;
            self.told_band = None;
            self.display.settle(false);
            say(b"keys: state read again, band lifted");
        }
    }

    /// Relit de temps en temps où en est `reseau`, sans figer le bureau :
    /// sans réponse en [`NETWORK_POLL_NS`] (pas de carte : le service a
    /// fini), ce qui est su reste, et il est rappelé plus tard.
    fn follow_network(&mut self) {
        let now = clock_now(0).unwrap_or(0);
        if now < self.network_next {
            return;
        }
        self.network_next = now.saturating_add(NETWORK_STATE_NS);
        if let Some(state) = network_state(self.reseau, NETWORK_POLL_NS) {
            self.network.learn(state);
        }
    }

    /// Dit par un bandeau ce que le panneau Réseau ne sait pas dire
    /// ([`Watch`]) : réseau refusé ou coupé parce qu'il est moins protégé
    /// que le réseau retenu, réseaux retenus pas encore connus. « Aucune
    /// entrée » et « état des clés illisible » gardent leur place : seul le
    /// journal le dit alors, et le bandeau vient quand ils sont partis. Ce
    /// qu'une opération de clés a laissé en suspens passe avant le réseau.
    fn tell_bands(&mut self) {
        let band = self.network.band();
        if band != self.network_said {
            self.network_said = band;
            if let Some(band) = band {
                say(band.line().as_bytes());
            }
        }
        let stuck = SHELLS.stuck(clock_now(0).unwrap_or(0));
        if stuck != self.stuck_said {
            match stuck {
                Some(Stuck::Volume) => say(b"keys: volume held closed, a shell is not known dead"),
                Some(Stuck::Window) => {
                    say(
                        b"terminal: a closed window's shell is not known dead, no other is started",
                    );
                }
                None => {}
            }
        }
        self.stuck_said = stuck;
        let held = self.unread_band || (self.started && self.found.all() == Presence::NONE);
        let keys = match stuck {
            Some(Stuck::Volume) => Some(notice::SHELL_ALIVE),
            Some(Stuck::Window) => Some(notice::SHELL_LEFT),
            None => relay::doubt(&&cles::BOARD).map(Doubt::text),
        };
        let band = keys.or_else(|| band.map(Band::text));
        // Une fois les shells morts, le bandeau qu'il cachait revient.
        let band = match band {
            _ if stuck.is_some() || !held => band.map(String::from),
            _ if !matches!(
                self.told_band.as_deref(),
                Some(notice::SHELL_ALIVE | notice::SHELL_LEFT)
            ) =>
            {
                return;
            }
            _ if self.unread_band => VolumeCase::KeysUnread.band(),
            _ => Some(String::from(notice::NO_INPUT)),
        };
        if band == self.told_band {
            return;
        }
        match &band {
            Some(text) => self.display.notice(text),
            None => {
                self.display.settle(false);
            }
        }
        self.told_band = band;
    }

    /// Prend à chaque pilote les événements qu'il a, [`PUMP_MAX`] au plus.
    fn pump(&mut self) {
        for rank in 0..SOURCES {
            self.pump_source(rank);
        }
    }

    fn pump_source(&mut self, rank: usize) {
        for _ in 0..PUMP_MAX {
            let Some(source) = self.sources.get_mut(rank) else {
                return;
            };
            match source.client.next(&mut source.wire) {
                Ok(Some(event)) => {
                    source.answer();
                    let events = &mut self.events;
                    source
                        .translator
                        .translate(event, &mut |e| events.push_back(e));
                    if let Event::Present(found) = event {
                        say_parts(&[source.name, b" driver: ", presence_text(found)]);
                        self.said(rank, Some(found));
                    }
                }
                Ok(None) => return source.answer(),
                Err(_) => {
                    // Le pilote ne répond pas : ce qu'il tenait est relâché,
                    // ce qu'il avait trouvé ne compte plus.
                    if source.answering {
                        source.answering = false;
                        say_parts(&[source.name, b" driver silent"]);
                        let events = &mut self.events;
                        source.translator.lost(&mut |e| events.push_back(e));
                    }
                    return self.said(rank, None);
                }
            }
        }
    }

    /// Note ce que dit le pilote `rank`. Si l'ensemble change : il est
    /// écrit au journal et annoncé au bureau ; sans clavier ni souris un
    /// bandeau le dit, et un autre quand l'un des deux revient.
    fn said(&mut self, rank: usize, said: Option<Presence>) {
        let mut inputs = self.inputs.get();
        if let Some(slot) = inputs.get_mut(rank) {
            *slot = said;
        }
        self.inputs.set(inputs);
        let Some(all) = self.found.set(rank, said) else {
            return;
        };
        say(presence_text(all));
        self.events.extend(Found::<SOURCES>::events(all));
        // Au démarrage, « rien » n'est dit qu'une fois le délai des pilotes
        // passé (`SETTLE_NS`) : pas de bandeau pour un pilote plus lent.
        if !self.started {
            return;
        }
        if all == Presence::NONE {
            self.noticed = true;
            self.unread_band = false;
            self.told_band = None;
            self.display.notice(notice::NO_INPUT);
        } else if self.noticed {
            self.told_band = None;
            self.display.notice(notice::BACK);
        }
    }
}

impl Source {
    fn new(name: &'static [u8], endpoint: u64, bit: u64, notification: u64, messages: u64) -> Self {
        Self {
            name,
            wire: Wire {
                notification,
                messages,
                endpoint,
            },
            client: Client::new(bit),
            translator: Translator::new(),
            answering: true,
        }
    }

    /// Le pilote répond ; s'il était muet, le journal le dit.
    fn answer(&mut self) {
        if !self.answering {
            self.answering = true;
            say_parts(&[self.name, b" driver answering"]);
        }
    }
}

/// Ce qu'un pilote, ou l'ensemble, a trouvé, pour le journal.
const fn presence_text(found: Presence) -> &'static [u8] {
    match (found.keyboard, found.pointer) {
        (true, true) => b"keyboard and pointer present",
        (true, false) => b"keyboard present, no pointer",
        (false, true) => b"pointer present, no keyboard",
        (false, false) => b"no keyboard, no pointer",
    }
}

impl Platform for Desk {
    fn next_event(&mut self) -> Option<DeviceEvent> {
        self.events.pop_front()
    }

    fn screen(&mut self) -> &mut dyn Screen {
        &mut self.display
    }

    fn card(&mut self) -> Option<&mut dyn Card> {
        Some(&mut self.gpu)
    }

    fn engine(&mut self) -> Option<&mut dyn Engine> {
        self.engine.offered()
    }

    fn engine_news(&mut self, news: EngineNews) {
        self.engine.news(news);
    }

    /// Horloge monotone du noyau, en millisecondes ; pas d'horloge murale
    /// offerte à un service : le panneau ne montre pas l'heure.
    fn time(&mut self) -> Time {
        Time {
            now: clock_now(0).map_or(0, |ns| ns / NS_PER_MS),
            day: None,
        }
    }

    /// Attend le réveil du pilote, au plus tard jusqu'à `deadline`
    /// (millisecondes de [`Platform::time`]) et jamais plus de
    /// [`POLL_NS`], puis lit le pilote.
    fn wait(&mut self, deadline: Option<u64>) -> bool {
        if self.events.is_empty() {
            let poll = clock_now(0).map_or(0, |now| now.saturating_add(POLL_NS));
            let until = deadline.map_or(poll, |ms| ms.saturating_mul(NS_PER_MS).min(poll));
            // Réveil, échéance ou refus : dans tous les cas, lire.
            let bits = wait(self.notification, until);
            // La mort du moteur réveille aussi le bureau.
            self.engine.woken(bits.unwrap_or(0));
            self.pump();
        }
        self.engine
            .poll(clock_now(0).map_or(0, |ns| ns / NS_PER_MS));
        self.lift_unread_band();
        self.follow_network();
        self.tell_bands();
        self.forget_on_lock();
        #[cfg(feature = "essai-compte")]
        if compte::asked() {
            return false;
        }
        true
    }

    /// Le bouton d'arrêt du panneau, ou Silex + Maj + Q : éteint la
    /// machine. L'appel ne revient que si elle ne s'éteint pas ; un bandeau
    /// le dit alors.
    fn request(&mut self, request: Request) {
        match request {
            Request::PowerOff => {
                say(b"power off asked");
                // Chaque changement est déjà validé avant d'être rendu
                // (`ArdoiseFiles`) ; cette dernière validation le redit au
                // journal, et l'arrêt attend sa réponse.
                if let Some(keeper) = self.keeper.as_mut() {
                    say(silex_pilotes::files::power_off_said(keeper.sync()).as_bytes());
                }
                // `arret` éteint la carte Wi-Fi puis la machine ; il ne
                // répond que si la machine ne s'éteint pas. Un `arret` qui
                // ne répond pas à l'échéance ne fige plus le bureau (L2).
                let info = message_info(0, 0, arret::LABEL, false);
                let deadline = clock_now(0).map_or(u64::MAX, |now| {
                    now.saturating_add(arret::DESKTOP_DEADLINE_NS)
                });
                // SAFETY: page du tampon de messages de ce seul fil, projetée
                // en lecture et écriture par `init` pour la vie du processus.
                let answer = unsafe {
                    call_until(self.messages, self.arret, info, arret::request(), deadline)
                };
                let refusal = match answer {
                    Ok(answer) => {
                        Error::from_code(answer.words[0]).unwrap_or(Error::InvalidArgument)
                    }
                    Err(error) => error,
                };
                say(match refusal {
                    Error::NotSupported => b"power off not supported by this machine",
                    Error::TimedOut => b"power off without effect",
                    _ => b"power off refused",
                });
                self.display.notice(notice::NO_POWER_OFF);
            }
        }
    }
}

/// Copie le début du tampon de messages du fil (page `messages`) dans
/// `out`, aussitôt après l'appel qui l'a écrit.
fn copy_messages(messages: u64, out: &mut [u8]) {
    for (offset, byte) in (0..).zip(out.iter_mut()) {
        // SAFETY: au plus 256 octets au début de la page du tampon de
        // messages qu'`init` a projetée en lecture et écriture pour la vie
        // du processus ; ce seul fil y lit, juste après l'appel au noyau
        // qui les y a posés, avant tout autre appel.
        *byte = unsafe { ((messages + offset) as *const u8).read_volatile() };
    }
}

/// La capacité `stats` du bureau : chaque page de `stats_read` est
/// copiée du tampon de messages.
struct KernelStats {
    handle: u64,
    messages: u64,
}

impl Stats for KernelStats {
    fn read(&mut self, page: u64, arg: u64, out: &mut [u8; PAGE_BYTES]) -> Option<(u64, bool)> {
        let read = stats_read(self.handle, page, arg).ok()?;
        copy_messages(self.messages, out);
        Some(read)
    }
}

/// La capacité `log-read` du bureau : chaque morceau de `log_read` est
/// copié du tampon de messages.
struct KernelLog {
    handle: u64,
    messages: u64,
}

impl LogRead for KernelLog {
    fn read(&mut self, cursor: u64, out: &mut [u8; journal::CHUNK]) -> Option<Chunk> {
        let read = log_read(self.handle, cursor).ok()?;
        let len = usize::try_from(read.len).map_or(journal::CHUNK, |n| n.min(journal::CHUNK));
        copy_messages(self.messages, out.get_mut(..len).unwrap_or_default());
        Some(Chunk {
            len,
            next: read.next,
            lost: read.lost,
        })
    }
}

/// Mesures dites au journal par fenêtre de « Moniteur ».
const REPORTED_SAMPLES: u8 = 3;

/// Octets du journal du noyau lus, au plus, pour trouver pourquoi le
/// service de la partition d'essai s'est arrêté (sa ligne vient tôt).
const JOURNAL_SCANNED: usize = 64 << 10;

/// La source de « Moniteur » : les mesures du noyau, dont les premières
/// de chaque fenêtre sont dites au journal (cœurs, mémoire, puis les noms
/// des processus, en lignes du journal de taille bornée).
struct Reported {
    inner: KernelMetrics<KernelStats>,
    told: u8,
}

/// La session d'une fenêtre de « Terminal » : un shell, ou le journal et la
/// raison ; `None` : pas maintenant ([`Session::Waiting`]).
fn terminal_session(
    (buffer, messages): (Buffer, u64),
    handles: Handles,
    on_partition: bool,
) -> Option<Box<dyn TermSession>> {
    // `terminald` relit le volume avant de lancer : il attendrait, et le
    // bureau avec lui, la fin de l'opération de clés en cours.
    if cles::working() {
        return None;
    }
    let wire = BytesWire {
        buffer,
        endpoint: handles.terminal,
    };
    let state = || relay::state(&&cles::BOARD);
    let state = on_partition.then_some(&state as &dyn Fn() -> _);
    match shell::start(state, wire, &SHELLS) {
        Session::Shell(shell) => {
            say(b"terminal runs a shell");
            Some(Box::new(shell))
        }
        Session::Waiting => None,
        Session::Refused(why) => {
            say(b"terminal has no shell, it reads the kernel journal");
            let journal = KernelJournal::new(KernelLog {
                handle: handles.log_read,
                messages,
            });
            let journal = JournalSession::new(Box::new(journal));
            Some(Box::new(Fallback::new(why, Box::new(journal))))
        }
    }
}

impl Reported {
    fn open(handles: &Handles, messages: u64) -> Self {
        say(b"monitor reads the kernel statistics");
        say_parts(&[b"monitor: ", mesures::UNMEASURED.as_bytes()]);
        Self {
            inner: KernelMetrics::new(KernelStats {
                handle: handles.stats,
                messages,
            }),
            told: 0,
        }
    }

    fn report(&mut self, sample: &Sample, now_ms: u64) {
        self.told = self.told.saturating_add(1);
        let line = mesures::describe(sample);
        let (head, names) = line.split_once(": ").unwrap_or((&line, ""));
        // Chaque mesure sur sa ligne : une ligne du journal fait au plus
        // 120 octets.
        for part in head.split(", ") {
            say(format!("monitor sample {}: {part}", self.told).as_bytes());
        }
        // Les noms, par lignes du journal de taille bornée.
        let mut chunk = String::new();
        for name in names.split(' ') {
            if chunk.len() + name.len() > 80 {
                say(format!("monitor processes:{chunk}").as_bytes());
                chunk.clear();
            }
            chunk.push(' ');
            chunk.push_str(name);
        }
        say(format!("monitor processes:{chunk}").as_bytes());
        // Image d'essai : le temps processeur de chaque processus à chaque
        // mesure, pour juger le coût d'un service au repos (scénario
        // reseau-repos).
        #[cfg(feature = "essai-plein")]
        for p in &sample.processes {
            say(format!(
                "monitor cpu {}: {} {} ns at {now_ms} ms",
                self.told, p.name, p.cpu_ns
            )
            .as_bytes());
        }
        #[cfg(not(feature = "essai-plein"))]
        let _ = now_ms;
        // La mémoire que le bureau tient de son quota, une fois ; celle de
        // chaque processus dans l'image d'essai.
        if self.told == 1 {
            #[cfg(feature = "essai-compte")]
            compte::ask();
            let told = |name: &str| cfg!(feature = "essai-plein") || name == "bureau";
            for p in sample.processes.iter().filter(|p| told(&p.name)) {
                say(format!(
                    "monitor account {} {} of {} KiB",
                    p.name,
                    p.quota_used / 1024,
                    p.quota / 1024
                )
                .as_bytes());
            }
        }
    }
}

impl MetricsSource for Reported {
    fn sample(&mut self, now_ms: u64) -> Option<Sample> {
        let sample = self.inner.sample(now_ms)?;
        if self.told < REPORTED_SAMPLES {
            self.report(&sample, now_ms);
        }
        Some(sample)
    }
}

/// Les réglages servis par `reglagesd` (point d'appel `endpoint`), s'il
/// répond ; sinon `None`, et le bureau les garde en mémoire (Réglages le
/// dit).
fn settings(buffer: Buffer, endpoint: u64) -> Option<Rc<RefCell<dyn Settings>>> {
    let wire = BytesWireWithin {
        wire: BytesWire { buffer, endpoint },
        wait: service_wait,
        resting: 0,
    };
    let mut client = jaspe_reglages::Client::new(Bytes::new(wire, REGLAGES_LABEL));
    if client.keeping().is_ok() {
        say(b"settings served by reglagesd");
        #[cfg(feature = "essai-plein")]
        measure_round_trips(&mut client);
        Some(Rc::new(RefCell::new(client)))
    } else {
        say(b"reglagesd does not answer, settings kept by the desktop, in memory");
        None
    }
}

/// Allers-retours mesurés au démarrage d'une image d'essai.
#[cfg(feature = "essai-plein")]
const MEASURED_ROUND_TRIPS: u64 = 256;

/// Image d'essai : la durée d'un aller-retour vers `reglagesd` (demande
/// d'état), moyenne et plus courte sur [`MEASURED_ROUND_TRIPS`] appels,
/// dite au journal.
#[cfg(feature = "essai-plein")]
fn measure_round_trips(client: &mut impl Settings) {
    let mut total = 0u64;
    let mut shortest = u64::MAX;
    for _ in 0..MEASURED_ROUND_TRIPS {
        let before = clock_now(0).unwrap_or(0);
        if client.keeping().is_err() {
            say(b"settings round trip: reglagesd stopped answering");
            return;
        }
        let spent = clock_now(0).unwrap_or(0).saturating_sub(before);
        total = total.saturating_add(spent);
        shortest = shortest.min(spent);
    }
    say(format!(
        "settings round trip: {MEASURED_ROUND_TRIPS} calls, mean {} ns, shortest {shortest} ns",
        total / MEASURED_ROUND_TRIPS
    )
    .as_bytes());
}

#[unsafe(no_mangle)]
extern "C" fn basalte_main(word: u64) -> ! {
    let messages = StartWord::decode(word).messages;
    let Some(buffer) = Buffer::new(messages) else {
        fail(b"message buffer", FAILED_BLOCK);
    };
    let address = start_block_address(messages);
    // SAFETY: `init` a projeté la page en lecture seule à l'adresse
    // convenue, avant de démarrer ce seul fil. On en lit l'en-tête.
    let bytes = unsafe { core::slice::from_raw_parts(address as *const u8, START_BYTES) };
    let block = StartBlock::read(bytes).unwrap_or_else(|_| fail(b"start block", FAILED_BLOCK));
    LOG.store(
        block.handle(Cap::Log).map_or(0, u64::from),
        Ordering::Relaxed,
    );
    let handles = Handles::read(&block);
    let mut display = map_screen(&block, handles.framebuffer);
    say(b"screen mapped");
    // L'écran n'attend pas les entrées : fond et bandeau tout de suite.
    display.clear();
    display.notice(notice::STARTING);

    let notification =
        notification_create().unwrap_or_else(|_| fail(b"notification", FAILED_NOTIFICATION));
    let inputs = Rc::new(Cell::new([None; SOURCES]));
    let mut desk = Desk {
        display,
        sources: handles
            .inputs
            .map(|(name, endpoint, bit)| Source::new(name, endpoint, bit, notification, messages)),
        found: Found::new(),
        inputs: Rc::clone(&inputs),
        events: VecDeque::new(),
        noticed: false,
        started: false,
        notification,
        keeper: None,
        gpu: GpuCard::new(handles.gpu, messages),
        engine: Remote::new(moteur::Kernel::new(buffer, handles.rendu, notification)),
        arret: handles.arret,
        messages,
        unread_band: false,
        keys_read: Rc::new(Cell::new(false)),
        network: Rc::default(),
        network_said: None,
        stuck_said: None,
        told_band: None,
        network_next: 0,
        reseau: BytesWire {
            buffer,
            endpoint: handles.reseau,
        },
        locked_now: Rc::new(Cell::new(false)),
        lock_notice: LockNotice::default(),
        settings: None,
    };
    // Premier échange avec les pilotes : abonnement, puis un délai borné
    // pour qu'un clavier ou une souris se présente.
    desk.pump();
    let start = clock_now(0).unwrap_or(0);
    // Chaque pilote ne dit ce qu'il a trouvé qu'après sa première passe
    // (Quartz 0.16.0) : dès que tous ont parlé, l'attente cesse ; le délai
    // ne sert plus qu'à un pilote muet.
    while desk.found.all() == Presence::NONE && desk.inputs.get().contains(&None) {
        let now = clock_now(0).unwrap_or(u64::MAX);
        if now.saturating_sub(start) >= SETTLE_NS {
            break;
        }
        let _ = wait(notification, now.saturating_add(SETTLE_STEP_NS));
        desk.pump();
    }
    say(b"input drivers read");
    desk.started = true;
    desk.noticed = desk.found.all() == Presence::NONE;
    // Un seul bandeau : ni clavier ni souris d'abord, sinon l'écran réduit.
    let reduced = desk.display.settle(desk.noticed);
    if desk.noticed {
        desk.display.notice(notice::NO_INPUT);
    } else if reduced {
        say(b"desktop reduced");
        desk.display.settle(true);
        let geometry = desk.display.geometry;
        let shown = (desk.display.area.width, desk.display.area.height);
        desk.display.notice(&notice::reduced(
            (geometry.width(), geometry.height()),
            shown,
        ));
    }
    // Le service de la partition d'essai d'abord : il répond une fois son
    // volume monté ou formaté ; verrouillé, il le dit ; s'il a refusé la
    // partition (absente, d'un autre, abîmée) il s'est arrêté, sa raison
    // est au journal du noyau, et le volume en mémoire le remplace. Une
    // partition là mais pas servie est dite par un bandeau dès le
    // démarrage, avant tout enregistrement (s'il n'y en a pas déjà un).
    say(b"asking the files service of the test partition");
    let wire = |endpoint, wait: fn([u64; 4], &[u8]) -> u64| FilesWireWithin {
        wire: FilesWire { buffer, endpoint },
        wait,
    };
    // Le service des clés : celui de la partition, dont le bureau est le
    // seul client `+cles` (table d'Ardoise). Chaque issue est dite au
    // journal (`Told`), une lecture réussie de l'état est notée (`Heard` :
    // le bandeau « état illisible » part), et chaque secret refusé impose
    // un délai croissant avant l'essai suivant (`Paced`).
    // Le fil des clés (`cles`) fait seul ces appels et dit leur issue
    // (`Told`) ; le bureau n'attend jamais une réponse.
    // Image d'essai : un volume qui porte `.essai-cles-illisibles` rend
    // l'état des clés illisible le temps du démarrage (scénario
    // `cles-illisibles`) ; Ardoise ne sait pas le faire sur commande.
    #[cfg(feature = "essai-plein")]
    let failing = if ArdoiseFiles::new(wire(handles.files, files_wait))
        .stat(UNREADABLE_MARK)
        .is_ok()
    {
        say(b"TEST BUILD: key state made unreadable for the start");
        UNREADABLE_READS
    } else {
        0
    };
    #[cfg(not(feature = "essai-plein"))]
    let failing = 0;
    if cles::spawn(handles.files, failing).is_err() {
        fail(b"keys thread", FAILED_KEYS);
    }
    if coquilles::spawn(handles.terminal).is_err() {
        fail(b"shells thread", FAILED_KEYS);
    }
    let keys = Rc::new(RefCell::new(Locks::new(
        Heard::new(
            Paced::new(cles::remote(), || {
                clock_now(0).ok().map(|ns| ns / NS_PER_MS)
            }),
            Rc::clone(&desk.keys_read),
        ),
        Rc::clone(&desk.locked_now),
        &SHELLS,
    )));
    // Un volume fermé ouvre encore sa racine : l'état des clés tranche.
    // Un état des clés illisible est relu trois fois, 200 ms entre deux :
    // une erreur passagère ne laisse ni bandeau ni volume tenu pour fermé.
    let nap = |ns| {
        let until = clock_now(0).map_or(0, |now| now.saturating_add(ns));
        let _ = wait(notification, until);
    };
    let probe = refine(
        || {
            cles::fresh(2 * STATE_WAIT_NS, || nap(FRESH_STEP_NS));
            keys.borrow_mut().state()
        },
        ArdoiseFiles::new(wire(handles.files, files_wait)).probe(),
        KEY_STATE_TRIES,
        || nap(KEY_STATE_PAUSE_NS),
    );
    let volume = if probe == Probe::Answers {
        VolumeCase::Kept
    } else {
        let mut journal = alloc::vec![0; JOURNAL_SCANNED];
        let len = KernelJournal::new(KernelLog {
            handle: handles.log_read,
            messages,
        })
        .read(&mut journal);
        journal.truncate(len);
        VolumeCase::of(probe, core::str::from_utf8(&journal).unwrap_or_default())
    };
    let files_note = volume.note();
    if let Some(band) = volume.band()
        && !desk.noticed
        && !reduced
    {
        desk.display.settle(true);
        desk.display.notice(&band);
        desk.unread_band = volume == VolumeCase::KeysUnread;
    }
    let screen = desk.display.size();
    say(b"desktop starting");
    let setup = Setup {
        screen,
        look: Look::default(),
        layout: Layout::Fr,
        // Une fenêtre dès la première image : sans clavier, le bureau
        // montre quand même plus qu'un fond.
        autostart: &[ABOUT],
    };
    // Les services du bureau : les fichiers par `ardoised`, l'inventaire
    // par `quartz-inventory` et par ce que le bureau sait de l'écran et
    // des entrées. Un service absent se dit dans son application.
    let geometry = desk.display.geometry;
    let facts = ScreenFacts {
        width: geometry.width(),
        height: geometry.height(),
        scale: u32::from(scale_for(screen).factor()),
    };
    let files = if volume.on_partition() {
        say(match volume {
            VolumeCase::Locked => {
                b"files on the test partition, locked behind the unlock dialog".as_slice()
            }
            VolumeCase::KeysUnread => {
                b"files on the test partition, key state unreadable, nothing taken as open"
            }
            VolumeCase::Kept
            | VolumeCase::Missing
            | VolumeCase::Refused(_)
            | VolumeCase::Silent => b"files on the test partition, kept across restarts",
        });
        desk.keeper = Some(ArdoiseFiles::new(wire(handles.files, |_, _| {
            KEEPER_WAIT_NS
        })));
        ArdoiseFiles::new(wire(handles.files, files_wait)).telling(say)
    } else {
        say(b"files in memory, nothing survives a restart");
        say(match volume {
            VolumeCase::Missing => b"files volume: no test partition".as_slice(),
            VolumeCase::Refused(_) => b"files volume: test partition refused, told by a band",
            VolumeCase::Silent | VolumeCase::Kept | VolumeCase::Locked | VolumeCase::KeysUnread => {
                b"files volume: files service silent"
            }
        });
        ArdoiseFiles::new(wire(handles.memory, patience)).telling(say)
    };
    // Jaspe ouvre le dialogue de déverrouillage devant le bureau quand le
    // volume est fermé, ou encore en clair (protéger). Sans partition
    // servie, pas de clés : le volume en mémoire ne se chiffre pas. Un état
    // des clés illisible reste une erreur pour Jaspe : le dialogue ne
    // demande rien ; « Réglages › Sécurité » relit l'état.
    let keys: Option<Rc<RefCell<dyn Keys>>> = if volume.on_partition() {
        Some(keys)
    } else {
        say(b"keys: no key service, files in memory");
        None
    };
    #[cfg(feature = "essai-plein")]
    let files = {
        say_parts(&[b"TEST BUILD: ", TEST_BUILD.get(18..).unwrap_or_default()]);
        // Image d'essai : le bureau cherche les fichiers de `reseau` par
        // chaque chemin d'un client de `home` ; Ardoise doit tout refuser.
        let mut files = files;
        for line in silex_pilotes::files::private_probe(&mut files) {
            say(line.as_bytes());
        }
        silex_pilotes::files::FillOnDemand::new(files)
    };
    #[cfg(feature = "essai-compte")]
    let files = silex_pilotes::files::PacedCopies::new(files, || {
        if let (Ok(pause), Ok(now)) = (notification_create(), clock_now(0)) {
            let _ = wait(pause, now.saturating_add(COPY_PAUSE_NS));
            let _ = handle_close(pause);
        }
    });
    let files: Rc<RefCell<dyn Files>> = Rc::new(RefCell::new(files));
    desk.settings = settings(buffer, handles.reglages);
    // Le pilote USB sert aussi l'inventaire de ses périphériques.
    let [_, (_, usb, _)] = handles.inputs;
    let clock = HardwareClock(Rc::new(Cell::new(0)));
    let inventory_wire = |endpoint, rank| InventoryWire {
        endpoint,
        messages,
        clock: clock.clone(),
        rank,
    };
    let on_partition = keys.is_some();
    let services = Services {
        files: Some(files),
        inventory: Some(Box::new(CountedInventory {
            inner: MachineInventory::new(
                inventory_wire(handles.inventory, 1),
                inventory_wire(usb, 2),
                HardwareWire {
                    wire: BytesWire {
                        buffer,
                        endpoint: handles.materiel,
                    },
                    clock: clock.clone(),
                },
                facts,
                inputs,
            ),
            clock: clock.clone(),
        })),
        files_note: Some(files_note),
        keys,
        settings: desk.settings.clone(),
        about: about_lines(
            include_str!("../../../dependances.toml"),
            env!("CARGO_PKG_VERSION"),
        ),
        network: Some(Rc::new(RefCell::new(Downgrades::new(
            jaspe_reseau::Client::new(Bytes::new(
                BytesWireWithin {
                    wire: BytesWire {
                        buffer,
                        endpoint: handles.reseau,
                    },
                    wait: service_wait,
                    resting: 0,
                },
                RESEAU_LABEL,
            )),
            move || {
                let wire = BytesWire {
                    buffer,
                    endpoint: handles.reseau,
                };
                network_state(wire, NETWORK_WAIT_NS)
            },
            Rc::clone(&desk.network),
        )))),
        // Chaque fenêtre de « Terminal » a son shell, lancé et servi par
        // `terminald` (service `terminal`). Refusé, la fenêtre dit pourquoi
        // et montre le journal du noyau, relu par la capacité `log-read`
        // (Basalte 0.31.0), en lecture seule.
        // Rappelée à l'ouverture du volume pour chaque fenêtre dont le
        // verrouillage a fermé le shell ; volume fermé, aucun n'est lancé.
        terminal: Some(Box::new(move || {
            let session = terminal_session((buffer, messages), handles, on_partition);
            if session.is_some() {
                return session;
            }
            say(b"terminal waits for the volume, no shell");
            let mut next = 0;
            let waiting = shell::Waiting::new(move || {
                // Les shells d'avant meurent en quelques millisecondes : dès
                // que c'est fait, un premier essai.
                if !SHELLS.settled() {
                    return None;
                }
                let now = clock_now(0).unwrap_or(0);
                if now < next {
                    return None;
                }
                next = now.saturating_add(SHELL_AGAIN_NS);
                terminal_session((buffer, messages), handles, on_partition)
            });
            Some(Box::new(waiting) as Box<dyn TermSession>)
        })),
        // Pas de journal ici : la fabrique ci-dessus le montre elle-même quand
        // `terminald` refuse. Jaspe en ferait, pour une fenêtre ouverte
        // fichiers verrouillés, une session qui le montre pour toujours ;
        // sans lui, elle attend et rappelle la fabrique à l'ouverture.
        journal: None,
        // « Moniteur » : les mesures du noyau par la capacité `stats`
        // (Basalte 0.32.0), une source par fenêtre.
        metrics: Some(Box::new(move || {
            Box::new(Reported::open(&handles, messages)) as Box<dyn MetricsSource>
        })),
    };
    SERVED.store(true, Ordering::Relaxed);
    #[cfg(feature = "essai-compte")]
    let ended = compte::run_with(&mut desk, setup, services);
    #[cfg(not(feature = "essai-compte"))]
    let ended = jaspe_bureau::run_with(&mut desk, setup, services);
    match ended {
        Ok(()) => fail(b"desktop stopped", FAILED_STOPPED),
        Err(_) => fail(b"desktop", FAILED_DESKTOP),
    }
}
