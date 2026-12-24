//! Une carte Wi-Fi de Quartz vue par Tourmaline : le vrai serveur du
//! protocole des trames devant le faux pilote Wi-Fi de Tourmaline et ses
//! points d'accès imaginaires ; le gestionnaire balaie, s'associe, mène la
//! vraie poignée de main WPA2 et obtient une adresse.
#![allow(clippy::unwrap_used, clippy::panic, clippy::indexing_slicing)]

use std::cell::RefCell;
use std::rc::Rc;

use jaspe_reseau::Network;
use quartz_wire::frames::{self, Action, RECEIVE_OFFSET, SEND_OFFSET, Sent, Server, WINDOW_BYTES};
use quartz_wire::wifi::{self, BSS_BYTES};
use quartz_wire::{Call, Words};
use silex_reseau::{Panel, Port, Tracker, Window, journal};
use tourmaline_link::{
    Association, Bss, Instant, Link, LinkError, LinkKind, MacAddress, Security, Ssid, Wifi,
};
use tourmaline_manager::machine::{Phase, Timeouts};
use tourmaline_manager::{
    Event, Manager, Passphrase, Profile, SecretId, SecretStore, VolatileSecrets,
};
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
    /// La carte refuse de quitter le réseau : elle y reste.
    refuse_leave: bool,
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
            Action::Disassociate if self.refuse_leave => frames::done(false),
            Action::Disassociate => {
                self.card.disassociate();
                frames::done(true)
            }
            Action::Keys { group_index } => {
                let keys = self.bytes(SEND_OFFSET, 32);
                frames::done(
                    self.card
                        // Quartz 0.39 ne transmet pas le compteur de groupe.
                        .install_keys(&keys[..16], &keys[16..], group_index, 0)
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
            rsne: None,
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
        refuse_leave: false,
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
        wifi.install_keys(&[1; 32], &[2; 16], 1, 0),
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
        Stack::new(
            MacAddress(MAC),
            Box::new(tourmaline_sim::SeededEntropy::new(0x5eed)),
        ),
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

/// Un tour de la boucle du service, reprise du port comprise.
fn turn(net: &mut Net, now: u64) {
    net.link_mut().recover(now);
    net.link_mut().refresh();
    net.poll(Instant::from_millis(now));
}

/// La carte refuse de quitter le réseau : rien ne dit que la coupure est
/// faite, donc plus aucune trame ne passe, dans aucun sens, et le port n'est
/// pas rouvert tant qu'elle n'est pas confirmée. Confirmée, il resert.
#[test]
fn a_cut_the_card_refuses_leaves_the_port_dead_until_confirmed() {
    let (port, _) = port(vec![ap(1, "Maison", -50, None)]);
    let mut net: Net = Manager::new(
        port,
        Wpa2Supplicant::new(CounterNonces::new(0x3c)),
        Stack::new(
            MacAddress(MAC),
            Box::new(tourmaline_sim::SeededEntropy::new(0x5eed)),
        ),
        VolatileSecrets::default(),
        Timeouts::default(),
    );
    net.add_profile(Profile::wifi(ssid("Maison"), Security::Open));
    let mut now = 0;
    while net.status().phase != Phase::Connected {
        assert!(now < 10_000, "pas connecté : {:?}", net.status());
        turn(&mut net, now);
        now += 10;
    }
    net.link_mut().link_mut().refuse_leave = true;
    net.forget(&ssid("Maison"), Instant::from_millis(now));
    for _ in 0..1_000 {
        turn(&mut net, now);
        now += 10;
        assert!(net.link().uncut());
        assert!(!net.link().is_up(), "lien rendu sans coupure confirmée");
        assert_eq!(net.link_mut().transmit(&[0; 60]), Err(LinkError::Down));
        assert_eq!(net.link_mut().receive(&mut [0; 1514]), None);
        assert_ne!(net.status().phase, Phase::Connected);
    }
    net.link_mut().link_mut().refuse_leave = false;
    for _ in 0..300 {
        turn(&mut net, now);
        now += 10;
    }
    assert!(!net.link().uncut(), "jamais redemandée");
    assert!(!net.link().is_up(), "la carte tient encore le réseau");
    net.add_profile(Profile::wifi(ssid("Maison"), Security::Open));
    for _ in 0..3_000 {
        turn(&mut net, now);
        now += 10;
    }
    assert_eq!(net.status().phase, Phase::Connected);
}

/// Tout ce que le service dit d'une vie en Wi-Fi — carte, balayage, phrase
/// demandée, refusée puis donnée, adresse, réseaux enregistrés, panneau —
/// ne porte ni nom de réseau, ni adresse de borne entière, ni phrase, ni
/// sortie `Debug`.
#[test]
fn the_journal_never_names_a_network_nor_an_access_point() {
    let names = ["Maison-des-Essais", "Café du Voisin"];
    let phrases = ["cle-de-maison", "mauvaise-phrase"];
    let (port, _) = port(vec![
        ap(1, names[0], -50, Some(phrases[0])),
        ap(2, names[1], -70, None),
    ]);
    let mut net: Net = Manager::new(
        port,
        Wpa2Supplicant::new(CounterNonces::new(0x3c)),
        Stack::new(
            MacAddress(MAC),
            Box::new(tourmaline_sim::SeededEntropy::new(0x5eed)),
        ),
        VolatileSecrets::default(),
        Timeouts::default(),
    );
    let mut lines = vec![
        journal::card(true, MacAddress(MAC)),
        journal::saved(&ssid(names[0]), true),
        journal::saved(&ssid(names[1]), false),
    ];
    let mut tracker = Tracker::default();
    let mut asked = false;
    let mut given = 0;
    let mut now = 0;
    while net.status().phase != Phase::Connected {
        assert!(now < 120_000, "pas connecté : {:?}", net.status());
        net.link_mut().refresh();
        net.poll(Instant::from_millis(now));
        while let Some(event) = net.next_event() {
            tracker.observe(&event);
            lines.extend(journal::event(&event));
            if matches!(event, Event::ScanCompleted) {
                for (at, bss) in net.networks().iter().enumerate() {
                    lines.push(journal::network(at + 1, bss));
                }
            }
        }
        if !asked && !net.networks().is_empty() {
            asked = net
                .connect(&ssid(names[0]), Instant::from_millis(now))
                .is_ok();
        }
        if net.status().phase == Phase::AwaitingPassphrase {
            // La mauvaise d'abord, puis la bonne.
            let phrase = if given == 0 { phrases[1] } else { phrases[0] };
            given += 1;
            assert!(net.provide_passphrase(
                &ssid(names[0]),
                Passphrase::new(phrase.as_bytes()).unwrap(),
                true,
                Instant::from_millis(now)
            ));
        }
        now += 10;
    }
    while let Some(event) = net.next_event() {
        tracker.observe(&event);
        lines.extend(journal::event(&event));
    }
    let mut panel = Panel {
        manager: &mut net,
        tracker: &mut tracker,
        now: Instant::from_millis(now),
    };
    let status = panel.status().unwrap();
    assert_eq!(
        status.ssid.as_deref(),
        Some(names[0]),
        "l'écran, lui, le montre"
    );
    // Quartz ne rapporte pas l'élément RSN : la connexion le dit.
    lines.extend(journal::announcement(net.status().announcement));
    lines.push(journal::panel(&status));
    let lines: Vec<String> = lines.iter().map(|line| String::from(&**line)).collect();

    for expected in [
        "wifi card 02:00:00:xx:xx:xx",
        "saved wifi network, name of 17 bytes from the boot image",
        "saved wifi network, name of 15 bytes",
        "network 1: name of 17 bytes, 02:aa:00:xx:xx:xx, channel 6, -50 dBm, WPA2",
        "network 2: name of 15 bytes, 02:aa:00:xx:xx:xx, channel 6, -70 dBm, open",
        "passphrase needed, none saved",
        "passphrase needed, the last one was refused",
        "Connected",
        "connected, announced security not verifiable (not reported by the driver)",
    ] {
        assert!(
            lines.iter().any(|l| l == expected),
            "{expected} : {lines:#?}"
        );
    }
    assert!(lines.iter().any(|l| l.starts_with("address ")));
    for line in &lines {
        assert!(line.len() <= 120, "coupée par le journal : {line}");
        for secret in names.iter().chain(&phrases) {
            assert!(!line.contains(secret), "{line}");
        }
        for mac in [
            "02:aa:00:00:00:01",
            "02:aa:00:00:00:02",
            "02:00:00:00:00:20",
        ] {
            assert!(!line.contains(mac), "{line}");
        }
        for debug in ["Ssid(", "MacAddress(", "Passphrase", " { "] {
            assert!(
                !line.contains(debug) || line == "AwaitingPassphrase",
                "{line}"
            );
        }
    }
}

/// `say` ne prend qu'une `Line`, et rien d'autre dans le service n'appelle
/// le noyau pour écrire au journal : le contourner demande de changer
/// `say` ou cet essai.
#[test]
fn the_service_has_one_way_to_the_journal_and_it_takes_a_line() {
    let source = include_str!("../src/service.rs");
    let (before, rest) = source.split_once("\nfn say(line: &Line) {\n").unwrap();
    let (say, after) = rest.split_once("\n}\n").unwrap();
    assert!(say.contains("log_write(") && say.contains("debug_write("));
    for outside in [before, after] {
        for call in [
            "log_write(",
            "debug_write(",
            "LogWrite",
            "DebugWrite",
            "leak(",
        ] {
            assert!(!outside.contains(call), "{call}");
        }
    }
    // Seule la sonde de l'image d'essai compose ses lignes.
    let (code, sonde) = after.split_once("\nmod sonde {").unwrap();
    let (_, code_after) = sonde.split_once("\n}\n").unwrap();
    for text in [before, code, code_after] {
        assert!(!text.contains("Line::probe("));
    }
}

/// Le service ne met lui-même en forme ni nom de réseau, ni point d'accès,
/// ni sortie `Debug` : ses lignes passent par `journal`. La sonde de
/// l'image d'essai (`mod sonde`), qui ne parle que de ses serveurs
/// d'essai, est mise à part.
#[test]
fn the_service_formats_no_network_by_itself() {
    let source = include_str!("../src/service.rs");
    let (before, rest) = source.split_once("\nmod sonde {").unwrap();
    let (_, after) = rest.split_once("\n}\n").unwrap();
    let code = |line: &&str| !line.trim_start().starts_with("//");
    for line in before.lines().chain(after.lines()).filter(code) {
        for forbidden in [
            ":?}",
            ":#?}",
            "{ssid",
            "{mac",
            "{bss",
            "bss.ssid",
            "bss.bssid",
        ] {
            assert!(!line.contains(forbidden), "{line}");
        }
    }
}
