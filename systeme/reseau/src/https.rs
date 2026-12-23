//! La sonde HTTPS : une session TLS 1.3 de `tourmaline-tls` vers une
//! adresse et un port donnés, au nom donné ; une fois la poignée de main
//! finie (certificat accepté), une demande `GET /`, puis la réponse lue
//! jusqu'au `close_notify` du serveur. Un certificat refusé est dit tel,
//! avec sa raison.

use alloc::format;
use alloc::sync::Arc;
use alloc::vec::Vec;
use core::net::Ipv4Addr;

use onyx_rustls::SharedEntropy;
use rustls::pki_types::CertificateDer;
use rustls::{ClientConfig, RootCertStore};
use tourmaline_stack::Stack;
use tourmaline_tls::{
    CrlError, MissingStatus, RevocationLists, SecondsClock, TlsError, TlsState, TlsStream,
    client_config_with_revocation,
};

use crate::http_status;

/// Échéance de la sonde entière, depuis son premier pas : 30 s.
const DEADLINE_MS: u64 = 30_000;
/// Octets de réponse gardés au plus.
const ANSWER_BYTES: usize = 64 * 1024;

/// La demande envoyée.
#[must_use]
pub fn get_request(host: &str) -> Vec<u8> {
    format!("GET / HTTP/1.1\r\nHost: {host}\r\nConnection: close\r\n\r\n").into_bytes()
}

/// Une configuration de client, et ce qu'il est advenu des listes de
/// révocation données.
#[derive(Debug)]
pub struct Trusted {
    /// La configuration.
    pub config: Arc<ClientConfig>,
    /// Listes gardées.
    pub kept: usize,
    /// Pourquoi chaque liste écartée l'a été, dans l'ordre.
    pub refused: Vec<CrlError>,
}

/// Une configuration de client qui ne croit que la racine `root` (DER),
/// à l'heure de `clock` (secondes depuis 1970), la cryptographie d'Onyx
/// tirée de `entropy`, et juge la révocation de toute la chaîne par les
/// listes `crls` (DER, Tourmaline 0.8.0). Une liste illisible est écartée
/// et dite, les autres restent. Un certificat qu'aucune liste ne couvre
/// est accepté (`MissingStatus::Accept`) : Silex ne tient pas encore à
/// jour les listes des autorités publiques.
///
/// # Errors
/// [`TlsError::BadCertificate`] si `root` n'est pas un certificat ;
/// celles de `client_config_with_revocation`.
pub fn trusting(
    entropy: &'static dyn SharedEntropy,
    clock: fn() -> Option<u64>,
    root: &[u8],
    crls: &[&[u8]],
) -> Result<Trusted, TlsError> {
    let mut roots = RootCertStore::empty();
    roots
        .add(CertificateDer::from(root.to_vec()))
        .map_err(|_| TlsError::BadCertificate)?;
    let mut lists = RevocationLists::new(MissingStatus::Accept);
    let mut refused = Vec::new();
    let mut kept = 0;
    for crl in crls {
        match lists.add(crl) {
            Ok(()) => kept += 1,
            Err(why) => refused.push(why),
        }
    }
    let config =
        client_config_with_revocation(entropy, Arc::new(SecondsClock(clock)), roots, lists)?;
    Ok(Trusted {
        config,
        kept,
        refused,
    })
}

/// Où la sonde va.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HttpsTarget {
    /// Adresse du serveur.
    pub address: Ipv4Addr,
    /// Son port.
    pub port: u16,
    /// Le nom demandé (SNI), que le certificat doit porter.
    pub name: &'static str,
}

/// Ce que la sonde a constaté, dans l'ordre.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HttpsReport {
    /// Poignée de main finie, certificat accepté : la demande part.
    Open,
    /// La réponse entière est lue : la sonde a fini.
    Answered {
        /// Code de la ligne d'état.
        status: u16,
        /// Le corps, après l'en-tête.
        body: Vec<u8>,
    },
    /// La session TLS a échoué (certificat refusé, alerte…) : la sonde a
    /// fini.
    Refused(TlsError),
    /// La sonde a échoué hors de TLS : pourquoi.
    Failed(&'static str),
}

/// La sonde, menée pas à pas par le service.
#[derive(Debug)]
pub struct Https {
    target: HttpsTarget,
    config: Arc<ClientConfig>,
    stream: Option<TlsStream>,
    open: bool,
    answer: Vec<u8>,
    deadline: Option<u64>,
    done: bool,
}

impl Https {
    /// Sonde vers `target`, avec la configuration `config`.
    #[must_use]
    pub fn new(target: HttpsTarget, config: Arc<ClientConfig>) -> Self {
        Self {
            target,
            config,
            stream: None,
            open: false,
            answer: Vec::new(),
            deadline: None,
            done: false,
        }
    }

    fn finish(&mut self, report: HttpsReport) -> Option<HttpsReport> {
        if let Some(stream) = self.stream.as_mut() {
            stream.close();
        }
        self.done = true;
        Some(report)
    }

    /// Un pas, à l'instant `now` (ms), une fois l'adresse obtenue ; rend ce
    /// qui vient d'être constaté.
    pub fn poll(&mut self, stack: &mut Stack, now: u64) -> Option<HttpsReport> {
        if self.done {
            // La fermeture (`close_notify`, FIN) finit de partir.
            if let Some(stream) = self.stream.as_mut() {
                stream.poll(stack);
            }
            return None;
        }
        let deadline = *self.deadline.get_or_insert(now.saturating_add(DEADLINE_MS));
        if now > deadline {
            return self.finish(HttpsReport::Failed("timeout"));
        }
        if self.stream.is_none() {
            match TlsStream::connect(
                stack,
                self.target.address,
                self.target.port,
                Arc::clone(&self.config),
                self.target.name,
            ) {
                Ok(stream) => self.stream = Some(stream),
                // Pas de place (`MAX_TCP` connexions, dont les fermées qui
                // finissent de se fermer) : réessayé au pas suivant,
                // jusqu'à l'échéance.
                Err(_) if now < deadline => return None,
                Err(_) => return self.finish(HttpsReport::Failed("connection not opened")),
            }
        }
        let stream = self.stream.as_mut()?;
        stream.poll(stack);
        let mut buffer = [0_u8; 1024];
        loop {
            let n = stream.read(&mut buffer);
            if n == 0 {
                break;
            }
            if self.answer.len().saturating_add(n) > ANSWER_BYTES {
                return self.finish(HttpsReport::Failed("answer too long"));
            }
            self.answer
                .extend_from_slice(buffer.get(..n).unwrap_or(&[]));
        }
        match stream.state() {
            TlsState::Connecting | TlsState::Handshaking => None,
            TlsState::Open if !self.open => {
                self.open = true;
                stream.write(&get_request(self.target.name));
                stream.poll(stack);
                Some(HttpsReport::Open)
            }
            TlsState::Open => None,
            TlsState::Closed => {
                let report = answered(&self.answer);
                self.finish(report)
            }
            TlsState::Failed(error) => self.finish(HttpsReport::Refused(error)),
        }
    }
}

/// La réponse entière : ligne d'état et corps.
fn answered(answer: &[u8]) -> HttpsReport {
    let Some(status) = http_status(answer) else {
        return HttpsReport::Failed("not an http answer");
    };
    let Some(end) = answer.windows(4).position(|w| w == b"\r\n\r\n") else {
        return HttpsReport::Failed("http header without end");
    };
    HttpsReport::Answered {
        status,
        body: answer.get(end.saturating_add(4)..).unwrap_or(&[]).to_vec(),
    }
}
