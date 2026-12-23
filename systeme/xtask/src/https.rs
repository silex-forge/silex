//! Les serveurs HTTPS de l'hôte, pour les scénarios du réseau et de la
//! révocation : quatre ports d'écoute sur 127.0.0.1, que l'émulateur fait
//! suivre de 10.0.2.100:443, 444, 445 et 446 —
//!
//! - la page : certificat valable de l'autorité d'essai (celle dont
//!   l'image d'essai porte la racine), au nom `essai.silex` ; elle porte un
//!   jeton tiré pour la partie, que la sonde doit écrire au journal ;
//! - un certificat expiré de la même autorité ;
//! - un certificat valable d'une autre autorité, tirée pour la partie ;
//! - un certificat valable de l'autorité d'essai, que sa liste de
//!   révocation (dans l'image d'essai) révoque ([`REVOKED_SERIAL`]).
//!
//! Chaque serveur garde ce qu'il a vu, pour que le scénario juge aussi
//! l'autre bout : connexions, poignée de main finie, demande reçue, alerte
//! du client qui refuse.

use std::io::{self, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use onyx_rustls::SharedEntropy;
use silex_pki_essai::{Authority, EXPIRED, REVOKED_SERIAL, Responder, Served, URANDOM, VALID};

use crate::build;

/// Le nom que portent les certificats (et que la sonde demande).
pub const NAME: &str = "essai.silex";
/// Début du corps de la page ; le jeton de la partie suit.
pub const BODY_PREFIX: &str = "silex https test token ";
/// Serveurs.
pub const SERVERS: usize = 4;
/// Les alertes que le client doit envoyer en refusant les trois mauvais
/// certificats (RFC 8446, § 6.2), vues par `rustls` côté serveur.
const REFUSALS: [(usize, &str, &str); 3] = [
    (1, "expiré", "AlertReceived(CertificateExpired)"),
    (2, "d'une autre autorité", "AlertReceived(UnknownCA)"),
    (3, "révoqué", "AlertReceived(CertificateRevoked)"),
];
/// Nom de l'autre autorité.
pub const STRANGER: &str = "Autre autorite d'essai";
/// Délai d'une lecture, au-delà duquel une connexion est abandonnée.
const READ_TIMEOUT: Duration = Duration::from_secs(60);

/// Ce que les serveurs doivent avoir vu à la fin d'un scénario.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Judge {
    /// La page servie, les trois mauvais certificats refusés
    /// ([`HttpsServers::check`]).
    Served,
    /// Aucune connexion : la sonde ne devait rien demander.
    Untouched,
    /// Politique stricte sans liste pour l'émetteur : la page et le
    /// révoqué refusés comme d'une autorité inconnue, l'expiré et l'autre
    /// autorité comme d'habitude ([`HttpsServers::unknown_status`]).
    Unknown,
}

/// L'alerte du client qui ne peut juger la révocation (politique stricte).
const UNKNOWN_STATUS: &str = "AlertReceived(UnknownCA)";

/// Ce qu'un serveur a vu.
#[derive(Debug, Default, Clone)]
struct Seen {
    connections: usize,
    handshaken: bool,
    request: Vec<u8>,
    /// L'alerte reçue du client, telle que `rustls` la nomme.
    alert: Option<String>,
}

/// Les quatre serveurs.
pub struct HttpsServers {
    ports: [u16; SERVERS],
    token: String,
    seen: [Arc<Mutex<Seen>>; SERVERS],
}

impl HttpsServers {
    /// Ouvre les quatre serveurs ; l'autorité d'essai est celle de
    /// `target/silex/tls` (tirée si elle n'y est pas).
    pub fn start() -> io::Result<Self> {
        let authority = build::test_authority()?;
        let stranger = Authority::named(STRANGER);
        let mut bytes = [0u8; 8];
        URANDOM
            .fill(&mut bytes)
            .map_err(|_| io::Error::other("/dev/urandom illisible"))?;
        let token: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
        let body = format!("{BODY_PREFIX}{token}\n");
        let served = [
            authority.issue(NAME, VALID),
            authority.issue(NAME, EXPIRED),
            stranger.issue(NAME, VALID),
            authority.issue_numbered(NAME, VALID, &REVOKED_SERIAL),
        ];
        let mut ports = [0; SERVERS];
        let seen: [Arc<Mutex<Seen>>; SERVERS] = Default::default();
        for ((served, port), seen) in served.into_iter().zip(&mut ports).zip(&seen) {
            let listener = TcpListener::bind("127.0.0.1:0")?;
            *port = listener.local_addr()?.port();
            let seen = Arc::clone(seen);
            let body = body.clone();
            thread::spawn(move || {
                for stream in listener.incoming().flatten() {
                    let (served, body, seen) = (served.clone(), body.clone(), Arc::clone(&seen));
                    thread::spawn(move || serve(stream, &served, &body, &seen));
                }
            });
        }
        Ok(Self { ports, token, seen })
    }

    /// Ports d'écoute : la page, l'expiré, l'autre autorité, le révoqué.
    pub fn ports(&self) -> [u16; SERVERS] {
        self.ports
    }

    /// Le jeton que porte la page.
    pub fn token(&self) -> &str {
        &self.token
    }

    fn seen(&self, index: usize) -> Seen {
        self.seen[index]
            .lock()
            .map_or_else(|e| e.into_inner().clone(), |s| s.clone())
    }

    /// Aucun serveur n'a reçu de connexion : la sonde ne devait rien
    /// demander (liste de révocation refusée ou absente).
    ///
    /// # Errors
    /// Le premier serveur appelé.
    pub fn untouched(&self) -> io::Result<()> {
        for index in 0..self.seen.len() {
            let seen = self.seen(index);
            if seen.connections > 0 {
                return Err(io::Error::other(format!(
                    "le serveur HTTPS {index} a été appelé sans liste de révocation prise : {seen:?}"
                )));
            }
        }
        Ok(())
    }

    /// Le jugement `judge`.
    ///
    /// # Errors
    /// Le premier écart.
    pub fn judge(&self, judge: Judge) -> io::Result<()> {
        match judge {
            Judge::Served => self.check(),
            Judge::Untouched => self.untouched(),
            Judge::Unknown => self.unknown_status(),
        }
    }

    /// Politique stricte, aucune liste pour l'émetteur des serveurs : chacun
    /// est appelé et refusé sans poignée de main finie ni demande ; la page
    /// et le révoqué reçoivent `unknown_ca`, les deux autres leur alerte
    /// ordinaire.
    ///
    /// # Errors
    /// Le premier serveur servi ou mal refusé.
    pub fn unknown_status(&self) -> io::Result<()> {
        let expected = [
            (0, "de la page", UNKNOWN_STATUS),
            REFUSALS[0],
            REFUSALS[1],
            (3, "révoqué", UNKNOWN_STATUS),
        ];
        for (index, what, alert) in expected {
            let seen = self.seen(index);
            if seen.connections == 0 || seen.handshaken || !seen.request.is_empty() {
                return Err(io::Error::other(format!(
                    "le serveur au certificat {what} n'a pas été refusé : {seen:?}"
                )));
            }
            if seen.alert.as_deref() != Some(alert) {
                return Err(io::Error::other(format!(
                    "le serveur au certificat {what} n'a pas reçu l'alerte {alert} : {seen:?}"
                )));
            }
        }
        Ok(())
    }

    /// Attend, `within` au plus, que le jugement `judge` passe : une
    /// alerte que Silex a envoyée en refusant arrive au serveur après la
    /// ligne de son journal, par l'émulateur puis le relais ; l'émulateur
    /// arrêté trop tôt la perdrait. Vrai si le jugement passe.
    pub fn wait_judged(&self, within: std::time::Duration, judge: Judge) -> bool {
        let deadline = std::time::Instant::now() + within;
        loop {
            if self.judge(judge).is_ok() {
                return true;
            }
            if std::time::Instant::now() >= deadline {
                return false;
            }
            thread::sleep(std::time::Duration::from_millis(50));
        }
    }

    /// Ce que les serveurs ont vu est-il ce qu'il faut ? La page : une
    /// poignée de main finie et la demande `GET /` au nom d'essai. Les trois
    /// autres : une connexion, aucune poignée de main finie, aucune
    /// demande, et l'alerte fatale du client qui refuse —
    /// `certificate_expired`, `unknown_ca` (Tourmaline 0.7.0 ; la 0.6.0
    /// fermait sans rien dire) puis `certificate_revoked` (Tourmaline
    /// 0.8.0, liste de l'autorité d'essai).
    pub fn check(&self) -> io::Result<()> {
        let page = self.seen(0);
        let asked = format!("GET / HTTP/1.1\r\nHost: {NAME}\r\n");
        if !page.handshaken || !page.request.starts_with(asked.as_bytes()) {
            return Err(io::Error::other(format!(
                "le serveur de la page n'a pas servi la demande : {page:?}"
            )));
        }
        for (index, what, alert) in REFUSALS {
            let seen = self.seen(index);
            if seen.connections == 0 || seen.handshaken || !seen.request.is_empty() {
                return Err(io::Error::other(format!(
                    "le serveur au certificat {what} n'a pas été refusé : {seen:?}"
                )));
            }
            if seen.alert.as_deref() != Some(alert) {
                return Err(io::Error::other(format!(
                    "le serveur au certificat {what} n'a pas reçu l'alerte {alert} : {seen:?}"
                )));
            }
        }
        Ok(())
    }
}

/// Mène une connexion jusqu'à la fin de la page ou de la session.
fn serve(mut stream: TcpStream, served: &Served, body: &str, seen: &Mutex<Seen>) {
    let mut responder = Responder::new(served, body);
    let _ = stream.set_read_timeout(Some(READ_TIMEOUT));
    let mut buffer = [0u8; 16 * 1024];
    loop {
        let n = match stream.read(&mut buffer) {
            Ok(0) | Err(_) => break,
            Ok(n) => n,
        };
        let out = responder.exchange(buffer.get(..n).unwrap_or(&[]));
        if stream.write_all(&out).is_err() || responder.finished() {
            break;
        }
    }
    if let Ok(mut seen) = seen.lock() {
        seen.connections += 1;
        seen.handshaken |= responder.handshaken();
        seen.request.extend_from_slice(responder.request());
        if let Some(alert) = responder.alert() {
            seen.alert = Some(alert.to_owned());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use rustls::{ClientConfig, ClientConnection, RootCertStore, StreamOwned};

    /// Un client qui croit la racine d'essai et juge la révocation par sa
    /// liste, comme la sonde de l'image d'essai.
    fn client() -> Arc<ClientConfig> {
        let crl = build::test_authority()
            .unwrap()
            .revocation_list(&[&REVOKED_SERIAL]);
        client_with(crl, false)
    }

    /// Un client qui juge par `crl` ; `strict` : un émetteur qu'aucune liste
    /// ne couvre est refusé, comme sous la politique stricte de Tourmaline.
    fn client_with(crl: Vec<u8>, strict: bool) -> Arc<ClientConfig> {
        let authority = build::test_authority().unwrap();
        let mut roots = RootCertStore::empty();
        roots.add(authority.root().clone()).unwrap();
        let provider = Arc::new(onyx_rustls::provider(&URANDOM));
        let builder = rustls::client::WebPkiServerVerifier::builder_with_provider(
            Arc::new(roots),
            Arc::clone(&provider),
        )
        .with_crls([rustls::pki_types::CertificateRevocationListDer::from(crl)]);
        let builder = if strict {
            builder
        } else {
            builder.allow_unknown_revocation_status()
        };
        let verifier = builder.build().unwrap();
        Arc::new(
            ClientConfig::builder_with_provider(provider)
                .with_protocol_versions(&[&rustls::version::TLS13])
                .unwrap()
                .with_webpki_verifier(verifier)
                .with_no_client_auth(),
        )
    }

    fn fetch(port: u16) -> io::Result<String> {
        fetch_with(port, client())
    }

    fn fetch_with(port: u16, client: Arc<ClientConfig>) -> io::Result<String> {
        let conn = ClientConnection::new(client, NAME.try_into().unwrap()).unwrap();
        let mut tls = StreamOwned::new(conn, TcpStream::connect(("127.0.0.1", port))?);
        tls.write_all(format!("GET / HTTP/1.1\r\nHost: {NAME}\r\n\r\n").as_bytes())?;
        let mut page = String::new();
        tls.read_to_string(&mut page)?;
        Ok(page)
    }

    /// Le serveur garde ce qu'il a vu un peu après la fin de la connexion.
    fn settle() {
        thread::sleep(Duration::from_millis(300));
    }

    #[test]
    fn the_four_servers_serve_refuse_and_are_judged() {
        let servers = HttpsServers::start().unwrap();
        assert!(servers.check().is_err(), "rien vu : refusé");
        let page = fetch(servers.ports()[0]).unwrap();
        assert!(page.starts_with("HTTP/1.1 200 OK\r\n"), "{page}");
        assert!(page.ends_with(&format!("{BODY_PREFIX}{}\n", servers.token())));
        assert!(fetch(servers.ports()[1]).is_err(), "expiré accepté");
        assert!(
            fetch(servers.ports()[2]).is_err(),
            "autre autorité acceptée"
        );
        assert!(fetch(servers.ports()[3]).is_err(), "révoqué accepté");
        assert!(servers.wait_judged(Duration::from_secs(5), Judge::Served));
        servers.check().unwrap();
        assert!(servers.unknown_status().is_err(), "la page a été servie");
        assert_eq!(servers.token().len(), 16);
    }

    /// Politique stricte avec la liste d'une autre autorité : les quatre
    /// refusés, la page et le révoqué par `unknown_ca`.
    #[test]
    fn a_strict_client_without_the_issuer_list_refuses_all_four() {
        let servers = HttpsServers::start().unwrap();
        assert!(servers.unknown_status().is_err(), "rien vu : refusé");
        let crl = Authority::named(STRANGER).revocation_list(&[&REVOKED_SERIAL]);
        let strict = client_with(crl, true);
        for port in servers.ports() {
            assert!(
                fetch_with(port, Arc::clone(&strict)).is_err(),
                "{port} servi"
            );
        }
        assert!(servers.wait_judged(Duration::from_secs(5), Judge::Unknown));
        assert!(servers.check().is_err());
        assert!(servers.untouched().is_err());
    }

    /// Ce que les serveurs voient arrive après ce que Silex écrit à son
    /// journal : l'attente rend vrai dès que tout est vu, faux à son
    /// échéance quand rien ne vient.
    #[test]
    fn waiting_for_the_judgement_ends_at_its_deadline() {
        let servers = HttpsServers::start().unwrap();
        let start = std::time::Instant::now();
        assert!(!servers.wait_judged(Duration::from_millis(300), Judge::Served));
        let waited = start.elapsed();
        assert!(waited >= Duration::from_millis(300) && waited < Duration::from_secs(2));
    }

    /// Un client qui ne juge pas la révocation (Tourmaline 0.7.0) ne suffit
    /// plus : le révoqué a servi sa page.
    #[test]
    fn a_client_blind_to_revocation_fails_the_check() {
        let servers = HttpsServers::start().unwrap();
        fetch(servers.ports()[0]).unwrap();
        let _ = fetch(servers.ports()[1]);
        let _ = fetch(servers.ports()[2]);
        let mut roots = RootCertStore::empty();
        roots
            .add(build::test_authority().unwrap().root().clone())
            .unwrap();
        let blind = Arc::new(
            ClientConfig::builder_with_provider(Arc::new(onyx_rustls::provider(&URANDOM)))
                .with_protocol_versions(&[&rustls::version::TLS13])
                .unwrap()
                .with_root_certificates(roots)
                .with_no_client_auth(),
        );
        let conn = ClientConnection::new(blind, NAME.try_into().unwrap()).unwrap();
        let tcp = TcpStream::connect(("127.0.0.1", servers.ports()[3])).unwrap();
        let mut tls = StreamOwned::new(conn, tcp);
        tls.write_all(format!("GET / HTTP/1.1\r\nHost: {NAME}\r\n\r\n").as_bytes())
            .unwrap();
        let mut page = String::new();
        tls.read_to_string(&mut page).unwrap();
        settle();
        let err = servers.check().unwrap_err().to_string();
        assert!(err.contains("révoqué"), "{err}");
    }

    /// Un client qui ferme sans alerte (Tourmaline 0.6.0) ne suffit plus.
    #[test]
    fn a_refusal_without_an_alert_fails_the_check() {
        let servers = HttpsServers::start().unwrap();
        fetch(servers.ports()[0]).unwrap();
        for port in &servers.ports()[1..] {
            drop(TcpStream::connect(("127.0.0.1", *port)).unwrap());
        }
        settle();
        let err = servers.check().unwrap_err().to_string();
        assert!(err.contains("CertificateExpired"), "{err}");
    }

    #[test]
    fn a_server_never_refused_fails_the_check() {
        let servers = HttpsServers::start().unwrap();
        fetch(servers.ports()[0]).unwrap();
        settle();
        let err = servers.check().unwrap_err().to_string();
        assert!(err.contains("expiré"), "{err}");
    }
}
