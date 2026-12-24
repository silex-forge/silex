//! La sonde de l'image d'essai : un nom résolu par le serveur DNS reçu du
//! DHCP, puis une connexion TCP vers un serveur d'écho, et l'écho vérifié.

use alloc::vec::Vec;
use core::net::Ipv4Addr;

use tourmaline_stack::{Resolution, Stack, TcpId, TcpState};

/// Octets envoyés au serveur d'écho.
pub const PAYLOAD_BYTES: usize = 4096;
/// Échéance de la sonde entière, depuis son premier pas : 30 s.
const DEADLINE_MS: u64 = 30_000;

/// Les octets envoyés : l'octet `i` vaut `i mod 251`, motif que le serveur
/// d'essai de l'hôte vérifie aussi.
#[must_use]
pub fn payload() -> Vec<u8> {
    (0..PAYLOAD_BYTES)
        .map(|i| u8::try_from(i % 251).unwrap_or(0))
        .collect()
}

/// Ce que la sonde essaie.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Target {
    /// Nom à résoudre.
    pub name: &'static str,
    /// Adresse du serveur d'écho.
    pub address: Ipv4Addr,
    /// Son port.
    pub port: u16,
}

/// Ce que la sonde a constaté, dans l'ordre.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Report {
    /// Le nom a ces adresses.
    Resolved(Vec<Ipv4Addr>),
    /// Le nom n'a pas été résolu.
    NotResolved,
    /// La connexion TCP est ouverte.
    Connected,
    /// Tant d'octets sont revenus, tels qu'envoyés : la sonde a fini.
    Echoed(usize),
    /// La sonde a échoué : pourquoi.
    Failed(&'static str),
}

#[derive(Debug)]
enum State {
    Start,
    Resolving(tourmaline_stack::QueryId),
    Connect,
    Connecting(TcpId),
    Echo(TcpId),
    Done,
}

/// La sonde, menée pas à pas par le service.
#[derive(Debug)]
pub struct Probe {
    target: Target,
    payload: Vec<u8>,
    state: State,
    sent: usize,
    received: usize,
    deadline: Option<u64>,
}

impl Probe {
    /// Sonde vers `target`.
    #[must_use]
    pub fn new(target: Target) -> Self {
        Self {
            target,
            payload: payload(),
            state: State::Start,
            sent: 0,
            received: 0,
            deadline: None,
        }
    }

    fn fail(&mut self, stack: &mut Stack, why: &'static str) -> Option<Report> {
        if let State::Connecting(id) | State::Echo(id) = self.state {
            stack.tcp_abort(id);
        }
        if let State::Resolving(query) = self.state {
            stack.forget_query(query);
        }
        self.state = State::Done;
        Some(Report::Failed(why))
    }

    /// Un pas, à l'instant `now` (ms), une fois l'adresse obtenue ; rend ce
    /// qui vient d'être constaté.
    pub fn poll(&mut self, stack: &mut Stack, now: u64) -> Option<Report> {
        let deadline = *self.deadline.get_or_insert(now.saturating_add(DEADLINE_MS));
        if now > deadline && !matches!(self.state, State::Done) {
            return self.fail(stack, "timeout");
        }
        match self.state {
            State::Start => match stack.resolve(self.target.name) {
                Ok(query) => {
                    self.state = State::Resolving(query);
                    None
                }
                Err(_) => {
                    self.state = State::Connect;
                    Some(Report::NotResolved)
                }
            },
            State::Resolving(query) => match stack.resolution(query) {
                Resolution::Pending => None,
                Resolution::Found(addresses) => {
                    self.state = State::Connect;
                    Some(Report::Resolved(addresses))
                }
                Resolution::NotFound => {
                    self.state = State::Connect;
                    Some(Report::NotResolved)
                }
            },
            State::Connect => match stack.tcp_connect(self.target.address, self.target.port) {
                Ok(id) => {
                    self.state = State::Connecting(id);
                    None
                }
                Err(_) => self.fail(stack, "connection not opened"),
            },
            State::Connecting(id) => match stack.tcp_state(id) {
                TcpState::Connecting => None,
                TcpState::Established => {
                    self.state = State::Echo(id);
                    Some(Report::Connected)
                }
                TcpState::Closing | TcpState::Closed => self.fail(stack, "connection refused"),
            },
            State::Echo(id) => self.echo(stack, id),
            State::Done => None,
        }
    }

    fn echo(&mut self, stack: &mut Stack, id: TcpId) -> Option<Report> {
        if let Some(rest) = self.payload.get(self.sent..)
            && !rest.is_empty()
        {
            match stack.tcp_send(id, rest) {
                Ok(n) => self.sent = self.sent.saturating_add(n),
                Err(_) => return self.fail(stack, "connection lost while sending"),
            }
        }
        let mut buffer = [0_u8; 1024];
        loop {
            let n = match stack.tcp_recv(id, &mut buffer) {
                Ok(0) => break,
                Ok(n) => n,
                Err(_) => return self.fail(stack, "connection lost while receiving"),
            };
            let got = buffer.get(..n).unwrap_or(&[]);
            let end = self.received.saturating_add(n);
            if self.payload.get(self.received..end) != Some(got) {
                return self.fail(stack, "echo differs");
            }
            self.received = end;
        }
        if self.received == self.payload.len() {
            stack.tcp_close(id);
            self.state = State::Done;
            return Some(Report::Echoed(self.received));
        }
        None
    }
}
