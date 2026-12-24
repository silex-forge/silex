//! La sonde d'Internet : un nom résolu, une connexion TCP au port 80 de
//! la première adresse, une demande HEAD et la ligne d'état lue.
#![allow(clippy::unwrap_used, clippy::panic, clippy::indexing_slicing)]

use std::cell::RefCell;
use std::net::Ipv4Addr;
use std::rc::Rc;

use quartz_wire::frames::{self, Action, RECEIVE_OFFSET, SEND_OFFSET, Sent, Server, WINDOW_BYTES};
use quartz_wire::{Call, Words};
use silex_reseau::{Port, Web, WebReport, Window, head_request, http_status};
use tourmaline_link::{Instant, MacAddress};
use tourmaline_manager::machine::{Phase, Timeouts};
use tourmaline_manager::{Manager, OpenOnly, VolatileSecrets};
use tourmaline_sim::{Lan, LanConfig};
use tourmaline_stack::Stack;

const MAC: [u8; 6] = [0x52, 0x54, 0, 0x12, 0x34, 0x56];

#[derive(Clone)]
struct Shared(Rc<RefCell<Vec<u8>>>);

impl Window for Shared {
    fn load(&self, offset: u64, bytes: &mut [u8]) -> bool {
        let start = offset as usize;
        bytes.copy_from_slice(&self.0.borrow()[start..start + bytes.len()]);
        true
    }

    fn store(&mut self, offset: u64, bytes: &[u8]) -> bool {
        let start = offset as usize;
        self.0.borrow_mut()[start..start + bytes.len()].copy_from_slice(bytes);
        true
    }
}

struct Driver {
    server: Server,
    memory: Rc<RefCell<Vec<u8>>>,
    lan: Lan,
}

impl frames::Link for Driver {
    type Error = ();

    fn call(&mut self, label: u32, words: Words, window: Option<u64>) -> Result<Words, ()> {
        let call = Call {
            caller: 9,
            label,
            bytes: 0,
            handles: u8::from(window.is_some()),
            words,
        };
        Ok(match self.server.decide(&call) {
            Action::Reply(words) => words,
            Action::Attach { caller } => self.server.attached(caller, WINDOW_BYTES),
            Action::Send { len } => {
                let start = SEND_OFFSET as usize;
                let frame = self.memory.borrow()[start..start + len].to_vec();
                self.lan.handle(&frame);
                Server::sent(Sent::Queued)
            }
            Action::Receive => match self.lan.pop() {
                Some(frame) => {
                    let start = RECEIVE_OFFSET as usize;
                    self.memory.borrow_mut()[start..start + frame.len()].copy_from_slice(&frame);
                    Server::received(Some(frame.len()), true)
                }
                None => Server::received(None, false),
            },
            other => panic!("{other:?}"),
        })
    }
}

fn run(config: LanConfig, name: &'static str) -> Vec<WebReport> {
    let memory = Rc::new(RefCell::new(vec![0; WINDOW_BYTES as usize]));
    let driver = Driver {
        server: Server::new(MAC, true),
        memory: memory.clone(),
        lan: Lan::new(config),
    };
    let port = Port::open(driver, Shared(memory), 77).unwrap();
    let mut net = Manager::new(
        port,
        OpenOnly,
        Stack::new(
            MacAddress(MAC),
            Box::new(tourmaline_sim::SeededEntropy::new(0x5eed)),
        ),
        VolatileSecrets::default(),
        Timeouts::default(),
    );
    let mut web = Web::new(name, 80);
    let mut reports = Vec::new();
    for step in 0..6_000 {
        let now = step * 10;
        net.poll(Instant::from_millis(now));
        while net.next_event().is_some() {}
        if net.status().phase != Phase::Connected {
            continue;
        }
        if let Some(report) = web.poll(net.ip_mut(), now) {
            let done = matches!(report, WebReport::Answered(_) | WebReport::Failed(_));
            reports.push(report);
            if done {
                break;
            }
        }
    }
    reports
}

#[test]
fn the_request_names_the_host_and_closes() {
    assert_eq!(
        head_request("example.org"),
        b"HEAD / HTTP/1.0\r\nHost: example.org\r\nConnection: close\r\n\r\n"
    );
}

#[test]
fn only_an_http_status_line_is_an_answer() {
    assert_eq!(http_status(b"HTTP/1.1 200 OK\r\n"), Some(200));
    assert_eq!(http_status(b"HTTP/1.0 301 Moved\r\n"), Some(301));
    assert_eq!(http_status(b"HTTP/1.1 404"), Some(404));
    assert_eq!(http_status(b"HTTP/1.1 20"), None);
    assert_eq!(http_status(b"HTTP/1.1 2x0 OK"), None);
    assert_eq!(http_status(b"HEAD / HTTP/1.0\r\n"), None);
    assert_eq!(http_status(b"HTTP/2 200"), None);
    assert_eq!(http_status(b""), None);
}

#[test]
fn the_web_probe_resolves_connects_and_reads_the_answer() {
    // Le serveur d'écho de la passerelle rend la demande elle-même : ce
    // n'est pas une réponse HTTP, la sonde le dit.
    let config = LanConfig {
        tcp_echo_port: Some(80),
        ..LanConfig::default()
    }
    .with_host("web.test", Ipv4Addr::new(10, 0, 2, 2));
    assert_eq!(
        run(config, "web.test"),
        [
            WebReport::Resolved(Ipv4Addr::new(10, 0, 2, 2)),
            WebReport::Connected,
            WebReport::Failed("not an http answer"),
        ]
    );
}

#[test]
fn an_unknown_name_stops_the_web_probe() {
    assert_eq!(
        run(LanConfig::default(), "inconnu.test"),
        [WebReport::Failed("name not resolved")]
    );
}
