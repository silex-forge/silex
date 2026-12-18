//! Une carte Wi-Fi de Quartz vue par Tourmaline : le vrai serveur du
//! protocole des trames devant le faux pilote Wi-Fi de Tourmaline et ses
//! points d'accès imaginaires ; le gestionnaire balaie, s'associe, mène la
//! vraie poignée de main WPA2 et obtient une adresse.
#![allow(clippy::unwrap_used, clippy::panic, clippy::indexing_slicing)]

use std::cell::RefCell;
use std::rc::Rc;

use quartz_wire::frames::{self, Action, RECEIVE_OFFSET, SEND_OFFSET, Sent, Server, WINDOW_BYTES};
use quartz_wire::wifi::{self, BSS_BYTES};
use quartz_wire::{Call, Words};
use silex_reseau::{Port, Window};
use tourmaline_link::{
    Association, Bss, Instant, Link, LinkError, LinkKind, MacAddress, Security, Ssid, Wifi,
};
use tourmaline_manager::machine::{Phase, Timeouts};
use tourmaline_manager::{Manager, Passphrase, Profile, SecretId, SecretStore, VolatileSecrets};
use tourmaline_sim::{AccessPoint, CounterNonces, Lan, LanConfig, SimWifi, WifiHandle};
use tourmaline_stack::Stack;
use tourmaline_wpa::Wpa2Supplicant;

const MAC: [u8; 6] = [0x02, 0, 0, 0, 0, 0x20];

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

/// Le pilote : le serveur des trames d'une carte Wi-Fi devant le faux
/// pilote de Tourmaline.
struct Driver {
    server: Server,
    memory: Memory,
    card: SimWifi,
    found: Vec<Bss>,
}

fn code(security: Security) -> wifi::Security {
    match security {
        Security::Open => wifi::Security::Open,
        Security::Wep => wifi::Security::Wep,
        Security::Wpa2Personal => wifi::Security::Wpa2Personal,
        Security::Wpa3Personal => wifi::Security::Wpa3Personal,
        Security::Enterprise => wifi::Security::Enterprise,
    }
}

impl Driver {
    fn bytes(&self, offset: u64, len: usize) -> Vec<u8> {
        let start = offset as usize;
        self.memory.borrow()[start..start + len].to_vec()
    }

    fn put(&self, offset: u64, bytes: &[u8]) {
        let start = offset as usize;
        self.memory.borrow_mut()[start..start + bytes.len()].copy_from_slice(bytes);
    }

    fn act(&mut self, action: Action) -> Words {
        match action {
            Action::Reply(words) => words,
            Action::Attach { caller } => self.server.attached(caller, WINDOW_BYTES),
            Action::Send { len } => {
                let frame = self.bytes(SEND_OFFSET, len);
                Server::sent(match self.card.transmit(&frame) {
                    Ok(()) => Sent::Queued,
                    Err(LinkError::Busy) => Sent::Full,
                    Err(_) => Sent::Failed,
                })
            }
            Action::Receive => {
                let mut frame = [0; 1514];
                let len = self.card.receive(&mut frame);
                if let Some(len) = len {
                    self.put(RECEIVE_OFFSET, &frame[..len]);
                }
                Server::received(len, len.is_some())
            }
            Action::Detach => frames::done(true),
            // `arret` seul le demande, jamais `reseau`.
            Action::PowerDown => frames::done(true),
            Action::Scan => Server::scanning(self.card.start_scan().is_ok()),
            Action::ScanState => {
                let results = self.card.scan_results();
                if let Some(found) = &results {
                    self.found.clone_from(found);
                }
                Server::scan_state(results.map(|found| found.len()))
            }
            Action::ScanResult { index } => match self.found.get(index) {
                Some(bss) => {
                    let mut ssid = [0; 32];
                    let name = bss.ssid.as_bytes();
                    ssid[..name.len()].copy_from_slice(name);
                    let encoded = wifi::Bss {
                        bssid: bss.bssid.0,
                        ssid,
                        ssid_len: name.len() as u8,
                        channel: bss.channel,
                        signal_dbm: bss.signal_dbm,
                        security: code(bss.security),
                    }
                    .encode();
                    self.put(RECEIVE_OFFSET, &encoded);
                    Server::scan_result(true)
                }
                None => Server::scan_result(false),
            },
            Action::Associate => {
                let bytes: [u8; BSS_BYTES] = self.bytes(SEND_OFFSET, BSS_BYTES).try_into().unwrap();
                let wanted = wifi::Bss::decode(&bytes).unwrap();
                let bss = self
                    .found
                    .iter()
                    .find(|bss| bss.bssid.0 == wanted.bssid)
                    .cloned();
                frames::done(bss.is_some_and(|bss| self.card.associate(&bss).is_ok()))
            }
            Action::Association => {
                let state = match self.card.association() {
                    Association::Idle => wifi::Association::Idle,
                    Association::Pending => wifi::Association::Pending,
                    Association::Associated => wifi::Association::Associated,
                    Association::Failed => wifi::Association::Failed,
                };
                self.server.set_link(state == wifi::Association::Associated);
                Server::association(state)
            }
            Action::Disassociate => {
                self.card.disassociate();
                frames::done(true)
            }
            Action::Keys { group_index } => {
                let keys = self.bytes(SEND_OFFSET, 32);
                frames::done(
                    self.card
                        .install_keys(&keys[..16], &keys[16..], group_index)
                        .is_ok(),
                )
            }
        }
    }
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
        let action = self.server.decide(&call);
        Ok(self.act(action))
    }
}

fn ssid(name: &str) -> Ssid {
    Ssid::new(name.as_bytes()).unwrap()
}

fn ap(last: u8, name: &str, signal_dbm: i8, passphrase: Option<&str>) -> AccessPoint {
    let security = if passphrase.is_some() {
        Security::Wpa2Personal
    } else {
        Security::Open
    };
    AccessPoint::new(
        Bss {
            bssid: MacAddress([0x02, 0xaa, 0, 0, 0, last]),
            ssid: ssid(name),
            channel: 6,
            signal_dbm,
            security,
        },
        passphrase.map(str::as_bytes),
        Lan::new(LanConfig::default()),
    )
}

fn port(aps: Vec<AccessPoint>) -> (Port<Driver, Shared>, WifiHandle) {
    let (card, handle) = SimWifi::new(MacAddress(MAC), aps);
    let memory = Rc::new(RefCell::new(vec![0; WINDOW_BYTES as usize]));
    let driver = Driver {
        server: Server::wifi(MAC),
        memory: memory.clone(),
        card,
        found: Vec::new(),
    };
    (Port::open(driver, Shared(memory), 77).unwrap(), handle)
}

#[test]
fn a_wifi_card_is_a_wifi_link_down_until_associated() {
    let (mut port, _) = port(vec![ap(1, "Maison", -50, None)]);
    assert_eq!(port.kind(), LinkKind::Wifi);
    assert_eq!(port.mac(), MacAddress(MAC));
    assert!(!port.is_up());
    assert!(port.wifi().is_some());
    assert_eq!(port.transmit(&[0; 60]), Err(LinkError::Down));
}

#[test]
fn the_scan_crosses_the_window() {
    let (mut port, _) = port(vec![
        ap(1, "Maison", -50, Some("cle-de-maison")),
        ap(2, "Café", -70, None),
    ]);
    let wifi = port.wifi().unwrap();
    wifi.start_scan().unwrap();
    let mut found = None;
    for _ in 0..10 {
        found = wifi.scan_results();
        if found.is_some() {
            break;
        }
    }
    let mut found = found.unwrap();
    found.sort_by_key(|bss| bss.bssid.0);
    assert_eq!(found.len(), 2);
    assert_eq!(found[0].ssid, ssid("Maison"));
    assert_eq!(found[0].security, Security::Wpa2Personal);
    assert_eq!(found[0].signal_dbm, -50);
    assert_eq!(found[1].ssid, ssid("Café"));
    assert_eq!(found[1].security, Security::Open);
}

#[test]
fn keys_must_be_ccmp_and_are_not_left_in_the_window() {
    let (mut port, handle) = port(vec![ap(1, "Maison", -50, Some("cle-de-maison"))]);
    let wifi = port.wifi().unwrap();
    assert_eq!(
        wifi.install_keys(&[1; 32], &[2; 16], 1),
        Err(LinkError::Rejected)
    );
    assert_eq!(handle.installed_keys(), None);
}

type Net = Manager<Port<Driver, Shared>, Wpa2Supplicant<CounterNonces>, Stack, VolatileSecrets>;

#[test]
fn the_manager_joins_a_wpa2_network_through_the_card() {
    let (port, handle) = port(vec![
        ap(1, "Voisin", -40, Some("voisin-secret")),
        ap(2, "Maison", -60, Some("cle-de-maison")),
    ]);
    let mut net: Net = Manager::new(
        port,
        Wpa2Supplicant::new(CounterNonces::new(0x3c)),
        Stack::new(MacAddress(MAC), 0x5eed),
        VolatileSecrets::default(),
        Timeouts::default(),
    );
    net.add_profile(Profile::wifi(ssid("Maison"), Security::Wpa2Personal));
    net.secrets_mut()
        .store(
            &SecretId::wifi(&ssid("Maison")),
            &Passphrase::new(b"cle-de-maison").unwrap(),
        )
        .unwrap();
    let mut now = 0;
    while net.status().phase != Phase::Connected {
        assert!(now < 10_000, "pas connecté : {:?}", net.status());
        net.link_mut().refresh();
        net.poll(Instant::from_millis(now));
        now += 10;
    }
    assert_eq!(net.status().ssid, Some(ssid("Maison")));
    assert!(net.status().address.is_some());
    assert!(handle.handshake_complete());
    assert!(handle.installed_keys().is_some());
    assert!(net.link().is_up());
    // Les clés ne restent pas dans la fenêtre.
    let (pairwise, group) = handle.installed_keys().unwrap();
    let memory = net.link_mut().link_mut().memory.borrow().clone();
    for key in [pairwise, group] {
        assert!(!memory.windows(16).any(|bytes| bytes == key));
    }
}
