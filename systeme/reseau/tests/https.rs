//! La sonde HTTPS de l'image d'essai dans le réseau simulé de Tourmaline :
//! le gestionnaire obtient son bail, la sonde mène TLS 1.3 sur le TCP de
//! la pile contre le serveur de l'autorité d'essai (`silex-pki-essai`),
//! posé derrière un port de la passerelle simulée. Le client ne croit que
//! la racine qu'on lui donne, à l'heure qu'on lui donne.
#![allow(clippy::unwrap_used, clippy::panic, clippy::indexing_slicing)]

use silex_pki_essai::{Authority, EXPIRED, REVOKED_SERIAL, Responder, URANDOM, VALID};
use silex_reseau::{
    Distrust, Https, HttpsReport, HttpsTarget, MAX_LISTS_BYTES, distrust_lines, get_request,
    trusting, user_text,
};
use tourmaline_link::{Instant, MacAddress};
use tourmaline_manager::machine::{Phase, Timeouts};
use tourmaline_manager::{Manager, OpenOnly, VolatileSecrets};
use tourmaline_sim::{Lan, LanConfig, SimEthernet, TcpService};
use tourmaline_stack::Stack;
use tourmaline_tls::TlsError;
use tourmaline_tls::{CrlError, CrlRefusal, Crypto};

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
    // La politique stricte juge tout maillon : la liste de l'autorité,
    // qui ne révoque rien, est toujours donnée.
    let crl = root.revocation_list(&[]);
    run_with(served, root, clock, &[&crl])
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
        Stack::new(MAC, Box::new(tourmaline_sim::SeededEntropy::new(0x5eed))),
        VolatileSecrets::default(),
        Timeouts::default(),
    );
    let config = trusting(&Crypto::new(&URANDOM), clock, root.root().as_ref(), crls)
        .unwrap()
        .config;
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
            [HttpsReport::Failed(_)
                | HttpsReport::Refused(TlsError::Protocol | TlsError::TimedOut)]
        ),
        "{reports:?}"
    );
}

#[test]
fn a_root_that_is_not_a_certificate_is_refused() {
    let crl = Authority::new().revocation_list(&[]);
    assert!(matches!(
        trusting(&Crypto::new(&URANDOM), now, b"pas un certificat", &[&crl]),
        Err(Distrust::BadRoot)
    ));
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

/// Une liste illisible ne laisse rien croire (Tourmaline 0.9.0, M1 de sa
/// relecture) : chaque refus est rendu, avec son rang et sa raison, et
/// aucune configuration n'est faite.
#[test]
fn an_unreadable_list_makes_nothing_trusted_and_each_refusal_is_told() {
    let authority = Authority::new();
    let crl = authority.revocation_list(&[&REVOKED_SERIAL]);
    let refused = trusting(
        &Crypto::new(&URANDOM),
        now,
        authority.root().as_ref(),
        &[b"pas une liste", &crl, b"ni celle-ci"],
    );
    let Err(Distrust::Refused(why)) = refused else {
        panic!("une liste refusée a laissé une configuration : {refused:?}");
    };
    assert_eq!(
        why,
        [
            CrlRefusal {
                index: 0,
                reason: CrlError::Malformed
            },
            CrlRefusal {
                index: 2,
                reason: CrlError::Malformed
            },
        ]
    );
}

/// Une liste tronquée, comme celle du scénario `revocation-tronquee`.
#[test]
fn a_truncated_list_is_refused() {
    let authority = Authority::new();
    let crl = authority.revocation_list(&[&REVOKED_SERIAL]);
    let cut = &crl[..crl.len() / 2];
    assert!(matches!(
        trusting(
            &Crypto::new(&URANDOM),
            now,
            authority.root().as_ref(),
            &[cut]
        ),
        Err(Distrust::Refused(_))
    ));
}

/// Une entrée vide : une liste, refusée à l'entrée et dite (rang 0), et non
/// « aucune liste ».
#[test]
fn an_empty_list_is_refused_and_told() {
    let authority = Authority::new();
    let refused = trusting(
        &Crypto::new(&URANDOM),
        now,
        authority.root().as_ref(),
        &[&[]],
    );
    let Err(why) = refused else {
        panic!("une liste vide a été prise")
    };
    assert_eq!(
        why,
        Distrust::Refused(vec![CrlRefusal {
            index: 0,
            reason: CrlError::Malformed
        }])
    );
    assert_eq!(
        distrust_lines(&why),
        ["https probe FAILED: revocation list 0 refused (Malformed)"]
    );
}

/// Politique stricte, le cas réel : une liste bien formée, mais d'une autre
/// autorité ; aucune ne couvre l'émetteur du serveur, son certificat est
/// refusé (`RevocationUnknown`) au lieu d'être accepté.
#[test]
fn a_list_of_another_authority_leaves_the_certificate_refused() {
    let authority = Authority::new();
    let stranger = Authority::named("Autre autorite d'essai");
    let crl = stranger.revocation_list(&[&REVOKED_SERIAL]);
    let served = Responder::new(&authority.issue(NAME, VALID), BODY);
    let reports = run_with(Some(served), &authority, now, &[&crl]);
    assert_eq!(reports, [HttpsReport::Refused(TlsError::RevocationUnknown)]);
}

/// Politique stricte : sans liste, rien n'est cru (et non « rien n'est jugé
/// révoqué »).
#[test]
fn without_a_list_nothing_is_trusted() {
    let authority = Authority::new();
    assert!(matches!(
        trusting(&Crypto::new(&URANDOM), now, authority.root().as_ref(), &[]),
        Err(Distrust::NoList)
    ));
}

/// Plus de listes que le tas de `reseau` n'en tient une fois analysées :
/// refusées avant d'en lire un octet (ce ne sont pas des listes ici, et
/// le refus n'est pas `Malformed`).
#[test]
fn lists_past_what_reseau_holds_are_refused_before_being_read() {
    let authority = Authority::new();
    let half = vec![0u8; MAX_LISTS_BYTES / 2 + 1];
    let refused = trusting(
        &Crypto::new(&URANDOM),
        now,
        authority.root().as_ref(),
        &[&half, &half],
    );
    assert!(
        matches!(refused, Err(Distrust::TooLarge { total }) if total == 2 * half.len()),
        "{refused:?}"
    );
}

/// Une liste de presque toute la place que `reseau` lui donne est prise,
/// et juge : le certificat qu'elle révoque est refusé.
#[test]
fn a_list_nearly_as_large_as_reseau_holds_is_taken_and_judges() {
    let authority = Authority::new();
    let crl = authority.revocation_list_of(&REVOKED_SERIAL, MAX_LISTS_BYTES - 1024);
    assert!(
        crl.len() <= MAX_LISTS_BYTES && crl.len() > MAX_LISTS_BYTES - 2048,
        "{}",
        crl.len()
    );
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

/// Ce que le journal dit de chaque refus : un refus par ligne, rang et
/// raison, sous la ligne du journal (120 octets).
#[test]
fn each_distrust_is_told_in_short_lines() {
    let refused = Distrust::Refused(vec![
        CrlRefusal {
            index: 0,
            reason: CrlError::Malformed,
        },
        CrlRefusal {
            index: 3,
            reason: CrlError::Duplicate { first: 1 },
        },
    ]);
    assert_eq!(
        distrust_lines(&refused),
        [
            "https probe FAILED: revocation list 0 refused (Malformed)",
            "https probe FAILED: revocation list 3 refused (Duplicate { first: 1 })",
        ]
    );
    assert_eq!(
        distrust_lines(&Distrust::NoList),
        ["https probe FAILED: no revocation list, the strict policy trusts no certificate"]
    );
    assert_eq!(
        distrust_lines(&Distrust::TooLarge { total: 300_000 }),
        ["https probe FAILED: revocation lists of 300000 bytes, reseau takes 131072 at most"]
    );
    assert_eq!(
        distrust_lines(&Distrust::BadRoot),
        ["https probe FAILED: test root refused"]
    );
    for line in distrust_lines(&refused) {
        assert!(line.len() < 120);
    }
}

/// Ce que l'utilisateur lira, le jour où une application montrera ces
/// refus : la liste datée dans le futur, la liste refusée par le poste.
#[test]
fn the_two_new_refusals_have_their_sentence() {
    assert_eq!(
        user_text(&TlsError::RevocationListNotYetValid),
        Some(
            "La liste de révocation de l'autorité de ce site est datée dans le futur : \
             l'horloge de ce poste est peut-être en retard. La connexion est refusée."
        )
    );
    let refused = TlsError::RevocationListRefused(CrlRefusal {
        index: 0,
        reason: CrlError::Malformed,
    });
    assert_eq!(
        user_text(&refused),
        Some(
            "Une liste de révocation installée sur ce poste est illisible : \
             c'est une erreur de ce poste, pas du site. Aucune connexion sécurisée \
             n'est possible avant qu'elle soit corrigée."
        )
    );
    assert_eq!(user_text(&TlsError::Revoked), None);
}

#[test]
fn the_request_names_the_host_and_closes() {
    assert_eq!(
        get_request(NAME),
        b"GET / HTTP/1.1\r\nHost: essai.silex\r\nConnection: close\r\n\r\n"
    );
}

/// Les connexions TCP de la pile sont comptées (`MAX_TCP`) et une
/// connexion sans réponse garde la sienne jusqu'à son échéance : la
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
        Stack::new(MAC, Box::new(tourmaline_sim::SeededEntropy::new(0x5eed))),
        VolatileSecrets::default(),
        Timeouts::default(),
    );
    let crl = authority.revocation_list(&[]);
    let trusted = trusting(
        &Crypto::new(&URANDOM),
        now,
        authority.root().as_ref(),
        &[&crl],
    )
    .unwrap();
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
            // Toutes les places prises, vers une machine absente : une
            // connexion refusée rendrait la sienne aussitôt.
            let [a, b, c, _] = gateway.octets();
            let nobody = std::net::Ipv4Addr::new(a, b, c, 200);
            for _ in 0..tourmaline_stack::MAX_TCP {
                taken.push(manager.ip_mut().tcp_connect(nobody, 9).unwrap());
            }
            assert!(manager.ip_mut().tcp_connect(gateway, PORT).is_err());
        }
        if now == 5_000 {
            // Toutes : `smoltcp` ne pose qu'une question ARP par seconde,
            // et une machine absente prendrait celle de la passerelle.
            for id in &taken {
                manager.ip_mut().tcp_abort(*id);
            }
        }
        if let Some(report) = probe.poll(manager.ip_mut(), now) {
            assert!(
                now > 5_000,
                "à {now} ms, avant qu'une place se libère : {report:?}"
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
