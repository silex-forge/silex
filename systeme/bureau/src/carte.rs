//! La carte graphique, vue du bureau : le client du pilote virtio-gpu de
//! Quartz (`quartz_wire::gpu`) derrière le trait `Card` de Jaspe.
//!
//! Le pilote prête l'image qu'il montre (une mémoire épinglée pour la
//! carte) : elle est projetée à [`GPU_VA`], le bureau y recopie ce qu'il a
//! composé, puis présente les zones changées. La forme du curseur passe par
//! une autre mémoire prêtée, projetée le temps de la remplir. Toute réponse
//! est vérifiée par `quartz_wire::gpu` ; la mémoire reçue est mesurée au
//! noyau, jamais crue sur parole.
//!
//! Le journal dit chaque image prise, la première présentation de chacune
//! (rectangles et pixels montrés), la première présentation partielle, le
//! curseur montré et sa place, et la carte perdue.

use alloc::format;
use core::sync::atomic::Ordering;

use basalte_abi::{BUFFER_ACCEPT, BUFFER_HANDLES};
use basalte_sys::{
    ACCESS_READ, ACCESS_WRITE, Error, INIT_SELF, MAX_MAP_PAGES, ObjectType, call, clock_now,
    handle_close, handle_info, memory_map, memory_unmap, message_info,
};
use jaspe_geom::{Point, Rect, Size};
use jaspe_gpu::engine::BlobFault;
use jaspe_gpu::{CURSOR_SIDE, Card, Fault, Offer};
use quartz_fb::RawRect;
use quartz_wire::Words;
use quartz_wire::gpu::{self, Granted, Link};
use silex_pilotes::ecran;

use crate::{moteur, say};

/// Où l'image de balayage est projetée.
const GPU_VA: u64 = 352 << 30;
/// Où l'image du curseur est projetée, le temps de la remplir.
const CURSOR_VA: u64 = 353 << 30;
/// Octets d'une page.
const PAGE: u64 = 4096;

/// Le point d'appel du pilote : un appel de quatre mots qui accepte une
/// poignée dans la réponse.
struct GpuLink {
    endpoint: u64,
    /// Page du tampon de messages du fil.
    messages: u64,
}

impl GpuLink {
    /// Écrit `bytes` à l'octet `at` du tampon de messages.
    fn write(&self, at: u64, bytes: &[u8]) {
        for (offset, byte) in (at..).zip(bytes) {
            // SAFETY: `at` et la longueur sont des constantes de l'ABI,
            // dans la page du tampon de messages qu'`init` a projetée en
            // lecture et écriture pour la vie du processus ; ce seul fil y
            // écrit, hors de tout appel.
            unsafe { ((self.messages + offset) as *mut u8).write_volatile(*byte) };
        }
    }

    /// Première poignée installée par la dernière réponse.
    fn received(&self) -> u64 {
        let mut word = [0u8; 4];
        for (offset, byte) in (BUFFER_HANDLES..).zip(word.iter_mut()) {
            // SAFETY: même page, lue par ce seul fil après l'appel.
            *byte = unsafe { ((self.messages + offset) as *const u8).read_volatile() };
        }
        u64::from(u32::from_le_bytes(word))
    }
}

impl Link for GpuLink {
    type Error = Error;

    fn call_for_handle(
        &mut self,
        label: u32,
        words: Words,
    ) -> Result<(Words, Option<Granted>), Error> {
        self.write(BUFFER_ACCEPT, &1u64.to_le_bytes());
        let reply = call(self.endpoint, message_info(0, 0, label, false), words);
        // Un appel refusé laisse le mot posé : aucune autre poignée n'est
        // acceptée ailleurs.
        self.write(BUFFER_ACCEPT, &0u64.to_le_bytes());
        let reply = reply?;
        let handles = quartz_wire::Call::from_info(0, reply.info, reply.words).handles;
        let granted = (handles == 1).then(|| {
            let handle = self.received();
            let bytes = match handle_info(handle, 0) {
                Ok(info) if info.word & 0xFF == ObjectType::Memory as u64 => info.bytes,
                _ => 0,
            };
            Granted { handle, bytes }
        });
        Ok((reply.words, granted))
    }

    fn discard(&mut self, handle: u64) {
        let _ = handle_close(handle);
    }
}

/// Projette `bytes` octets de la mémoire `handle` à `va`, par appels de
/// `MAX_MAP_PAGES` pages au plus.
fn map(handle: u64, va: u64, bytes: u64) -> Result<(), Error> {
    let pages = bytes.div_ceil(PAGE);
    let mut done = 0;
    while done < pages {
        let count = pages.saturating_sub(done).min(MAX_MAP_PAGES);
        let mapped = memory_map(
            u64::from(INIT_SELF),
            handle,
            va.saturating_add(done.saturating_mul(PAGE)),
            done,
            count,
            ACCESS_READ | ACCESS_WRITE,
        );
        if let Err(error) = mapped {
            unmap(va, done.saturating_mul(PAGE));
            return Err(error);
        }
        done = done.saturating_add(count);
    }
    Ok(())
}

/// Défait la projection de `bytes` octets à `va`.
fn unmap(va: u64, bytes: u64) {
    let pages = bytes.div_ceil(PAGE);
    let mut done = 0;
    while done < pages {
        let count = pages.saturating_sub(done).min(MAX_MAP_PAGES);
        let _ = memory_unmap(
            u64::from(INIT_SELF),
            va.saturating_add(done.saturating_mul(PAGE)),
            count,
        );
        done = done.saturating_add(count);
    }
}

/// Ce que devient une erreur du protocole : pilote muet ou carte en panne,
/// ou image à reprendre.
const fn fault<E>(error: &gpu::Error<E>) -> Fault {
    match error {
        gpu::Error::Refused(gpu::STATUS_STALE | gpu::STATUS_NOT_HELD) => Fault::Stale,
        _ => Fault::Lost,
    }
}

/// Ce que devient le refus de montrer une image du moteur de rendu.
const fn blob_fault<E>(error: &gpu::Error<E>) -> BlobFault {
    match error {
        gpu::Error::Refused(gpu::STATUS_BLOB_TAKEN) => BlobFault::Taken,
        gpu::Error::Refused(gpu::STATUS_NO_BLOB) => BlobFault::Gone,
        _ => BlobFault::Card(fault(error)),
    }
}

/// L'image tenue.
struct Held {
    scanout: gpu::Scanout,
    /// Présentations faites dans cette image.
    presents: u32,
}

/// La carte, telle que le bureau la tient.
pub struct GpuCard {
    link: GpuLink,
    held: Option<Held>,
    /// Une image a déjà été prise : la suivante est une reprise.
    taken: bool,
    /// La première présentation partielle a été dite.
    partial_said: bool,
    /// La première image du moteur de rendu montrée a été dite.
    blob_said: bool,
    /// Un écran non effacé a été dit, et ne l'est pas encore.
    unblanked_said: bool,
    /// Capacités dites au dernier `hello`.
    caps: u64,
    /// La place du curseur est à dire (sa forme vient d'être donnée).
    place_unsaid: bool,
}

impl GpuCard {
    /// Le client du pilote au point d'appel `endpoint`.
    pub const fn new(endpoint: u64, messages: u64) -> Self {
        Self {
            link: GpuLink { endpoint, messages },
            held: None,
            taken: false,
            partial_said: false,
            blob_said: false,
            unblanked_said: false,
            caps: 0,
            place_unsaid: false,
        }
    }

    /// Une erreur du pilote : s'il tenait l'image, le journal dit la
    /// carte perdue (Jaspe revient alors au tampon du micrologiciel).
    fn failed<E>(&self, error: &gpu::Error<E>) -> Fault {
        let fault = fault(error);
        if fault == Fault::Lost && self.held.is_some() {
            say(b"card lost, back to the firmware screen");
        }
        fault
    }

    /// Efface l'écran d'un bureau précédent : l'image projetée à [`GPU_VA`] au
    /// noir, montrée, et le curseur caché. Refusé, l'image est rendue : Jaspe la
    /// redemande au battement suivant, et d'ici là n'a ni carte ni moteur.
    fn blank(&mut self, scanout: &gpu::Scanout) -> Result<(), Fault> {
        let words = usize::try_from(scanout.bytes / 4).unwrap_or(0);
        // SAFETY: `scanout.bytes` octets sont projetés en lecture et écriture à
        // `GPU_VA` par `map` ; ce seul fil y touche tant que vit cette tranche.
        let image = unsafe { core::slice::from_raw_parts_mut(GPU_VA as *mut u32, words) };
        let size = (scanout.width, scanout.height);
        let cursor = self.caps & gpu::CAP_CURSOR != 0;
        let done = ecran::blank(&mut self.link, image, size, cursor);
        match &done {
            Ok(()) => say(b"card screen erased, pointer hidden"),
            Err(_) if self.unblanked_said => {}
            Err(_) => say(b"FAILED: card screen not erased, card not used"),
        }
        self.unblanked_said = done.is_err();
        done.map_err(|error| fault(&error))
    }

    fn offer(width: u32, height: u32, caps: u64, generation: u64) -> Offer {
        Offer {
            size: Size::new(width, height),
            caps,
            generation,
        }
    }
}

/// Une coordonnée de Jaspe sur le fil : jamais négative.
fn wire_rect(rect: &Rect) -> RawRect {
    RawRect {
        x0: rect.x0().max(0),
        y0: rect.y0().max(0),
        x1: rect.x1().max(0),
        y1: rect.y1().max(0),
    }
}

impl Card for GpuCard {
    fn hello(&mut self) -> Result<Offer, Fault> {
        let offer = gpu::hello(&mut self.link).map_err(|e| self.failed(&e))?;
        self.caps = offer.caps;
        Ok(Self::offer(
            offer.width,
            offer.height,
            offer.caps,
            offer.generation,
        ))
    }

    fn acquire(&mut self) -> Result<Offer, Fault> {
        self.release();
        let scanout = gpu::acquire(&mut self.link).map_err(|e| fault(&e))?;
        // `acquire` a vérifié le pas (largeur × 4) et la taille réelle de
        // la mémoire reçue : au moins pas × hauteur.
        if map(scanout.handle, GPU_VA, scanout.bytes).is_err() {
            let _ = handle_close(scanout.handle);
            say(b"FAILED: card image not mapped");
            return Err(Fault::Lost);
        }
        say(format!(
            "card {}x{} {}, generation {}",
            scanout.width,
            scanout.height,
            if self.taken { "taken again" } else { "taken" },
            scanout.generation
        )
        .as_bytes());
        self.taken = true;
        // Le pilote prête la même mémoire à qui prend l'écran, avec la dernière
        // image de celui d'avant, peut-être d'avant un verrouillage : elle est
        // effacée, l'écran avec elle, et le curseur caché, avant toute autre
        // chose.
        if let Err(fault) = self.blank(&scanout) {
            unmap(GPU_VA, scanout.bytes);
            let _ = handle_close(scanout.handle);
            return Err(fault);
        }
        // Les capacités sont celles du dernier `hello`, qui précède
        // toujours la prise de l'image.
        let offer = Self::offer(scanout.width, scanout.height, self.caps, scanout.generation);
        self.held = Some(Held {
            scanout,
            presents: 0,
        });
        Ok(offer)
    }

    fn release(&mut self) {
        if let Some(held) = self.held.take() {
            unmap(GPU_VA, held.scanout.bytes);
            let _ = handle_close(held.scanout.handle);
        }
    }

    fn write(&mut self, x: u32, y: u32, pixels: &[u32]) {
        let Some(held) = &self.held else { return };
        let scanout = &held.scanout;
        if x >= scanout.width || y >= scanout.height {
            return;
        }
        let room = (scanout.width - x) as usize;
        let count = pixels.len().min(room);
        let first = u64::from(y) * u64::from(scanout.stride) + u64::from(x) * 4;
        let Some(end) = first.checked_add(count as u64 * 4) else {
            return;
        };
        if end > scanout.bytes {
            return;
        }
        // SAFETY: `[first, end)` est dans les `scanout.bytes` octets
        // projetés en lecture et écriture à `GPU_VA` par `map` (vérifié
        // ci-dessus), alignés sur 4 octets (pas multiple de 4) ; ce seul
        // fil y écrit ; la carte ne lit la mémoire qu'à la présentation.
        unsafe {
            core::ptr::copy_nonoverlapping(pixels.as_ptr(), (GPU_VA + first) as *mut u32, count);
        }
    }

    fn present(&mut self, rects: &[Rect]) -> Result<(), Fault> {
        let wire: alloc::vec::Vec<RawRect> = rects.iter().map(wire_rect).collect();
        let locking = moteur::LOCKING.load(Ordering::Relaxed);
        let now = clock_now(0).map_or(0, |ns| ns / 1_000_000);
        #[cfg(feature = "essai-fluidite")]
        let start = crate::mesure::now();
        let done = gpu::present(&mut self.link, &wire).map_err(|e| self.failed(&e))?;
        #[cfg(feature = "essai-fluidite")]
        crate::mesure::presented(start, false);
        if locking {
            moteur::LOCKING.store(false, Ordering::Relaxed);
            say(format!("locked screen presented by the processor from {now} ms").as_bytes());
        }
        let Some(held) = self.held.as_mut() else {
            return Ok(());
        };
        held.presents = held.presents.saturating_add(1);
        let whole = u64::from(held.scanout.width) * u64::from(held.scanout.height);
        if held.presents == 1 {
            say(format!(
                "first frame on the card {}x{}, presented {} rects {} pixels",
                held.scanout.width, held.scanout.height, done.rects, done.pixels
            )
            .as_bytes());
        } else if !self.partial_said && done.pixels < whole {
            self.partial_said = true;
            say(format!(
                "card damage presented, {} rects {} pixels",
                done.rects, done.pixels
            )
            .as_bytes());
        }
        Ok(())
    }

    fn show_blob(&mut self, resource: u32, rects: &[Rect]) -> Result<(), BlobFault> {
        let wire: alloc::vec::Vec<RawRect> = rects.iter().map(wire_rect).collect();
        #[cfg(feature = "essai-fluidite")]
        let start = crate::mesure::now();
        gpu::show_blob(&mut self.link, resource, &wire).map_err(|error| {
            let _ = self.failed(&error);
            blob_fault(&error)
        })?;
        // Le battement de Jaspe remontre un point : pas une image.
        #[cfg(feature = "essai-fluidite")]
        if rects != [Rect::from_ltrb(0, 0, 1, 1)] {
            crate::mesure::presented(start, true);
        }
        if !self.blob_said {
            self.blob_said = true;
            say(b"first frame drawn by the graphics card shown");
        }
        Ok(())
    }

    fn cursor_shape(&mut self, image: &[u32], hot: Point) -> Result<(), Fault> {
        let side = CURSOR_SIDE as usize;
        if image.len() != side * side {
            return Err(Fault::Lost);
        }
        let shape = gpu::cursor_image(&mut self.link).map_err(|e| self.failed(&e))?;
        let wanted = (side * side * 4) as u64;
        if shape.bytes < wanted || map(shape.handle, CURSOR_VA, shape.bytes).is_err() {
            let _ = handle_close(shape.handle);
            return Err(Fault::Lost);
        }
        // SAFETY: `side²` mots dans les `shape.bytes` octets (au moins
        // `wanted`, vérifié) projetés à `CURSOR_VA` ; ce seul fil y écrit.
        unsafe {
            core::ptr::copy_nonoverlapping(image.as_ptr(), CURSOR_VA as *mut u32, side * side);
        }
        let set = gpu::cursor_set(
            &mut self.link,
            u32::try_from(hot.x).unwrap_or(0),
            u32::try_from(hot.y).unwrap_or(0),
        );
        // Le pilote a copié l'image avant de répondre.
        unmap(CURSOR_VA, shape.bytes);
        let _ = handle_close(shape.handle);
        set.map_err(|e| self.failed(&e))?;
        self.place_unsaid = true;
        Ok(())
    }

    fn cursor_move(&mut self, at: Point) -> Result<(), Fault> {
        gpu::cursor_move(&mut self.link, at.x, at.y).map_err(|e| self.failed(&e))?;
        if self.place_unsaid {
            // Une fois par forme donnée, pas à chaque mouvement.
            self.place_unsaid = false;
            say(format!("hardware cursor 64x64 shown at {},{}", at.x, at.y).as_bytes());
        }
        Ok(())
    }

    fn cursor_hide(&mut self) -> Result<(), Fault> {
        gpu::cursor_hide(&mut self.link).map_err(|e| self.failed(&e))
    }
}
