//! La sonde HTTPS de l'image d'essai dans le réseau simulé de Tourmaline :
//! le gestionnaire obtient son bail, la sonde mène TLS 1.3 sur le TCP de
//! la pile contre le serveur de l'autorité d'essai (`silex-pki-essai`),
//! posé derrière un port de la passerelle simulée. Le client ne croit que
//! la racine qu'on lui donne, à l'heure qu'on lui donne.
#![allow(clippy::unwrap_used, clippy::panic, clippy::indexing_slicing)]

use silex_pki_essai::{Authority, EXPIRED, REVOKED_SERIAL, Responder, URANDOM, VALID};
use silex_reseau::{Https, HttpsReport, HttpsTarget, get_request, trusting};
use tourmaline_link::{Instant, MacAddress};
use tourmaline_manager::machine::{Phase, Timeouts};
use tourmaline_manager::{Manager, OpenOnly, VolatileSecrets};
use tourmaline_sim::{Lan, LanConfig, SimEthernet, TcpService};
use tourmaline_stack::Stack;
use tourmaline_tls::CrlError;
use tourmaline_tls::TlsError;

const MAC: MacAddress = MacAddress([0x52, 0x54, 0, 0x12, 0x34, 0x56]);
const NAME: &str = "essai.silex";
const BODY: &str = "silex https test token 0123456789abcdef\n";
const PORT: u16 = 443;

/// 2026-12-19 à 0 h UTC.
fn now() -> Option<u64> {
    Some(1_797_638_400)
}

fn unknown_time() -> Option<u64> {
    None
}

/// Le serveur de l'autorité d'essai vu par le réseau simulé.
struct Page(Responder);

impl TcpService for Page {
    fn exchange(&mut self, received: &[u8]) -> Vec<u8> {
        self.0.exchange(received)
    }

    fn finished(&self) -> bool {
        self.0.finished()
    }
}

/// Mène la sonde jusqu'au bout ; rend ses constats.
fn run(
    served: Option<Responder>,
    root: &Authority,
    clock: fn() -> Option<u64>,
) -> Vec<HttpsReport> {
    run_with(served, root, clock, &[])
}

/// Comme [`run`], le client jugeant aussi la révocation par `crls`.
fn run_with(
    served: Option<Responder>,
    root: &Authority,
    clock: fn() -> Option<u64>,
    crls: &[&[u8]],
) -> Vec<HttpsReport> {
    let config = LanConfig::default();
    let gateway = config.gateway;
    let mut lan = Lan::new(config);
    if let Some(served) = served {
        lan = lan.with_tcp_service(PORT, Box::new(Page(served)));
    }
    let (link, _handle) = SimEthernet::new(MAC, lan);
    let mut manager = Manager::new(
        link,
        OpenOnly,
        Stack::new(MAC, 0x5eed),
        VolatileSecrets::default(),
        Timeouts::default(),
    );
    let trusted = trusting(&URANDOM, clock, root.root().as_ref(), crls).unwrap();
    assert_eq!(trusted.refused, [], "liste refusée à l'entrée");
    let config = trusted.config;
    let target = HttpsTarget {
        address: gateway,
        port: PORT,
        name: NAME,
    };
    let mut probe = Https::new(target, config);
    let mut reports = Vec::new();
    for step in 0..8_000_u64 {
        let now = step * 10;
        manager.poll(Instant::from_millis(now));
        while manager.next_event().is_some() {}
        if manager.status().phase != Phase::Connected {
            continue;
        }
        if let Some(report) = probe.poll(manager.ip_mut(), now) {
            let last = !matches!(report, HttpsReport::Open);
            reports.push(report);
            if last {
                return reports;
            }
        }
    }
    panic!("la sonde n'a pas fini : {reports:?}");
}

#[test]
fn the_page_is_fetched_once_the_handshake_is_done() {
    let authority = Authority::new();
    let reports = run(
        Some(Responder::new(&authority.issue(NAME, VALID), BODY)),
        &authority,
        now,
    );
    assert_eq!(
        reports,
        [
            HttpsReport::Open,
            HttpsReport::Answered {
                status: 200,
                body: BODY.as_bytes().to_vec(),
            },
        ]
    );
}

#[test]
fn an_expired_certificate_is_refused() {
    let authority = Authority::new();
    let reports = run(
        Some(Responder::new(&authority.issue(NAME, EXPIRED), BODY)),
        &authority,
        now,
    );
    assert_eq!(
        reports,
        [HttpsReport::Refused(TlsError::CertificateExpired)]
    );
}

#[test]
fn a_certificate_of_another_authority_is_refused() {
    let trusted = Authority::new();
    let stranger = Authority::named("Autre autorite d'essai");
    let reports = run(
        Some(Responder::new(&stranger.issue(NAME, VALID), BODY)),
        &trusted,
        now,
    );
    assert_eq!(reports, [HttpsReport::Refused(TlsError::UnknownIssuer)]);
}

#[test]
fn without_the_time_every_certificate_is_refused() {
    let authority = Authority::new();
    let reports = run(
        Some(Responder::new(&authority.issue(NAME, VALID), BODY)),
        &authority,
        unknown_time,
    );
    assert!(
        matches!(reports.as_slice(), [HttpsReport::Refused(_)]),
        "{reports:?}"
    );
}

#[test]
fn a_port_nobody_serves_is_a_failure_not_a_hang() {
    let authority = Authority::new();
    let reports = run(None, &authority, now);
    assert!(
        matches!(
            reports.as_slice(),
            [HttpsReport::Failed(_) | HttpsReport::Refused(TlsError::Protocol)]
        ),
        "{reports:?}"
    );
}

#[test]
fn a_root_that_is_not_a_certificate_is_refused() {
    assert!(trusting(&URANDOM, now, b"pas un certificat", &[]).is_err());
}

/// La liste de révocation de l'autorité d'essai (Tourmaline 0.8.0) : le
/// certificat qu'elle nomme est refusé, avec sa raison.
#[test]
fn a_certificate_the_authority_revoked_is_refused() {
    let authority = Authority::new();
    let crl = authority.revocation_list(&[&REVOKED_SERIAL]);
    let reports = run_with(
        Some(Responder::new(
            &authority.issue_numbered(NAME, VALID, &REVOKED_SERIAL),
            BODY,
        )),
        &authority,
        now,
        &[&crl],
    );
    assert_eq!(reports, [HttpsReport::Refused(TlsError::Revoked)]);
}

/// Une liste fraîche qui ne nomme pas le certificat ne refuse rien.
#[test]
fn a_fresh_list_that_does_not_name_the_certificate_lets_the_page_through() {
    let authority = Authority::new();
    let crl = authority.revocation_list(&[&REVOKED_SERIAL]);
    let reports = run_with(
        Some(Responder::new(&authority.issue(NAME, VALID), BODY)),
        &authority,
        now,
        &[&crl],
    );
    assert_eq!(reports.len(), 2, "{reports:?}");
    assert!(matches!(
        reports[1],
        HttpsReport::Answered { status: 200, .. }
    ));
}

/// Une liste illisible est refusée à l'entrée et dite, sans ôter les
/// autres : le révoqué reste refusé.
#[test]
fn an_unreadable_list_is_refused_at_entry_and_the_others_are_kept() {
    let authority = Authority::new();
    let crl = authority.revocation_list(&[&REVOKED_SERIAL]);
    let trusted = trusting(
        &URANDOM,
        now,
        authority.root().as_ref(),
        &[b"pas une liste", &crl],
    )
    .unwrap();
    assert_eq!(trusted.refused, [CrlError::Malformed]);
    assert_eq!(trusted.kept, 1);
}

#[test]
fn the_request_names_the_host_and_closes() {
    assert_eq!(
        get_request(NAME),
        b"GET / HTTP/1.1\r\nHost: essai.silex\r\nConnection: close\r\n\r\n"
    );
}

/// Les connexions TCP de la pile sont comptées (`MAX_TCP`) et une
/// connexion fermée ne rend sa place qu'une fois sa fermeture finie : la
/// sonde qui suit trois autres attend une place jusqu'à son échéance au
/// lieu d'échouer aussitôt.
#[test]
fn a_probe_waits_for_a_free_connection_instead_of_failing_at_once() {
    let authority = Authority::new();
    let config = LanConfig::default();
    let gateway = config.gateway;
    let lan = Lan::new(config).with_tcp_service(
        PORT,
        Box::new(Page(Responder::new(&authority.issue(NAME, VALID), BODY))),
    );
    let (link, _handle) = SimEthernet::new(MAC, lan);
    let mut manager = Manager::new(
        link,
        OpenOnly,
        Stack::new(MAC, 0x5eed),
        VolatileSecrets::default(),
        Timeouts::default(),
    );
    let trusted = trusting(&URANDOM, now, authority.root().as_ref(), &[]).unwrap();
    let mut probe = Https::new(
        HttpsTarget {
            address: gateway,
            port: PORT,
            name: NAME,
        },
        trusted.config,
    );
    let mut taken = Vec::new();
    let mut reports = Vec::new();
    for step in 0..8_000_u64 {
        let now = step * 10;
        manager.poll(Instant::from_millis(now));
        while manager.next_event().is_some() {}
        if manager.status().phase != Phase::Connected {
            continue;
        }
        if taken.is_empty() {
            // Toutes les places prises, vers un port sans service.
            while let Ok(id) = manager.ip_mut().tcp_connect(gateway, 9) {
                taken.push(id);
            }
            assert_eq!(taken.len(), tourmaline_stack::MAX_TCP);
        }
        if now == 5_000 {
            manager.ip_mut().tcp_close(taken[0]);
        }
        if let Some(report) = probe.poll(manager.ip_mut(), now) {
            assert!(
                now > 5_000,
                "rendu avant qu'une place se libère : {report:?}"
            );
            let last = !matches!(report, HttpsReport::Open);
            reports.push(report);
            if last {
                break;
            }
        }
    }
    assert_eq!(reports.len(), 2, "{reports:?}");
    assert!(matches!(
        reports[1],
        HttpsReport::Answered { status: 200, .. }
    ));
}
