//! La sonde HTTPS : une session TLS 1.3 de `tourmaline-tls` vers une
//! adresse et un port donnés, au nom donné ; une fois la poignée de main
//! finie (certificat accepté), une demande `GET /`, puis la réponse lue
//! jusqu'au `close_notify` du serveur. Un certificat refusé est dit tel,
//! avec sa raison.

use alloc::format;
use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec;
use alloc::vec::Vec;
use core::net::Ipv4Addr;

use rustls::pki_types::CertificateDer;
use rustls::{ClientConfig, RootCertStore};
use tourmaline_stack::Stack;
use tourmaline_tls::{
    CrlRefusal, Crypto, MAX_CRLS, RevocationLists, RevocationPolicy, SESSION_HEAP_MAX,
    SecondsClock, TlsError, TlsState, TlsStream, client_config_with_revocation,
    revocation_heap_peak,
};

use crate::http_status;

/// Échéance de la sonde entière, depuis son premier pas : 30 s.
const DEADLINE_MS: u64 = 30_000;
/// Octets de réponse gardés au plus.
const ANSWER_BYTES: usize = 64 * 1024;

/// Octets de listes de révocation que `reseau` prend au plus, toutes
/// ensemble. Mesuré sur l'hôte (essai `tests/memoire.rs`) : faire la
/// configuration demande au tas un pic d'environ 10,6 fois la taille des
/// listes, et en garde 4,7 fois. Le tas de `reseau` fait 4 Mio : avec
/// 256 Kio de liste (pic de 2,8 Mio), `reseau` meurt sous QEMU (scénario
/// `revocation-grande`, 2026-12-23) ; 128 Kio (pic de 1,4 Mio) tiennent.
/// La borne de Tourmaline (4 Mio) ne lui convient pas ; sa règle de mémoire
/// juge celle-ci à la construction ([`LISTS_HEAP_PEAK`]).
pub const MAX_LISTS_BYTES: usize = 128 * 1024;

/// Octets du tas de `reseau`.
pub const HEAP_BYTES: usize = 4 << 20;

/// Le plus haut du tas pour les listes de [`MAX_LISTS_BYTES`], quelle que
/// soit leur forme : la règle de Tourmaline (0.9.2,
/// [`revocation_heap_peak`]) au pire, autant de listes qu'elle en prend et
/// une seule qui fait presque toute la taille. Celle de la 0.9.1, recopiée
/// ici jusqu'à la 0.48.2, était fausse (13 fois la taille, 16 en vérité).
pub const LISTS_HEAP_PEAK: usize = revocation_heap_peak(MAX_CRLS, MAX_LISTS_BYTES, MAX_LISTS_BYTES);

// Les listes et la pire session TLS, comme si elles étaient ensemble :
// trois quarts du tas au plus, le reste à la pile réseau et au service.
const _: () = assert!(LISTS_HEAP_PEAK + SESSION_HEAP_MAX <= HEAP_BYTES / 4 * 3);

/// La demande envoyée.
#[must_use]
pub fn get_request(host: &str) -> Vec<u8> {
    format!("GET / HTTP/1.1\r\nHost: {host}\r\nConnection: close\r\n\r\n").into_bytes()
}

/// Une configuration de client, et combien de listes de révocation la
/// jugent.
#[derive(Debug)]
pub struct Trusted {
    /// La configuration.
    pub config: Arc<ClientConfig>,
    /// Listes gardées : toutes celles données.
    pub kept: usize,
}

/// Pourquoi aucune configuration n'est faite : rien n'est alors servi en
/// HTTPS.
#[derive(Debug, PartialEq)]
pub enum Distrust {
    /// La racine n'est pas un certificat.
    BadRoot,
    /// Aucune liste : la politique stricte ne croirait aucun certificat.
    NoList,
    /// Les listes passent [`MAX_LISTS_BYTES`] ensemble ; aucune n'est lue.
    TooLarge {
        /// Leur taille totale, en octets.
        total: usize,
    },
    /// Des listes refusées à leur entrée : chacune, avec son rang et sa
    /// raison, dans l'ordre.
    Refused(Vec<CrlRefusal>),
    /// `tourmaline-tls` a refusé la configuration.
    Tls(TlsError),
}

/// Une configuration de client qui ne croit que la racine `root` (DER),
/// à l'heure de `clock` (secondes depuis 1970), la cryptographie d'Onyx
/// de `crypto` (faite une fois par processus), et juge la révocation de toute
/// la chaîne retenue par
/// les listes `crls` (DER), sous la politique stricte de Tourmaline 0.9.0 :
/// un maillon qu'aucune liste ne couvre est refusé. Une seule liste
/// refusée, des listes trop grosses ou aucune liste : aucune
/// configuration, donc rien de servi en HTTPS. Seule l'image d'essai s'en
/// sert (sa racine et sa liste) ; l'image livrée n'a aucun client HTTPS.
///
/// # Errors
/// Voir [`Distrust`].
pub fn trusting(
    crypto: &Crypto,
    clock: fn() -> Option<u64>,
    root: &[u8],
    crls: &[&[u8]],
) -> Result<Trusted, Distrust> {
    let mut roots = RootCertStore::empty();
    roots
        .add(CertificateDer::from(root.to_vec()))
        .map_err(|_| Distrust::BadRoot)?;
    if crls.is_empty() {
        return Err(Distrust::NoList);
    }
    let total = crls
        .iter()
        .map(|crl| crl.len())
        .fold(0, usize::saturating_add);
    if total > MAX_LISTS_BYTES {
        return Err(Distrust::TooLarge { total });
    }
    let mut lists = RevocationLists::new(RevocationPolicy::Strict);
    let refused: Vec<CrlRefusal> = crls.iter().filter_map(|crl| lists.add(crl).err()).collect();
    if !refused.is_empty() {
        return Err(Distrust::Refused(refused));
    }
    let config = client_config_with_revocation(crypto, Arc::new(SecondsClock(clock)), roots, lists)
        .map_err(Distrust::Tls)?;
    Ok(Trusted {
        config,
        kept: crls.len(),
    })
}

/// Ce que le journal dit d'un refus de [`trusting`], une ligne par cause.
#[must_use]
pub fn distrust_lines(why: &Distrust) -> Vec<String> {
    const AT: &str = "https probe FAILED";
    match why {
        Distrust::BadRoot => vec![format!("{AT}: test root refused")],
        Distrust::NoList => vec![format!(
            "{AT}: no revocation list, the strict policy trusts no certificate"
        )],
        Distrust::TooLarge { total } => vec![format!(
            "{AT}: revocation lists of {total} bytes, reseau takes {MAX_LISTS_BYTES} at most"
        )],
        Distrust::Refused(refused) => refused
            .iter()
            .map(|r| format!("{AT}: revocation list {} refused ({:?})", r.index, r.reason))
            .collect(),
        Distrust::Tls(tls) => vec![format!("{AT}: configuration refused ({tls:?})")],
    }
}

/// La phrase qu'une application montrera pour un refus de révocation que
/// l'utilisateur ne peut pas deviner ; `None` pour les autres (aucune
/// application ne montre encore un refus HTTPS).
#[must_use]
pub const fn user_text(why: &TlsError) -> Option<&'static str> {
    match why {
        TlsError::RevocationListNotYetValid => Some(
            "La liste de révocation de l'autorité de ce site est datée dans le futur : \
             l'horloge de ce poste est peut-être en retard. La connexion est refusée.",
        ),
        TlsError::RevocationListRefused(_) => Some(
            "Une liste de révocation installée sur ce poste est illisible : \
             c'est une erreur de ce poste, pas du site. Aucune connexion sécurisée \
             n'est possible avant qu'elle soit corrigée.",
        ),
        _ => None,
    }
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

    /// La sonde échoue d'elle-même : la connexion est coupée tout de suite
    /// et sa place rendue, sans attendre le pair.
    fn give_up(&mut self, stack: &mut Stack, why: &'static str) -> Option<HttpsReport> {
        if let Some(stream) = self.stream.as_mut() {
            stream.abort(stack);
        }
        self.done = true;
        Some(HttpsReport::Failed(why))
    }

    fn finish(&mut self, report: HttpsReport) -> Option<HttpsReport> {
        if let Some(stream) = self.stream.as_mut() {
            stream.close();
        }
        self.done = true;
        Some(report)
    }

    /// La place de la connexion est rendue : plus rien à mener.
    #[must_use]
    pub fn is_released(&self) -> bool {
        self.done && self.stream.as_ref().is_none_or(TlsStream::is_released)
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
            return self.give_up(stack, "timeout");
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
                Err(_) => return self.give_up(stack, "connection not opened"),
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
                return self.give_up(stack, "answer too long");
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
