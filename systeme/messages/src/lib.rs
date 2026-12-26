//! Les messages de Basalte vus par les processus de Silex.
//!
//! Un message porte quatre mots et, dans le tampon de messages du fil (une
//! page qu'`init` projette pour la vie du processus), 256 octets au plus.
//! Ce module est le seul endroit des processus `reglagesd`, `reseau` et
//! `bureau` qui lit et écrit ces octets :
//!
//! - [`FilesWire`] : le point d'appel d'un service de fichiers d'Ardoise
//!   (`ardoise_proto::Link`) ; [`FilesWireUntil`], à échéance ;
//!   [`FilesWireWithin`], à échéance renouvelée ;
//! - [`BytesWire`] : un protocole d'octets envoyé à un service
//!   (`silex_pilotes::octets::Wire`, `silex_pilotes::shell::Timed`) ;
//! - [`Received`], [`receive_bytes`] et [`reply_bytes`] : le côté service
//!   d'un protocole d'octets ; [`receive_with_handle`] et
//!   [`reply_with_handle`] quand une poignée voyage avec lui ;
//! - [`call_words`], [`receive_words`] et [`reply_words`] : un protocole de
//!   quatre mots, une poignée au plus dans chaque sens.
#![no_std]

extern crate alloc;

use alloc::vec::Vec;

use basalte_abi::{BUFFER_ACCEPT, BUFFER_DATA, BUFFER_HANDLES, BUFFER_RIGHTS, MESSAGE_MAX_BYTES};
use basalte_sys::{
    Error, INFO_NOTIFICATION, Message, Rights, call, call_until, clock_now, handle_close,
    message_info, receive, reply,
};
use silex_pilotes::octets::{Unanswered, Wire};
use silex_pilotes::rendu::Missed;
use silex_pilotes::shell::Timed;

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

    /// Écrit `bytes` à l'octet `at` de la page : les champs du tampon qui
    /// suivent les données (poignées, droits, acceptation).
    fn write(&self, at: u64, bytes: &[u8]) {
        for (offset, byte) in (at..).zip(bytes) {
            // SAFETY: les champs écrits (`BUFFER_HANDLES`, `BUFFER_RIGHTS`,
            // `BUFFER_ACCEPT`, 8 octets au plus) sont dans la page du
            // tampon, comme pour `put`.
            unsafe { ((self.page + offset) as *mut u8).write_volatile(*byte) };
        }
    }

    /// La première poignée installée par le dernier message reçu.
    fn first_handle(&self) -> u32 {
        // SAFETY: mot aligné de la page du tampon, lu hors de tout appel au
        // noyau.
        unsafe { ((self.page + BUFFER_HANDLES) as *const u32).read_volatile() }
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

impl FilesWire {
    fn send(
        self,
        data: &[u8],
        reply: &mut [u8; ardoise_proto::DATA_MAX],
        call: impl FnOnce(u64, u64) -> Result<Message, Error>,
    ) -> Result<([u64; 4], usize), Error> {
        let data = data.get(..ardoise_proto::DATA_MAX).unwrap_or(data);
        let len = self.buffer.put(data);
        let info = message_info(len as u64, 0, ardoise_proto::LABEL, false);
        let answer = call(self.endpoint, info).inspect_err(|_| self.buffer.wipe())?;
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

impl ardoise_proto::Link for FilesWire {
    type Error = Error;

    fn call(
        &mut self,
        words: [u64; 4],
        data: &[u8],
        reply: &mut [u8; ardoise_proto::DATA_MAX],
    ) -> Result<([u64; 4], usize), Error> {
        self.send(data, reply, |endpoint, info| call(endpoint, info, words))
    }
}

/// Comme [`FilesWire`], jusqu'à `deadline` (ns de l'horloge monotone) : pour
/// un service que d'autres attendent.
#[derive(Clone, Copy, Debug)]
pub struct FilesWireUntil {
    /// Le tampon et le point d'appel.
    pub wire: FilesWire,
    /// Échéance de tous ses appels.
    pub deadline: u64,
}

impl ardoise_proto::Link for FilesWireUntil {
    type Error = Error;

    fn call(
        &mut self,
        words: [u64; 4],
        data: &[u8],
        reply: &mut [u8; ardoise_proto::DATA_MAX],
    ) -> Result<([u64; 4], usize), Error> {
        let (page, deadline) = (self.wire.buffer.page, self.deadline);
        self.wire.send(data, reply, |endpoint, info| {
            // SAFETY: `page` est le tampon de messages de ce fil, projeté en
            // écriture par `init` pour la vie du processus ([`Buffer`]).
            unsafe { call_until(page, endpoint, info, words, deadline) }
        })
    }
}

/// Comme [`FilesWire`], chaque appel attendu au plus ce que `wait` rend pour
/// ses mots et ses données au moment de le faire (ns).
#[derive(Clone, Copy, Debug)]
pub struct FilesWireWithin<F> {
    /// Le tampon et le point d'appel.
    pub wire: FilesWire,
    /// Ce que l'appel qui part attend, au plus.
    pub wait: F,
}

impl<F: Fn([u64; 4], &[u8]) -> u64> ardoise_proto::Link for FilesWireWithin<F> {
    type Error = Error;

    fn call(
        &mut self,
        words: [u64; 4],
        data: &[u8],
        reply: &mut [u8; ardoise_proto::DATA_MAX],
    ) -> Result<([u64; 4], usize), Error> {
        // Sans horloge, rien ne part : un refus d'avant l'envoi, à ne pas
        // confondre avec une réponse perdue.
        let now = clock_now(0).map_err(|_| Error::NotSupported)?;
        let deadline = now.saturating_add((self.wait)(words, data));
        FilesWireUntil {
            wire: self.wire,
            deadline,
        }
        .call(words, data, reply)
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

/// Comme [`BytesWire`], chaque appel attendu au plus ce que `wait` rend au
/// moment de le faire (ns).
///
/// `wait` rend aussi un repos (ns) : après un silence, les appels suivants
/// échouent aussitôt pendant ce temps. Une page qui en fait vingt n'attend
/// ainsi qu'une fois un service occupé.
#[derive(Clone, Debug)]
pub struct BytesWireWithin<F> {
    /// Le tampon et le point d'appel.
    pub wire: BytesWire,
    /// Attente et repos.
    pub wait: F,
    /// Fin du repos (ns de l'horloge monotone).
    pub resting: u64,
}

impl<F: Fn() -> (u64, u64)> Wire for BytesWireWithin<F> {
    fn exchange(
        &mut self,
        label: u32,
        request: &[u8],
        out: &mut Vec<u8>,
    ) -> Result<(), Unanswered> {
        let now = clock_now(0).map_err(|_| Unanswered)?;
        let (wait, rest) = (self.wait)();
        if rest > 0 && now < self.resting {
            return Err(Unanswered);
        }
        let answer = self
            .wire
            .exchange_until(label, request, out, now.saturating_add(wait));
        if answer.is_err() {
            self.resting = now.saturating_add(wait).saturating_add(rest);
        }
        answer
    }
}

impl Timed for BytesWire {
    /// Sans horloge, aucune attente.
    fn exchange_within(
        &mut self,
        label: u32,
        request: &[u8],
        reply: &mut Vec<u8>,
        wait: u64,
    ) -> Result<(), Unanswered> {
        let deadline = clock_now(0).unwrap_or(0).saturating_add(wait);
        self.exchange_until(label, request, reply, deadline)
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
/// mort entre-temps, ou dont l'échéance est passée, n'attend plus : faux,
/// la réponse n'est pas partie.
pub fn reply_bytes(buffer: Buffer, label: u32, bytes: &[u8]) -> bool {
    buffer.wipe();
    let len = buffer.put(bytes);
    reply(message_info(len as u64, 0, label, false), [0; 4]).is_ok()
}

/// Comme [`receive_bytes`], en acceptant une poignée jointe à la demande :
/// elle est rendue à part et l'appelant en répond (la garder ou la fermer).
#[must_use]
pub fn receive_with_handle(
    buffer: Buffer,
    endpoint: u64,
    deadline: u64,
) -> Option<(Received, Option<u64>)> {
    buffer.write(BUFFER_ACCEPT, &1_u64.to_le_bytes());
    let message = receive(endpoint, deadline).ok()?;
    if message.info & INFO_NOTIFICATION != 0 {
        return None;
    }
    let mut bytes = Vec::new();
    buffer.take(data_len(message.info), &mut bytes);
    let handle = (message.info >> 9 & 7 != 0).then(|| u64::from(buffer.first_handle()));
    Some((
        Received {
            caller: message.label,
            label: label_of(message.info),
            bytes,
        },
        handle,
    ))
}

/// Comme [`reply_bytes`], `handle` jointe avec les droits `rights` ; faux si
/// la réponse n'est pas partie : la poignée est alors restée ici.
pub fn reply_with_handle(
    buffer: Buffer,
    label: u32,
    bytes: &[u8],
    handle: u64,
    rights: Rights,
) -> bool {
    buffer.wipe();
    let len = buffer.put(bytes);
    // Une poignée qui ne tient pas dans 32 bits n'existe pas : 0 est refusé.
    let handle = u32::try_from(handle).unwrap_or(0);
    buffer.write(BUFFER_HANDLES, &handle.to_le_bytes());
    buffer.write(BUFFER_RIGHTS, &rights.bits().to_le_bytes());
    reply(message_info(len as u64, 1, label, false), [0; 4]).is_ok()
}

/// Pourquoi un appel n'a pas de réponse. Seul [`Error::PeerClosed`] dit que
/// plus personne ne reçoit.
fn missed(error: Error) -> Missed {
    match error {
        Error::TimedOut => Missed::Late,
        Error::PeerClosed => Missed::Gone,
        _ => Missed::Refused,
    }
}

/// Les poignées jointes à un message : bits 9 à 11 du mot `info`.
const fn joined(info: u64) -> bool {
    info >> 9 & 7 != 0
}

/// Appelle `endpoint` avec quatre mots, `given` jointe (elle est à celui qui
/// reçoit, ou fermée ici si l'appel n'est pas parti), la réponse attendue
/// `wait` ns au plus. Une poignée n'est acceptée que si `accept`.
///
/// # Errors
/// [`Missed`].
pub fn call_words(
    buffer: Buffer,
    endpoint: u64,
    label: u32,
    words: [u64; 4],
    given: Option<(u64, Rights)>,
    accept: bool,
    wait: u64,
) -> Result<([u64; 4], Option<u64>), Missed> {
    let close = |given: Option<(u64, Rights)>| {
        if let Some((handle, _)) = given {
            // Partie avec le message, elle n'existe plus ici : le noyau numérote
            // chaque poignée, il n'en ferme jamais une autre.
            let _ = handle_close(handle);
        }
    };
    let Ok(now) = clock_now(0) else {
        close(given);
        return Err(Missed::Late);
    };
    if let Some((handle, rights)) = given {
        // Une poignée qui ne tient pas dans 32 bits n'existe pas : 0 est refusé.
        let handle = u32::try_from(handle).unwrap_or(0);
        buffer.write(BUFFER_HANDLES, &handle.to_le_bytes());
        buffer.write(BUFFER_RIGHTS, &rights.bits().to_le_bytes());
    }
    buffer.write(BUFFER_ACCEPT, &u64::from(accept).to_le_bytes());
    let info = message_info(0, u64::from(given.is_some()), label, false);
    let deadline = now.saturating_add(wait);
    // SAFETY: `page` est le tampon de messages de ce fil, projeté en écriture
    // par `init` pour la vie du processus ([`Buffer`]).
    let answer = unsafe { call_until(buffer.page, endpoint, info, words, deadline) };
    buffer.write(BUFFER_ACCEPT, &0_u64.to_le_bytes());
    match answer {
        Ok(answer) => {
            let handle = joined(answer.info).then(|| u64::from(buffer.first_handle()));
            Ok((answer.words, handle))
        }
        Err(error) => {
            close(given);
            Err(missed(error))
        }
    }
}

/// Une demande de quatre mots reçue par un service.
#[derive(Clone, Copy, Debug)]
pub struct Asked {
    /// L'étiquette du protocole.
    pub label: u32,
    /// Ses mots.
    pub words: [u64; 4],
    /// Des octets l'accompagnaient : elle n'est pas de ces protocoles.
    pub bytes: bool,
    /// La poignée jointe : à qui reçoit d'en répondre.
    pub handle: Option<u64>,
}

/// La prochaine demande sur `endpoint`, comme [`receive_with_handle`].
#[must_use]
pub fn receive_words(buffer: Buffer, endpoint: u64, deadline: u64) -> Option<Asked> {
    buffer.write(BUFFER_ACCEPT, &1_u64.to_le_bytes());
    let message = receive(endpoint, deadline).ok()?;
    if message.info & INFO_NOTIFICATION != 0 {
        return None;
    }
    Some(Asked {
        label: label_of(message.info),
        words: message.words,
        bytes: data_len(message.info) != 0,
        handle: joined(message.info).then(|| u64::from(buffer.first_handle())),
    })
}

/// Répond quatre mots, `given` jointe ; faux si la réponse n'est pas partie :
/// la poignée est alors restée ici.
pub fn reply_words(
    buffer: Buffer,
    label: u32,
    words: [u64; 4],
    given: Option<(u64, Rights)>,
) -> bool {
    if let Some((handle, rights)) = given {
        let handle = u32::try_from(handle).unwrap_or(0);
        buffer.write(BUFFER_HANDLES, &handle.to_le_bytes());
        buffer.write(BUFFER_RIGHTS, &rights.bits().to_le_bytes());
    }
    reply(
        message_info(0, u64::from(given.is_some()), label, false),
        words,
    )
    .is_ok()
}
