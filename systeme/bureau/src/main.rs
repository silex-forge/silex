//! Le premier bureau de Silex : le bureau de Jaspe (`jaspe-bureau`) dessiné
//! dans le tampon d'écran reçu de Basalte, clavier et souris PS/2 par la
//! logique de Quartz (`quartz-ps2`).
//!
//! Le bureau s'affiche toujours : si le contrôleur PS/2 est absent ou muet,
//! si le clavier ou la souris manque, ou si les entrées s'arrêtent en
//! route, un bandeau le dit sur les dernières lignes de l'écran
//! (`silex_pilotes::notice`) et le bureau reste à l'écran.
//!
//! Écart daté (2026-12-13) à l'exigence « un pilote = un processus isolé » :
//! le pilote PS/2 et l'écran vivent ici, dans le processus du bureau. Le
//! manifeste ne lui confie que le tampon d'écran, les ports 0x60 et 0x64 et
//! les lignes 1 et 12 ; les capacités sont, dans l'ordre du manifeste, les
//! poignées 2 à 6.
#![no_std]
#![no_main]

extern crate alloc;

mod heap;

use alloc::collections::VecDeque;

use basalte_manifest::StartWord;
use basalte_manifest::start::{START_BYTES, StartBlock, start_block_address};
use basalte_sys::{
    ACCESS_READ, ACCESS_WRITE, Error, INIT_SELF, MAX_MAP_PAGES, MAX_SPIN_NS, clock_now,
    debug_write, handle_info, interrupt_ack, interrupt_bind, ioports_read, ioports_write,
    memory_map, notification_create, process_exit, spin_delay, wait,
};
use jaspe_bureau::{DeviceEvent, Layout, Look, Platform, Screen, Setup};
use jaspe_geom::{Rect, Size};
use jaspe_raster::Pixels;
use quartz_fb::Geometry;
use quartz_ps2::controller::{Fault, Port};
use quartz_ps2::driver::Driver;
use silex_pilotes::input::Translator;
use silex_pilotes::notice::{self, Inputs};
use silex_pilotes::screen::{Area, Scanout, fill, geometry, present_band, present_in};

#[global_allocator]
static HEAP: heap::Allocator = heap::Allocator::new();

/// Capacités du manifeste, dans l'ordre de `caps`.
const FRAMEBUFFER: u64 = 2;
const DATA: u64 = 3;
const COMMAND: u64 = 4;
const KEYBOARD_LINE: u64 = 5;
const MOUSE_LINE: u64 = 6;

/// Ports du contrôleur i8042.
const DATA_PORT: u64 = 0x60;
const COMMAND_PORT: u64 = 0x64;

/// Bits de la notification : une ligne chacun.
const KEYBOARD_BIT: u64 = 1;
const MOUSE_BIT: u64 = 2;

/// Adresse où le tampon d'écran est projeté.
const SCREEN_VA: u64 = 344 << 30;
/// Pas d'échéance (`wait`).
const NO_DEADLINE: u64 = u64::MAX;
/// Silence après lequel un paquet de souris commencé est abandonné.
const PACKET_SILENCE_NS: u64 = 100_000_000;

/// Codes de sortie, un par cause.
const FAILED_BLOCK: u64 = 0xB0_0002;
const FAILED_HEAP: u64 = 0xB0_0003;
const FAILED_NOTIFICATION: u64 = 0xB0_0008;
const FAILED_NO_SCREEN: u64 = 0xB0_0004;
const FAILED_GEOMETRY: u64 = 0xB0_0005;
const FAILED_MAP: u64 = 0xB0_0006;
const FAILED_STOPPED: u64 = 0xB0_0007;
const FAILED_DESKTOP: u64 = 0xB0_0001;

/// Ligne du journal du noyau. L'appel n'existe que dans un noyau de
/// développement : son refus est ignoré.
fn say(text: &[u8]) {
    let _ = debug_write(text);
}

fn fail(why: &[u8], code: u64) -> ! {
    say(b"bureau: FAILED ");
    say(why);
    say(b"\n");
    process_exit(code)
}

/// Les deux ports du contrôleur, par les capacités du manifeste.
struct Ports;

impl Port for Ports {
    fn status(&mut self) -> Result<u8, Fault> {
        ioports_read(COMMAND, COMMAND_PORT).map_err(|_| Fault)
    }

    fn data(&mut self) -> Result<u8, Fault> {
        ioports_read(DATA, DATA_PORT).map_err(|_| Fault)
    }

    fn write_data(&mut self, byte: u8) -> Result<(), Fault> {
        ioports_write(DATA, DATA_PORT, byte).map_err(|_| Fault)
    }

    fn write_command(&mut self, byte: u8) -> Result<(), Fault> {
        ioports_write(COMMAND, COMMAND_PORT, byte).map_err(|_| Fault)
    }

    fn pause(&mut self) {
        let _ = spin_delay(MAX_SPIN_NS / 2);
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

/// Plus grande image que le bureau sait tenir (largeur, hauteur) : une
/// image est une seule allocation, et un tas de `basalte-heap` porte
/// 16 Mio. Un écran plus grand garde le bureau au milieu.
const MAX_DESKTOP: (u32, u32) = (2560, 1600);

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
            say(b"bureau: first frame\n");
        }
    }
}

/// Vérifie la géométrie annoncée contre l'objet reçu et projette tout le
/// tampon.
fn map_screen(block: &StartBlock) -> Display {
    let Some(g) = block.framebuffer else {
        fail(b"no screen", FAILED_NO_SCREEN);
    };
    let info = handle_info(FRAMEBUFFER, 0).unwrap_or_else(|_| fail(b"screen", FAILED_GEOMETRY));
    let geometry = geometry(g.width, g.height, g.stride, g.format, info.bytes)
        .unwrap_or_else(|_| fail(b"screen geometry", FAILED_GEOMETRY));
    let bytes = u64::from(geometry.bytes());
    let pages = bytes.div_ceil(4096);
    let mut done = 0;
    while done < pages {
        let n = (pages - done).min(MAX_MAP_PAGES);
        if memory_map(
            u64::from(INIT_SELF),
            FRAMEBUFFER,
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

/// Ce que le bureau de Jaspe attend du système.
struct Desk {
    display: Display,
    ports: Ports,
    /// Le pilote PS/2 ; `None` : pas de contrôleur, ou entrées perdues.
    driver: Option<Driver>,
    translator: Translator,
    events: VecDeque<DeviceEvent>,
    notification: u64,
}

impl Desk {
    /// Prend tous les octets du contrôleur. Faux si un port est refusé.
    fn pump(&mut self) -> bool {
        let Self {
            ports,
            driver,
            translator,
            events,
            ..
        } = self;
        let Some(driver) = driver else {
            return true;
        };
        loop {
            let more = driver.pump(ports, &mut |event| {
                translator.translate(event, &mut |e| events.push_back(e));
            });
            match more {
                Ok(true) => {}
                Ok(false) => return true,
                Err(_) => return false,
            }
        }
    }

    /// Les entrées ne répondent plus : le bureau reste, tout est relâché,
    /// le bandeau le dit.
    fn lose_inputs(&mut self) {
        if self.driver.take().is_none() {
            return;
        }
        say(b"bureau: inputs lost\n");
        let Self {
            translator, events, ..
        } = self;
        translator.lost(&mut |e| events.push_back(e));
        self.display.notice(notice::LOST);
    }

    /// Attend les lignes du contrôleur et prend ce qu'il présente.
    fn listen(&mut self) {
        let deadline = match &self.driver {
            Some(driver) if driver.mouse_in_packet() => match clock_now(0) {
                Ok(now) => now.saturating_add(PACKET_SILENCE_NS),
                Err(_) => NO_DEADLINE,
            },
            _ => NO_DEADLINE,
        };
        match wait(self.notification, deadline) {
            Ok(bits) => {
                // Les octets sont lus avant que les lignes puissent
                // signaler de nouveau.
                let alive = self.pump()
                    && (bits & KEYBOARD_BIT == 0 || interrupt_ack(KEYBOARD_LINE).is_ok())
                    && (bits & MOUSE_BIT == 0 || interrupt_ack(MOUSE_LINE).is_ok());
                if !alive {
                    self.lose_inputs();
                }
            }
            Err(Error::TimedOut) => {
                if let Some(driver) = &mut self.driver {
                    driver.silence();
                }
            }
            Err(_) => self.lose_inputs(),
        }
    }
}

impl Platform for Desk {
    fn next_event(&mut self) -> Option<DeviceEvent> {
        self.events.pop_front()
    }

    fn screen(&mut self) -> &mut dyn Screen {
        &mut self.display
    }

    /// Sans entrées, l'attente ne finit pas : le bureau reste affiché.
    fn wait(&mut self) -> bool {
        while self.events.is_empty() {
            if self.driver.is_some() {
                self.listen();
            } else {
                let _ = wait(self.notification, NO_DEADLINE);
            }
        }
        true
    }
}

/// Met le contrôleur en service et lie ses deux lignes à `notification`.
/// `None` : pas d'entrées (contrôleur absent, muet, ou lignes refusées).
fn start_inputs(ports: &mut Ports, notification: u64) -> (Option<Driver>, Inputs) {
    let Ok((driver, devices)) = Driver::start(ports) else {
        say(b"bureau: no controller\n");
        return (None, Inputs::NoController);
    };
    say(if devices.keyboard {
        b"bureau: keyboard ready\n"
    } else {
        b"bureau: no keyboard\n"
    });
    say(if devices.mouse.is_some() {
        b"bureau: mouse ready\n"
    } else {
        b"bureau: no mouse\n"
    });
    if interrupt_bind(KEYBOARD_LINE, notification, KEYBOARD_BIT).is_err()
        || interrupt_bind(MOUSE_LINE, notification, MOUSE_BIT).is_err()
    {
        say(b"bureau: lines refused\n");
        return (None, Inputs::NoController);
    }
    let inputs = Inputs::found(devices.keyboard, devices.mouse.is_some());
    (Some(driver), inputs)
}

#[unsafe(no_mangle)]
extern "C" fn basalte_main(word: u64) -> ! {
    let messages = StartWord::decode(word).messages;
    let address = start_block_address(messages);
    // SAFETY: `init` a projeté la page en lecture seule à l'adresse
    // convenue, avant de démarrer ce seul fil. On en lit l'en-tête.
    let bytes = unsafe { core::slice::from_raw_parts(address as *const u8, START_BYTES) };
    let block = StartBlock::read(bytes).unwrap_or_else(|_| fail(b"start block", FAILED_BLOCK));
    if !HEAP.init() {
        fail(b"heap", FAILED_HEAP);
    }
    let mut display = map_screen(&block);
    say(b"bureau: screen mapped\n");
    // L'écran n'attend pas les entrées : fond et bandeau tout de suite.
    display.clear();
    display.notice(notice::STARTING);

    let mut ports = Ports;
    let notification =
        notification_create().unwrap_or_else(|_| fail(b"notification", FAILED_NOTIFICATION));
    let (driver, inputs) = start_inputs(&mut ports, notification);
    // Un seul bandeau : l'entrée qui manque d'abord, sinon l'écran réduit.
    let missing = inputs.notice();
    let reduced = display.settle(missing.is_some());
    if let Some(text) = missing {
        say(b"bureau: notice shown\n");
        display.notice(text);
    } else if reduced {
        say(b"bureau: desktop reduced\n");
        display.settle(true);
        let screen = (display.geometry.width(), display.geometry.height());
        let shown = (display.area.width, display.area.height);
        display.notice(&notice::reduced(screen, shown));
    }
    let screen = display.size();
    let mut desk = Desk {
        display,
        ports,
        driver,
        translator: Translator::new(),
        events: VecDeque::new(),
        notification,
    };
    // Ce qui est arrivé entre la mise en service et la liaison des lignes.
    if !desk.pump() {
        desk.lose_inputs();
    }
    say(b"bureau: desktop starting\n");
    let setup = Setup {
        screen,
        look: Look::default(),
        layout: Layout::Fr,
    };
    match jaspe_bureau::run(&mut desk, setup) {
        Ok(()) => fail(b"desktop stopped", FAILED_STOPPED),
        Err(_) => fail(b"desktop", FAILED_DESKTOP),
    }
}
