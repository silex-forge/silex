//! Le panneau Réseau de Réglages devant le vrai gestionnaire de
//! Tourmaline : le protocole de `jaspe_reseau` (client et `serve`), le
//! [`Panel`] du service, le faux pilote Wi-Fi de Tourmaline et ses points
//! d'accès imaginaires, la vraie poignée de main WPA2.
#![allow(clippy::unwrap_used, clippy::panic, clippy::indexing_slicing)]

use std::cell::RefCell;
use std::rc::Rc;

use jaspe_reseau::{Client, Error, Failure, Link, LinkError, Network, Phase, Prompt, Security};
use silex_reseau::kept::{decode, encode};
use silex_reseau::{Panel, Tracker};
use tourmaline_link::{Bss, Instant, MacAddress, Ssid};
use tourmaline_manager::machine::Timeouts;
use tourmaline_manager::{Manager, VolatileSecrets};
use tourmaline_sim::{
    AccessPoint, CounterNonces, Lan, LanConfig, SimEthernet, SimWifi, WifiHandle,
};
use tourmaline_stack::Stack;
use tourmaline_wpa::Wpa2Supplicant;

const MAC: MacAddress = MacAddress([0x02, 0, 0, 0, 0, 0x20]);

type WifiManager = Manager<SimWifi, Wpa2Supplicant<CounterNonces>, Stack, VolatileSecrets>;

fn ssid(name: &str) -> Ssid {
    Ssid::new(name.as_bytes()).unwrap()
}

fn ap(last: u8, name: &str, signal_dbm: i8, passphrase: Option<&str>) -> AccessPoint {
    let security = if passphrase.is_some() {
        tourmaline_link::Security::Wpa2Personal
    } else {
        tourmaline_link::Security::Open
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

/// Le service : le gestionnaire, ce que ses événements ont dit, l'heure.
struct Service {
    manager: WifiManager,
    tracker: Tracker,
    now: u64,
}

impl Service {
    fn new(aps: Vec<AccessPoint>) -> Rc<RefCell<Self>> {
        Self::with_handle(aps).0
    }

    fn with_handle(aps: Vec<AccessPoint>) -> (Rc<RefCell<Self>>, WifiHandle) {
        let (link, handle) = SimWifi::new(MAC, aps);
        let manager = Manager::new(
            link,
            Wpa2Supplicant::new(CounterNonces::new(0x3c)),
            Stack::new(MAC, 0x5eed),
            VolatileSecrets::default(),
            Timeouts::default(),
        );
        let service = Rc::new(RefCell::new(Self {
            manager,
            tracker: Tracker::default(),
            now: 0,
        }));
        (service, handle)
    }

    /// Fait tourner le gestionnaire `span` ms, par pas de 10 ms, comme la
    /// boucle du service entre deux demandes.
    fn run(&mut self, span: u64) {
        let end = self.now + span;
        while self.now < end {
            self.manager.poll(Instant::from_millis(self.now));
            while let Some(event) = self.manager.next_event() {
                self.tracker.observe(&event);
            }
            self.now += 10;
        }
    }
}

/// La liste des réseaux vus, par le client.
fn listed(net: &mut Client<Wire>) -> Vec<jaspe_reseau::Visible> {
    let mut out = Vec::new();
    net.networks(&mut out).unwrap();
    out
}

/// Le lien du client : chaque demande servie par `jaspe_reseau::serve`
/// devant le [`Panel`], comme le service le fait à l'aiguillage.
struct Wire(Rc<RefCell<Service>>);

impl Link for Wire {
    fn call(&mut self, request: &[u8], reply: &mut Vec<u8>) -> Result<(), LinkError> {
        let mut service = self.0.borrow_mut();
        let Service {
            manager,
            tracker,
            now,
        } = &mut *service;
        let mut panel = Panel {
            manager,
            tracker,
            now: Instant::from_millis(*now),
        };
        reply.clear();
        jaspe_reseau::serve(&mut panel, request, reply);
        Ok(())
    }
}

/// Balayage, liste (un nom une fois, du plus fort au plus faible),
/// phrase demandée, refusée, puis acceptée : connecté, adresse donnée,
/// réseau gardé ; déconnexion, oubli.
#[test]
fn the_settings_panel_drives_the_manager() {
    let service = Service::new(vec![
        ap(1, "Maison", -55, Some("cle-de-maison")),
        ap(2, "Café", -40, None),
        ap(3, "Maison", -70, Some("cle-de-maison")),
    ]);
    let mut net = Client::new(Wire(Rc::clone(&service)));
    net.scan().unwrap();
    service.borrow_mut().run(1_000);
    let seen = listed(&mut net);
    let names: Vec<_> = seen.iter().map(|v| v.ssid.as_str()).collect();
    assert_eq!(names, ["Café", "Maison"]);
    assert_eq!(seen[1].security, Security::Wpa2Personal);
    assert_eq!(seen[1].signal_dbm, -55);
    assert!(!seen[1].known);

    let status = net.status().unwrap();
    assert!(status.wifi);
    assert_eq!(status.phase, Phase::Disconnected);
    assert_eq!(net.connect("Ailleurs"), Err(Error::Unknown));

    net.connect("Maison").unwrap();
    service.borrow_mut().run(200);
    let status = net.status().unwrap();
    assert_eq!(status.phase, Phase::AwaitingPassphrase);
    assert_eq!(status.prompt, Some(Prompt::Missing));
    assert_eq!(status.ssid.as_deref(), Some("Maison"));

    net.passphrase("Maison", b"pas-la-bonne", true).unwrap();
    service.borrow_mut().run(5_000);
    let status = net.status().unwrap();
    assert_eq!(status.phase, Phase::AwaitingPassphrase, "{status:?}");
    assert_eq!(status.prompt, Some(Prompt::Rejected));

    net.passphrase("Maison", b"cle-de-maison", true).unwrap();
    service.borrow_mut().run(5_000);
    let status = net.status().unwrap();
    assert_eq!(status.phase, Phase::Connected, "{status:?}");
    let address = status.address.unwrap();
    assert!(address.prefix > 0 && address.prefix <= 32);
    assert_eq!(status.prompt, None);
    assert_eq!(status.failure, None);

    // Gardé : la liste le dit, le texte des réseaux le porte.
    assert!(
        listed(&mut net)
            .iter()
            .any(|v| v.ssid == "Maison" && v.known)
    );
    {
        let mut service = service.borrow_mut();
        let manager = &mut service.manager;
        let profiles = manager.profiles().clone();
        let text = encode(&profiles, manager.secrets_mut());
        let (found, _) = decode(&text);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].0, ssid("Maison"));
    }

    net.disconnect().unwrap();
    service.borrow_mut().run(100);
    assert_eq!(net.status().unwrap().phase, Phase::Disconnected);

    net.forget("Maison").unwrap();
    {
        let mut service = service.borrow_mut();
        let manager = &mut service.manager;
        let profiles = manager.profiles().clone();
        assert!(encode(&profiles, manager.secrets_mut()).is_empty());
    }
    assert!(!listed(&mut net).iter().any(|v| v.known));
    assert_eq!(net.forget("Maison"), Err(Error::Unknown));
}

/// Une phrase trop courte est refusée par le protocole, sans atteindre le
/// gestionnaire ; un réseau parti hors de portée fait abandonner, le
/// panneau le dit jusqu'à la demande suivante.
#[test]
fn bad_passphrases_and_failures_are_reported() {
    let (service, handle) = Service::with_handle(vec![ap(1, "Café", -40, None)]);
    let mut net = Client::new(Wire(Rc::clone(&service)));
    service.borrow_mut().run(1_000);
    assert_eq!(
        net.passphrase("Café", b"court", false),
        Err(Error::BadPassphrase)
    );
    assert!(service.borrow().manager.profiles().iter().next().is_none());
    handle.set_in_range(MacAddress([0x02, 0xaa, 0, 0, 0, 1]), false);
    net.connect("Café").unwrap();
    service.borrow_mut().run(30_000);
    let status = net.status().unwrap();
    assert_eq!(status.phase, Phase::Disconnected, "{status:?}");
    assert_eq!(status.failure, Some(Failure::Association));
    net.scan().unwrap();
    assert_eq!(net.status().unwrap().failure, None);
}

/// Une carte filaire : le panneau dit « pas de Wi-Fi » et refuse de se
/// connecter à un réseau ; l'adresse obtenue par DHCP est donnée.
#[test]
fn a_wired_card_shows_its_address() {
    let (link, _handle) = SimEthernet::new(MAC, Lan::new(LanConfig::default()));
    let mut manager = Manager::new(
        link,
        tourmaline_manager::OpenOnly,
        Stack::new(MAC, 0x5eed),
        VolatileSecrets::default(),
        Timeouts::default(),
    );
    let mut tracker = Tracker::default();
    let mut now = 0;
    while manager.status().address.is_none() && now < 10_000 {
        manager.poll(Instant::from_millis(now));
        now += 10;
    }
    let mut panel = Panel {
        manager: &mut manager,
        tracker: &mut tracker,
        now: Instant::from_millis(now),
    };
    let status = panel.status().unwrap();
    assert!(!status.wifi);
    assert_eq!(status.phase, Phase::Connected);
    assert!(status.address.is_some());
    assert_eq!(panel.connect("Maison"), Err(Error::Refused));
}
