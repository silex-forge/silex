//! La sonde d'Internet : un nom résolu par le serveur DNS reçu du DHCP,
//! une connexion TCP vers la première adresse, une demande `HEAD` et la
//! ligne d'état de la réponse. Elle prouve qu'un échange TCP traverse le
//! lien jusqu'à un serveur hors du réseau local.

use alloc::format;
use alloc::vec::Vec;
use core::net::Ipv4Addr;

use tourmaline_stack::{QueryId, Resolution, Stack, TcpId, TcpState};

/// Échéance de la sonde entière, depuis son premier pas : 30 s.
const DEADLINE_MS: u64 = 30_000;
/// Octets de réponse gardés au plus : la ligne d'état y tient.
const ANSWER_BYTES: usize = 64;

/// La demande envoyée.
#[must_use]
pub fn head_request(host: &str) -> Vec<u8> {
    format!("HEAD / HTTP/1.0\r\nHost: {host}\r\nConnection: close\r\n\r\n").into_bytes()
}

/// Le code d'une ligne d'état HTTP/1.x (`HTTP/1.1 200 …`).
#[must_use]
pub fn http_status(answer: &[u8]) -> Option<u16> {
    let rest = answer
        .strip_prefix(b"HTTP/1.1 ")
        .or_else(|| answer.strip_prefix(b"HTTP/1.0 "))?;
    let digits = rest.get(..3)?;
    if !digits.iter().all(u8::is_ascii_digit) {
        return None;
    }
    digits.iter().try_fold(0_u16, |code, digit| {
        code.checked_mul(10)?
            .checked_add(u16::from(digit.checked_sub(b'0')?))
    })
}

/// Ce que la sonde a constaté, dans l'ordre.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WebReport {
    /// Le nom a cette première adresse.
    Resolved(Ipv4Addr),
    /// La connexion TCP est ouverte.
    Connected,
    /// Le serveur a répondu avec ce code : la sonde a fini.
    Answered(u16),
    /// La sonde a échoué : pourquoi.
    Failed(&'static str),
}

#[derive(Debug)]
enum State {
    Start,
    Resolving(QueryId),
    Connect(Ipv4Addr),
    Connecting(TcpId),
    Asking(TcpId),
    Done,
}

/// La sonde, menée pas à pas par le service.
#[derive(Debug)]
pub struct Web {
    name: &'static str,
    port: u16,
    state: State,
    sent: usize,
    answer: Vec<u8>,
    deadline: Option<u64>,
}

impl Web {
    /// Sonde vers le port `port` de `name`.
    #[must_use]
    pub fn new(name: &'static str, port: u16) -> Self {
        Self {
            name,
            port,
            state: State::Start,
            sent: 0,
            answer: Vec::new(),
            deadline: None,
        }
    }

    fn fail(&mut self, stack: &mut Stack, why: &'static str) -> Option<WebReport> {
        if let State::Connecting(id) | State::Asking(id) = self.state {
            stack.tcp_abort(id);
        }
        if let State::Resolving(query) = self.state {
            stack.forget_query(query);
        }
        self.state = State::Done;
        Some(WebReport::Failed(why))
    }

    /// Un pas, à l'instant `now` (ms), une fois l'adresse obtenue ; rend ce
    /// qui vient d'être constaté.
    pub fn poll(&mut self, stack: &mut Stack, now: u64) -> Option<WebReport> {
        let deadline = *self.deadline.get_or_insert(now.saturating_add(DEADLINE_MS));
        if now > deadline && !matches!(self.state, State::Done) {
            return self.fail(stack, "timeout");
        }
        match self.state {
            State::Start => match stack.resolve(self.name) {
                Ok(query) => {
                    self.state = State::Resolving(query);
                    None
                }
                Err(_) => self.fail(stack, "name not resolved"),
            },
            State::Resolving(query) => match stack.resolution(query) {
                Resolution::Pending => None,
                Resolution::Found(addresses) => match addresses.first() {
                    Some(address) => {
                        self.state = State::Connect(*address);
                        Some(WebReport::Resolved(*address))
                    }
                    None => self.fail(stack, "name not resolved"),
                },
                Resolution::NotFound => self.fail(stack, "name not resolved"),
            },
            State::Connect(address) => match stack.tcp_connect(address, self.port) {
                Ok(id) => {
                    self.state = State::Connecting(id);
                    None
                }
                Err(_) => self.fail(stack, "connection not opened"),
            },
            State::Connecting(id) => match stack.tcp_state(id) {
                TcpState::Connecting => None,
                TcpState::Established => {
                    self.state = State::Asking(id);
                    Some(WebReport::Connected)
                }
                TcpState::Closing | TcpState::Closed => self.fail(stack, "connection refused"),
            },
            State::Asking(id) => self.ask(stack, id),
            State::Done => None,
        }
    }

    fn ask(&mut self, stack: &mut Stack, id: TcpId) -> Option<WebReport> {
        let request = head_request(self.name);
        if let Some(rest) = request.get(self.sent..)
            && !rest.is_empty()
        {
            match stack.tcp_send(id, rest) {
                Ok(n) => self.sent = self.sent.saturating_add(n),
                Err(_) => return self.fail(stack, "connection lost while sending"),
            }
        }
        let mut buffer = [0_u8; ANSWER_BYTES];
        let room = ANSWER_BYTES.saturating_sub(self.answer.len());
        match stack.tcp_recv(id, buffer.get_mut(..room).unwrap_or(&mut [])) {
            Ok(n) => self
                .answer
                .extend_from_slice(buffer.get(..n).unwrap_or(&[])),
            Err(_) => return self.fail(stack, "connection lost while receiving"),
        }
        if self.answer.len() < 12 && !self.answer.contains(&b'\n') {
            return None;
        }
        match http_status(&self.answer) {
            Some(code) => {
                stack.tcp_close(id);
                self.state = State::Done;
                Some(WebReport::Answered(code))
            }
            None => self.fail(stack, "not an http answer"),
        }
    }
}
