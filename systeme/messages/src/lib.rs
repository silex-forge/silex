//! Les messages de Basalte vus par les processus de Silex.
//!
//! Un message porte quatre mots et, dans le tampon de messages du fil (une
//! page qu'`init` projette pour la vie du processus), 256 octets au plus.
//! Ce module est le seul endroit des processus `reglagesd`, `reseau` et
//! `bureau` qui lit et écrit ces octets :
//!
//! - [`FilesWire`] : le point d'appel d'un service de fichiers d'Ardoise
//!   (`ardoise_proto::Link`) ;
//! - [`BytesWire`] : un protocole d'octets envoyé à un service
//!   (`silex_pilotes::octets::Wire`) ;
//! - [`Received`], [`receive_bytes`] et [`reply_bytes`] : le côté service
//!   d'un protocole d'octets.
#![no_std]

extern crate alloc;

use alloc::vec::Vec;

use basalte_abi::{BUFFER_DATA, MESSAGE_MAX_BYTES};
use basalte_sys::{
    Error, INFO_NOTIFICATION, Message, call, call_until, message_info, receive, reply,
};
use silex_pilotes::octets::{Unanswered, Wire};

/// Octets d'un message, au plus.
pub const MAX_BYTES: usize = MESSAGE_MAX_BYTES as usize;

/// Le tampon de messages du fil.
#[derive(Clone, Copy, Debug)]
pub struct Buffer {
    page: u64,
}

impl Buffer {
    /// La page du tampon de messages, telle que le mot de départ la donne
    /// (`StartWord::messages`) ; `None` sans elle.
    #[must_use]
    pub const fn new(page: u64) -> Option<Self> {
        if page == 0 { None } else { Some(Self { page }) }
    }

    /// Écrit au plus [`MAX_BYTES`] octets au début de la zone des données.
    pub fn put(&self, bytes: &[u8]) -> usize {
        let bytes = bytes.get(..MAX_BYTES).unwrap_or(bytes);
        for (offset, byte) in (BUFFER_DATA..).zip(bytes) {
            // SAFETY: au plus 256 octets à partir de `BUFFER_DATA`, dans la
            // page du tampon de messages qu'`init` a projetée en lecture et
            // écriture pour la vie du processus ; seul ce fil y écrit, hors
            // de tout appel au noyau.
            unsafe { ((self.page + offset) as *mut u8).write_volatile(*byte) };
        }
        bytes.len()
    }

    /// Remet à zéro toute la zone des données : rien d'un message (une
    /// phrase secrète) n'y reste après lui.
    pub fn wipe(&self) {
        self.put(&[0; MAX_BYTES]);
    }

    /// Ajoute à `out` les `len` premiers octets de la zone des données
    /// (au plus [`MAX_BYTES`]). La place est réservée d'avance : `out` ne
    /// grandit pas octet par octet en laissant au tas, sans effacement, des
    /// copies partielles du message.
    pub fn take(&self, len: usize, out: &mut Vec<u8>) {
        let len = len.min(MAX_BYTES);
        out.reserve(len);
        for offset in (BUFFER_DATA..).take(len) {
            // SAFETY: même page, lue hors de tout appel au noyau.
            out.push(unsafe { ((self.page + offset) as *const u8).read_volatile() });
        }
    }

    /// Copie dans `out` les premiers octets de la zone des données, au plus
    /// `len`, [`MAX_BYTES`] et la longueur de `out`, sans copie de travail ;
    /// rend le nombre d'octets copiés.
    pub fn take_into(&self, len: usize, out: &mut [u8]) -> usize {
        let len = len.min(MAX_BYTES).min(out.len());
        for (offset, to) in (BUFFER_DATA..).zip(out.iter_mut().take(len)) {
            // SAFETY: même page, lue hors de tout appel au noyau.
            *to = unsafe { ((self.page + offset) as *const u8).read_volatile() };
        }
        len
    }
}

/// Longueur des données d'un message : bits 0 à 8 du mot `info`.
#[must_use]
pub const fn data_len(info: u64) -> usize {
    (info & 0x1FF) as usize
}

/// Étiquette du protocole : bits 16 à 47 du mot `info`.
#[must_use]
pub const fn label_of(info: u64) -> u32 {
    (info >> 16) as u32
}

/// Le point d'appel vers un service de fichiers d'Ardoise (modèle :
/// `FsLink` d'`ardoise-rt`).
#[derive(Clone, Copy, Debug)]
pub struct FilesWire {
    /// Le tampon de messages du fil.
    pub buffer: Buffer,
    /// Point d'appel du service.
    pub endpoint: u64,
}

impl ardoise_proto::Link for FilesWire {
    type Error = Error;

    fn call(
        &mut self,
        words: [u64; 4],
        data: &[u8],
        reply: &mut [u8; ardoise_proto::DATA_MAX],
    ) -> Result<([u64; 4], usize), Error> {
        let data = data.get(..ardoise_proto::DATA_MAX).unwrap_or(data);
        let len = self.buffer.put(data);
        let info = message_info(len as u64, 0, ardoise_proto::LABEL, false);
        let answer = call(self.endpoint, info, words).inspect_err(|_| self.buffer.wipe())?;
        // Copiée droit dans `reply` (le tampon du client d'Ardoise, qu'il
        // efface lui-même après une demande à secret) : pas de copie de
        // travail. Rien d'une demande ni d'une réponse (une phrase secrète,
        // une clé de secours, le contenu d'un fichier privé) ne reste dans
        // le tampon du fil.
        let len = self.buffer.take_into(data_len(answer.info), reply);
        self.buffer.wipe();
        Ok((answer.words, len))
    }
}

/// Un protocole d'octets envoyé à un service.
#[derive(Clone, Copy, Debug)]
pub struct BytesWire {
    /// Le tampon de messages du fil.
    pub buffer: Buffer,
    /// Point d'appel du service.
    pub endpoint: u64,
}

impl BytesWire {
    /// Comme [`Wire::exchange`], jusqu'à `deadline` (ns de l'horloge
    /// monotone) : un service muet est alors [`Unanswered`], et sa réponse
    /// tardive est refusée par le noyau.
    ///
    /// # Errors
    /// [`Unanswered`] : pas de réponse, ou pas à temps.
    pub fn exchange_until(
        &mut self,
        label: u32,
        request: &[u8],
        out: &mut Vec<u8>,
        deadline: u64,
    ) -> Result<(), Unanswered> {
        let page = self.buffer.page;
        self.send(label, request, out, |endpoint, info| {
            // SAFETY: `page` est le tampon de messages de ce fil, projeté en
            // écriture par `init` pour la vie du processus ([`Buffer`]).
            unsafe { call_until(page, endpoint, info, [0; 4], deadline) }
        })
    }

    fn send(
        &self,
        label: u32,
        request: &[u8],
        out: &mut Vec<u8>,
        call: impl FnOnce(u64, u64) -> Result<Message, Error>,
    ) -> Result<(), Unanswered> {
        let len = self.buffer.put(request);
        let info = message_info(len as u64, 0, label, false);
        let answer = call(self.endpoint, info).map_err(|_| Unanswered);
        out.clear();
        if let Ok(answer) = answer {
            self.buffer.take(data_len(answer.info), out);
        }
        // Rien d'un message (une phrase secrète) ne reste dans le tampon.
        self.buffer.wipe();
        answer.map(|_| ())
    }
}

impl Wire for BytesWire {
    fn exchange(
        &mut self,
        label: u32,
        request: &[u8],
        out: &mut Vec<u8>,
    ) -> Result<(), Unanswered> {
        self.send(label, request, out, |endpoint, info| {
            call(endpoint, info, [0; 4])
        })
    }
}

/// Une demande reçue par un service.
#[derive(Debug)]
pub struct Received {
    /// L'étiquette de la poignée de l'appelant (son rang au manifeste).
    pub caller: u64,
    /// L'étiquette du protocole.
    pub label: u32,
    /// Les octets joints.
    pub bytes: Vec<u8>,
}

/// La prochaine demande sur `endpoint`, attendue jusqu'à `deadline` (ns de
/// l'horloge monotone, `u64::MAX` : sans fin) ; `None` à l'échéance, sur un
/// réveil par notification ou un refus du noyau.
#[must_use]
pub fn receive_bytes(buffer: Buffer, endpoint: u64, deadline: u64) -> Option<Received> {
    let message = receive(endpoint, deadline).ok()?;
    if message.info & INFO_NOTIFICATION != 0 {
        return None;
    }
    let mut bytes = Vec::new();
    buffer.take(data_len(message.info), &mut bytes);
    Some(Received {
        caller: message.label,
        label: label_of(message.info),
        bytes,
    })
}

/// Répond `bytes` (au plus [`MAX_BYTES`]) sous `label` à la dernière
/// demande reçue ; la demande est d'abord effacée du tampon. Un appelant
/// mort entre-temps n'attend plus : le refus est ignoré.
pub fn reply_bytes(buffer: Buffer, label: u32, bytes: &[u8]) {
    buffer.wipe();
    let len = buffer.put(bytes);
    let _ = reply(message_info(len as u64, 0, label, false), [0; 4]);
}
