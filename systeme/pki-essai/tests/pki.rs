//! L'autorité d'essai jugée par un vrai client `rustls` (fournisseur
//! d'Onyx, heure de l'hôte), en mémoire : la page d'un certificat valable
//! arrive, un certificat expiré ou d'une autre autorité est refusé, et
//! l'autorité gardée sur disque est la même une fois relue.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::io::{Read, Write};
use std::sync::Arc;

use rustls::{CertificateError, ClientConfig, ClientConnection, RootCertStore};
use silex_pki_essai::{Authority, EXPIRED, Responder, URANDOM, VALID};

const NAME: &str = "essai.silex";
const BODY: &str = "bonjour\n";

fn client(roots: &Authority) -> Arc<ClientConfig> {
    let mut store = RootCertStore::empty();
    store.add(roots.root().clone()).unwrap();
    let provider = Arc::new(onyx_rustls::provider(&URANDOM));
    Arc::new(
        ClientConfig::builder_with_provider(provider)
            .with_protocol_versions(&[&rustls::version::TLS13])
            .unwrap()
            .with_root_certificates(store)
            .with_no_client_auth(),
    )
}

/// Mène la poignée de main et la demande en mémoire ; rend la réponse, ou
/// l'erreur du client, et le serveur.
fn fetch(
    config: Arc<ClientConfig>,
    mut server: Responder,
) -> (Result<String, rustls::Error>, Responder) {
    let mut conn = ClientConnection::new(config, NAME.try_into().unwrap()).unwrap();
    conn.writer()
        .write_all(format!("GET / HTTP/1.1\r\nHost: {NAME}\r\n\r\n").as_bytes())
        .unwrap();
    let mut response = Vec::new();
    for _ in 0..50 {
        let mut out = Vec::new();
        while conn.wants_write() {
            conn.write_tls(&mut out).unwrap();
        }
        let back = server.exchange(&out);
        let mut input = back.as_slice();
        while !input.is_empty() {
            conn.read_tls(&mut input).unwrap();
            if let Err(error) = conn.process_new_packets() {
                // L'alerte part au serveur, comme sur le réseau.
                let mut alert = Vec::new();
                while conn.wants_write() {
                    conn.write_tls(&mut alert).unwrap();
                }
                server.exchange(&alert);
                return (Err(error), server);
            }
        }
        let _ = conn.reader().read_to_end(&mut response);
        if server.finished() {
            return (Ok(String::from_utf8(response).unwrap()), server);
        }
    }
    panic!("ni réponse ni refus");
}

#[test]
fn a_valid_certificate_serves_the_page() {
    let authority = Authority::new();
    let (response, server) = fetch(
        client(&authority),
        Responder::new(&authority.issue(NAME, VALID), BODY),
    );
    let response = response.unwrap();
    assert!(response.starts_with("HTTP/1.1 200 OK\r\n"), "{response}");
    assert!(response.ends_with(BODY), "{response}");
    assert!(server.handshaken());
    assert!(
        server
            .request()
            .starts_with(b"GET / HTTP/1.1\r\nHost: essai.silex\r\n")
    );
    assert_eq!(server.alert(), None);
}

#[test]
fn an_expired_certificate_is_refused_and_the_server_hears_it() {
    let authority = Authority::new();
    let (response, server) = fetch(
        client(&authority),
        Responder::new(&authority.issue(NAME, EXPIRED), BODY),
    );
    assert!(matches!(
        response,
        Err(rustls::Error::InvalidCertificate(
            CertificateError::Expired | CertificateError::ExpiredContext { .. }
        ))
    ));
    assert!(!server.handshaken());
    assert!(server.request().is_empty());
    assert!(server.alert().is_some());
}

#[test]
fn another_authority_is_refused() {
    let trusted = Authority::new();
    let stranger = Authority::named("Autre autorite d'essai");
    let (response, server) = fetch(
        client(&trusted),
        Responder::new(&stranger.issue(NAME, VALID), BODY),
    );
    assert!(matches!(
        response,
        Err(rustls::Error::InvalidCertificate(
            CertificateError::UnknownIssuer
        ))
    ));
    assert!(server.request().is_empty());
}

#[test]
fn an_authority_kept_on_disk_is_the_same_once_read() {
    let dir = std::env::temp_dir().join(format!("silex-pki-essai-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let authority = Authority::new();
    authority.save(&dir).unwrap();
    let again = Authority::load(&dir).unwrap();
    assert_eq!(again.root(), authority.root());
    // Ce que la relue signe, la première le reconnaît.
    let (response, _) = fetch(
        client(&authority),
        Responder::new(&again.issue(NAME, VALID), BODY),
    );
    assert!(response.unwrap().ends_with(BODY));
    // Une autorité absente se dit, elle n'est pas inventée.
    assert!(Authority::load(&dir.join("absente")).is_err());
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_root_is_a_certificate_of_the_authority_name() {
    let authority = Authority::new();
    let der = authority.root().as_ref();
    assert_eq!(der[0], 0x30);
    let name = b"Autorite d'essai Silex";
    assert!(der.windows(name.len()).any(|w| w == name));
}
