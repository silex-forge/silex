//! La carte de Quartz vue par Tourmaline : un pilote simulé (le vrai
//! serveur du protocole des trames, une fenêtre partagée) relié au réseau
//! simulé de Tourmaline ; le gestionnaire obtient une adresse, la sonde
//! résout un nom et fait passer un écho TCP.
#![allow(clippy::unwrap_used, clippy::panic, clippy::indexing_slicing)]

use std::cell::RefCell;
use std::net::Ipv4Addr;
use std::rc::Rc;

use quartz_wire::frames::{self, Action, RECEIVE_OFFSET, SEND_OFFSET, Sent, Server, WINDOW_BYTES};
use quartz_wire::{Call, Words};
use silex_reseau::{OpenError, Port, Probe, Recovery, Report, Target, Window, payload};
use tourmaline_link::{Instant, Link, LinkError, MacAddress};
use tourmaline_manager::machine::{Phase, Timeouts};
use tourmaline_manager::{Event, Manager, OpenOnly, VolatileSecrets};
use tourmaline_sim::{Lan, LanConfig};
use tourmaline_stack::Stack;

const MAC: [u8; 6] = [0x52, 0x54, 0, 0x12, 0x34, 0x56];

type Memory = Rc<RefCell<Vec<u8>>>;

#[derive(Clone)]
struct Shared(Memory);

impl Window for Shared {
    fn load(&self, offset: u64, bytes: &mut [u8]) -> bool {
        let memory = self.0.borrow();
        let start = offset as usize;
        match memory.get(start..start + bytes.len()) {
            Some(from) => {
                bytes.copy_from_slice(from);
                true
            }
            None => false,
        }
    }

    fn store(&mut self, offset: u64, bytes: &[u8]) -> bool {
        let mut memory = self.0.borrow_mut();
        let start = offset as usize;
        match memory.get_mut(start..start + bytes.len()) {
            Some(to) => {
                to.copy_from_slice(bytes);
                true
            }
            None => false,
        }
    }
}

/// Le pilote : le serveur des trames, la fenêtre du client, le réseau.
struct Driver {
    server: Server,
    window: Option<Memory>,
    memory: Memory,
    lan: Lan,
    full: bool,
    /// Le pilote est mort : tout appel échoue.
    dead: bool,
    /// Le pilote ne trouve pas de carte : il refuse tout.
    no_card: bool,
}

impl Driver {
    /// Le pilote meurt.
    fn die(&mut self) {
        self.dead = true;
    }

    /// `init` le relance : un pilote neuf, qui ne connaît plus la fenêtre.
    fn restart(&mut self) {
        self.dead = false;
        self.server = Server::new(MAC, true);
        self.window = None;
    }
}

impl frames::Link for Driver {
    type Error = ();

    fn call(&mut self, label: u32, words: Words, window: Option<u64>) -> Result<Words, ()> {
        if self.dead {
            return Err(());
        }
        if self.no_card {
            return Ok([frames::STATUS_DEVICE, 0, 0, 0]);
        }
        let call = Call {
            caller: 9,
            label,
            bytes: 0,
            handles: u8::from(window.is_some()),
            words,
        };
        Ok(match self.server.decide(&call) {
            Action::Reply(words) => words,
            Action::Attach { caller } => {
                self.window = Some(self.memory.clone());
                self.server.attached(caller, WINDOW_BYTES)
            }
            Action::Send { len } => {
                if self.full {
                    return Ok(Server::sent(Sent::Full));
                }
                let memory = self.window.as_ref().unwrap().borrow();
                let start = SEND_OFFSET as usize;
                let frame = memory[start..start + len].to_vec();
                drop(memory);
                self.lan.handle(&frame);
                Server::sent(Sent::Queued)
            }
            Action::Receive => match self.lan.pop() {
                Some(frame) => {
                    let mut memory = self.window.as_ref().unwrap().borrow_mut();
                    let start = RECEIVE_OFFSET as usize;
                    memory[start..start + frame.len()].copy_from_slice(&frame);
                    Server::received(Some(frame.len()), true)
                }
                None => Server::received(None, false),
            },
            Action::Detach => frames::done(true),
            other => panic!("une carte Ethernet ne rend pas {other:?}"),
        })
    }
}

fn driver(config: LanConfig) -> Driver {
    Driver {
        server: Server::new(MAC, true),
        window: None,
        memory: Rc::new(RefCell::new(vec![0; WINDOW_BYTES as usize])),
        lan: Lan::new(config),
        full: false,
        dead: false,
        no_card: false,
    }
}

fn port(config: LanConfig) -> Port<Driver, Shared> {
    let driver = driver(config);
    let window = Shared(driver.memory.clone());
    Port::open(driver, window, 77).unwrap()
}

#[test]
fn the_port_is_the_card_of_the_driver() {
    let port = port(LanConfig::default());
    assert_eq!(port.mac(), MacAddress(MAC));
    assert!(port.is_up());
    assert_eq!(port.kind(), tourmaline_link::LinkKind::Ethernet);
}

#[test]
fn a_driver_that_refuses_is_not_a_port() {
    let mut refusing = driver(LanConfig::default());
    // Une autre carte tient déjà le pilote : la fenêtre est refusée.
    let other = Call {
        caller: 3,
        label: frames::LABEL,
        bytes: 0,
        handles: 1,
        words: [frames::OP_ATTACH, 0, 0, 0],
    };
    let Action::Attach { caller } = refusing.server.decide(&other) else {
        panic!()
    };
    refusing.server.attached(caller, WINDOW_BYTES);
    let window = Shared(refusing.memory.clone());
    assert_eq!(
        Port::open(refusing, window, 77).err(),
        Some(OpenError::Attach)
    );
}

#[test]
fn frames_go_through_the_window_both_ways() {
    let mut port = port(LanConfig::default());
    assert_eq!(port.transmit(&[0; 10]), Err(LinkError::BadFrame));
    // Une requête ARP vers la passerelle : la réponse revient.
    let mut arp = vec![0xFF; 6];
    arp.extend_from_slice(&MAC);
    arp.extend_from_slice(&[0x08, 0x06, 0, 1, 0x08, 0, 6, 4, 0, 1]);
    arp.extend_from_slice(&MAC);
    arp.extend_from_slice(&[10, 0, 2, 15, 0, 0, 0, 0, 0, 0, 10, 0, 2, 2]);
    port.transmit(&arp).unwrap();
    let mut buffer = [0; 1514];
    let len = port.receive(&mut buffer).unwrap();
    assert_eq!(&buffer[12..14], &[0x08, 0x06]);
    assert_eq!(&buffer[20..22], &[0, 2]);
    assert!(len >= 42);
    assert_eq!(port.receive(&mut buffer), None);
}

#[test]
fn a_full_card_is_busy() {
    let mut port = port(LanConfig::default());
    port.link_mut().full = true;
    assert_eq!(port.transmit(&[0; 60]), Err(LinkError::Busy));
}

/// Une requête ARP vers la passerelle.
fn arp() -> Vec<u8> {
    let mut arp = vec![0xFF; 6];
    arp.extend_from_slice(&MAC);
    arp.extend_from_slice(&[0x08, 0x06, 0, 1, 0x08, 0, 6, 4, 0, 1]);
    arp.extend_from_slice(&MAC);
    arp.extend_from_slice(&[10, 0, 2, 15, 0, 0, 0, 0, 0, 0, 10, 0, 2, 2]);
    arp
}

/// Le pilote mort puis relancé : le port se rouvre, fenêtre rattachée, et
/// les trames passent de nouveau ; tant qu'il est mort, chaque essai est
/// remis, à des délais qui doublent, bornés.
#[test]
fn a_dead_driver_is_reopened_once_restarted() {
    let mut port = port(LanConfig::default());
    assert_eq!(port.recover(0), Recovery::Alive);
    port.link_mut().die();
    assert_eq!(port.transmit(&arp()), Err(LinkError::Down));
    assert!(!port.is_up());
    // Premier essai aussitôt, puis à 100, 300, 700 ms… jamais plus de
    // RETRY_MAX_MS entre deux.
    assert_eq!(port.recover(0), Recovery::Waiting);
    assert_eq!(port.recover(50), Recovery::Waiting);
    let mut tries = vec![];
    let mut now = 0;
    while tries.len() < 12 {
        now += 10;
        if port.recover(now) == Recovery::Waiting && port.tries() > tries.len() as u32 + 1 {
            tries.push(now);
        }
    }
    assert_eq!(&tries[..3], &[100, 300, 700]);
    for pair in tries.windows(2) {
        assert!(
            pair[1] - pair[0] <= silex_reseau::RETRY_MAX_MS + 10,
            "{tries:?}"
        );
    }
    port.link_mut().restart();
    let mut back = None;
    for step in 1..=400 {
        if port.recover(now + step * 10) == Recovery::Reopened {
            back = Some(step);
            break;
        }
    }
    assert!(back.is_some(), "jamais rouvert");
    assert!(port.is_up());
    assert_eq!(port.recover(now + 5000), Recovery::Alive);
    port.transmit(&arp()).unwrap();
    let mut buffer = [0; 1514];
    assert!(
        port.receive(&mut buffer).is_some(),
        "la fenêtre n'est pas rattachée"
    );
}

/// Un pilote qui répond qu'il n'a pas de carte arrête les essais.
#[test]
fn a_driver_without_a_card_stops_the_retries() {
    let mut port = port(LanConfig::default());
    port.link_mut().die();
    assert_eq!(port.transmit(&arp()), Err(LinkError::Down));
    port.link_mut().restart();
    port.link_mut().no_card = true;
    assert_eq!(port.recover(0), Recovery::NoCard);
    port.link_mut().no_card = false;
    assert_eq!(port.recover(60_000), Recovery::NoCard, "essayé de nouveau");
}

/// Le gestionnaire perd le lien quand le pilote meurt, puis reprend un
/// bail, sans être refait, une fois le port rouvert.
#[test]
fn the_manager_takes_a_second_lease_after_the_driver_comes_back() {
    let mut net = network(LanConfig::default());
    let mut leases = 0;
    let mut lost = false;
    for step in 0..3000u64 {
        let now = step * 10;
        if step == 600 {
            net.link_mut().link_mut().die();
        }
        if step == 900 {
            net.link_mut().link_mut().restart();
        }
        net.link_mut().recover(now);
        net.poll(Instant::from_millis(now));
        while let Some(event) = net.next_event() {
            match event {
                Event::Connected(_) => leases += 1,
                Event::PhaseChanged(phase) if leases == 1 && phase != Phase::Connected => {
                    lost = true;
                }
                _ => {}
            }
        }
        if leases == 2 {
            break;
        }
    }
    assert!(lost, "la mort du pilote n'a pas été vue");
    assert_eq!(leases, 2);
    assert_eq!(net.status().phase, Phase::Connected);
}

type Net = Manager<Port<Driver, Shared>, OpenOnly, Stack, VolatileSecrets>;

fn network(config: LanConfig) -> Net {
    Manager::new(
        port(config),
        OpenOnly,
        Stack::new(
            MacAddress(MAC),
            Box::new(tourmaline_sim::SeededEntropy::new(0x5eed)),
        ),
        VolatileSecrets::default(),
        Timeouts::default(),
    )
}

#[test]
fn the_manager_gets_an_address_through_the_card() {
    let mut net = network(LanConfig::default());
    let mut connected = None;
    for step in 0..500 {
        net.poll(Instant::from_millis(step * 10));
        while let Some(event) = net.next_event() {
            if let Event::Connected(config) = event {
                connected = Some(config);
            }
        }
        if connected.is_some() {
            break;
        }
    }
    let config = connected.unwrap();
    assert_eq!(config.address, Ipv4Addr::new(10, 0, 2, 15));
    assert_eq!(config.gateway, Some(Ipv4Addr::new(10, 0, 2, 2)));
    assert_eq!(net.status().phase, Phase::Connected);
}

fn probe_run(config: LanConfig, target: Target) -> Vec<Report> {
    let mut net = network(config);
    let mut probe = Probe::new(target);
    let mut reports = Vec::new();
    for step in 0..6_000 {
        let now = step * 10;
        net.poll(Instant::from_millis(now));
        while net.next_event().is_some() {}
        if net.status().phase != Phase::Connected {
            continue;
        }
        if let Some(report) = probe.poll(net.ip_mut(), now) {
            let done = matches!(report, Report::Echoed(_) | Report::Failed(_));
            reports.push(report);
            if done {
                break;
            }
        }
    }
    reports
}

#[test]
fn the_probe_resolves_then_echoes() {
    let config = LanConfig {
        tcp_echo_port: Some(7),
        ..LanConfig::default()
    }
    .with_host("localhost", Ipv4Addr::LOCALHOST);
    let reports = probe_run(
        config,
        Target {
            name: "localhost",
            address: Ipv4Addr::new(10, 0, 2, 2),
            port: 7,
        },
    );
    assert_eq!(
        reports,
        [
            Report::Resolved(vec![Ipv4Addr::LOCALHOST]),
            Report::Connected,
            Report::Echoed(payload().len()),
        ]
    );
}

#[test]
fn the_probe_says_what_failed() {
    let config = LanConfig {
        tcp_echo_port: Some(7),
        ..LanConfig::default()
    };
    let reports = probe_run(
        config,
        Target {
            name: "inconnu.test",
            address: Ipv4Addr::new(10, 0, 2, 2),
            port: 9,
        },
    );
    assert_eq!(
        reports,
        [Report::NotResolved, Report::Failed("connection refused")]
    );
}

#[test]
fn the_payload_is_the_agreed_pattern() {
    let payload = payload();
    assert_eq!(payload.len(), 4096);
    assert!(
        payload
            .iter()
            .enumerate()
            .all(|(i, b)| *b == (i % 251) as u8)
    );
}
