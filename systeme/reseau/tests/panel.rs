//! Le panneau Réseau de Réglages devant le vrai gestionnaire de
//! Tourmaline : le protocole de `jaspe_reseau` (client et `serve`), le
//! [`Panel`] du service, le faux pilote Wi-Fi de Tourmaline et ses points
//! d'accès imaginaires, la vraie poignée de main WPA2.
#![allow(clippy::unwrap_used, clippy::panic, clippy::indexing_slicing)]

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use jaspe_reglages::{Backend, BackendError};
use jaspe_reseau::{Client, Error, Failure, Link, LinkError, Network, Phase, Prompt, Security};
use silex_pilotes::reseau::{Band, Downgrades, State, Watch};
use silex_reseau::kept::{
    Keeper, Saved, Turn, Volume, adopt, decode, encode, forget_secrets, take_back,
};
use silex_reseau::{Panel, Tracker};
use tourmaline_link::{Bss, Instant, MacAddress, Ssid};
use tourmaline_manager::machine::Timeouts;
use tourmaline_manager::{Manager, Passphrase, Profile, SecretId, SecretStore, VolatileSecrets};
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
            rsne: None,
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
            Stack::new(MAC, Box::new(tourmaline_sim::SeededEntropy::new(0x5eed))),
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
/// devant le [`Panel`], comme le service le fait au bureau.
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
        Stack::new(MAC, Box::new(tourmaline_sim::SeededEntropy::new(0x5eed))),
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

/// Un réseau retenu avec une phrase, dont seul un jumeau ouvert est en
/// vue : refusé, rien n'est rejoint, et le bureau sait le dire autrement
/// qu'une sécurité non prise en charge ; oublié, il se rejoint.
#[test]
fn an_open_twin_of_a_saved_network_is_refused_and_named_a_downgrade() {
    let service = Service::new(vec![ap(1, "Maison", -40, None)]);
    {
        let mut service = service.borrow_mut();
        let ssid = Ssid::new(b"Maison").unwrap();
        service
            .manager
            .secrets_mut()
            .store(
                &SecretId::wifi(&ssid),
                &Passphrase::new(b"cle-de-maison").unwrap(),
            )
            .unwrap();
        service.manager.add_profile(Profile {
            ssid,
            security: tourmaline_link::Security::Wpa2Personal,
            autoconnect: false,
        });
        service.run(1_000);
    }
    // « Verrouiller maintenant » : la phrase oubliée, le réseau l'est moins.
    let profiles = service.borrow().manager.profiles().clone();
    forget_secrets(&profiles, service.borrow_mut().manager.secrets_mut());
    let watch = Rc::new(Watch::default());
    let asked = Rc::clone(&service);
    let state = move || {
        Some(State {
            downgrade: asked.borrow().tracker.downgrade(),
            ..State::default()
        })
    };
    let client = Client::new(Wire(Rc::clone(&service)));
    let mut net = Downgrades::new(client, state, Rc::clone(&watch));
    assert_eq!(net.connect("Maison"), Err(Error::Refused));
    assert_eq!(watch.band(), Some(Band::Weaker));
    service.borrow_mut().run(5_000);
    assert_eq!(net.status().unwrap().phase, Phase::Disconnected);
    net.forget("Maison").unwrap();
    assert_eq!(watch.band(), None, "oublié : plus rien à dire");
    net.connect("Maison").unwrap();
    service.borrow_mut().run(10_000);
    assert_eq!(net.status().unwrap().phase, Phase::Connected);
}

/// Un volume fermé au démarrage : le fichier ne se lit pas avant la phrase.
#[derive(Clone)]
struct Locked {
    text: Rc<RefCell<Vec<u8>>>,
    open: Rc<Cell<bool>>,
}

impl Locked {
    fn new(text: &str) -> Self {
        Self {
            text: Rc::new(RefCell::new(text.as_bytes().to_vec())),
            open: Rc::new(Cell::new(false)),
        }
    }

    fn text(&self) -> String {
        String::from_utf8(self.text.borrow().clone()).unwrap()
    }
}

impl Backend for Locked {
    fn load(&mut self) -> Result<Option<Vec<u8>>, BackendError> {
        self.open
            .get()
            .then(|| Some(self.text.borrow().clone()))
            .ok_or(BackendError)
    }
    fn save(&mut self, bytes: &[u8]) -> Result<(), BackendError> {
        if !self.open.get() {
            return Err(BackendError);
        }
        *self.text.borrow_mut() = bytes.to_vec();
        Ok(())
    }
}

impl Service {
    /// Le volume s'ouvre : le fichier relu, repris, puis réécrit s'il le
    /// faut, comme la boucle du service.
    fn unlock(&mut self, volume: &Locked, keeper: &mut Keeper) -> (usize, usize, Saved) {
        volume.open.set(true);
        let Turn::Opened((found, _)) = keeper.follow(Volume::Open) else {
            panic!("fichier pas relu");
        };
        let now = Instant::from_millis(self.now);
        let taken = take_back(&mut self.manager, keeper, found, now);
        (taken.adopted, taken.twins, self.save(keeper))
    }

    fn save(&mut self, keeper: &mut Keeper) -> Saved {
        let profiles = self.manager.profiles().clone();
        keeper.update(&profiles, self.manager.secrets_mut())
    }

    fn security(&self, name: &str) -> Option<tourmaline_link::Security> {
        let found = self.manager.profiles().find(&ssid(name));
        found.map(|p| p.security)
    }
}

const MAISON: &str = "ssid=Maison\npsk=cle-de-maison\n";

/// Volume fermé au démarrage : un jumeau ouvert d'un réseau retenu, que
/// rien ne permet de reconnaître, est rejoint à la demande. Au
/// déverrouillage le réseau protégé l'emporte : le jumeau est coupé, le
/// fichier garde la phrase, et seul le vrai est rejoint ensuite.
#[test]
fn unlocking_drops_an_open_twin_joined_while_the_volume_was_closed() {
    let (service, handle) = Service::with_handle(vec![
        ap(1, "Maison", -40, None),
        ap(2, "Maison", -60, Some("cle-de-maison")),
    ]);
    handle.set_in_range(MacAddress([0x02, 0xaa, 0, 0, 0, 2]), false);
    let volume = Locked::new(MAISON);
    let (mut keeper, _) = Keeper::open(Some(Box::new(volume.clone())));
    assert!(keeper.unknown_yet());
    let mut net = Client::new(Wire(Rc::clone(&service)));
    service.borrow_mut().run(1_000);
    net.connect("Maison").unwrap();
    service.borrow_mut().run(5_000);
    assert_eq!(net.status().unwrap().phase, Phase::Connected);

    let unlocked = service.borrow_mut().unlock(&volume, &mut keeper);
    assert_eq!(unlocked, (1, 1, Saved::Unchanged));
    assert!(!keeper.unknown_yet());
    assert_eq!(volume.text(), MAISON, "la phrase retenue est perdue");
    assert_eq!(
        service.borrow().security("Maison"),
        Some(tourmaline_link::Security::Wpa2Personal)
    );
    assert_eq!(net.status().unwrap().phase, Phase::Disconnected);
    // Le jumeau seul en vue n'est plus rejoint, ni seul ni à la demande.
    service.borrow_mut().run(60_000);
    assert_eq!(net.status().unwrap().phase, Phase::Disconnected);
    assert_eq!(net.connect("Maison"), Err(Error::Refused));
    // Le vrai revient en vue : rejoint seul, avec la phrase du fichier.
    handle.set_in_range(MacAddress([0x02, 0xaa, 0, 0, 0, 2]), true);
    service.borrow_mut().run(60_000);
    assert_eq!(net.status().unwrap().phase, Phase::Connected);
    assert_eq!(
        service.borrow_mut().save(&mut keeper),
        Saved::Unchanged,
        "{}",
        volume.text()
    );
}

/// Un réseau ouvert rejoint tant que les réseaux retenus ne sont pas connus
/// reste joint, mais n'est pas retenu ; oublié puis choisi de nouveau, il
/// l'est.
#[test]
fn an_open_network_joined_while_the_volume_was_closed_is_not_saved() {
    let service = Service::new(vec![ap(1, "Gare", -40, None)]);
    let volume = Locked::new(MAISON);
    let (mut keeper, _) = Keeper::open(Some(Box::new(volume.clone())));
    let mut net = Client::new(Wire(Rc::clone(&service)));
    service.borrow_mut().run(1_000);
    net.connect("Gare").unwrap();
    service.borrow_mut().run(5_000);
    let unlocked = service.borrow_mut().unlock(&volume, &mut keeper);
    assert_eq!(unlocked, (1, 0, Saved::Unchanged));
    assert_eq!(volume.text(), MAISON);
    assert_eq!(net.status().unwrap().phase, Phase::Connected);
    net.forget("Gare").unwrap();
    assert_eq!(service.borrow_mut().save(&mut keeper), Saved::Unchanged);
    net.connect("Gare").unwrap();
    assert_eq!(service.borrow_mut().save(&mut keeper), Saved::Written);
    assert_eq!(volume.text(), format!("{MAISON}\nssid=Gare\n"));
}

/// Le volume fermé puis rouvert entre deux contrôles de `reseau` : aucun
/// changement d'état n'est vu, et pourtant un réseau ouvert rejoint dans
/// l'intervalle n'est pas retenu ; choisi de nouveau, il l'est.
#[test]
fn an_open_network_joined_during_an_unseen_lock_is_not_saved() {
    let service = Service::new(vec![ap(1, "Gare", -40, None)]);
    let volume = Locked::new(MAISON);
    volume.open.set(true);
    let (mut keeper, (found, _)) = Keeper::open(Some(Box::new(volume.clone())));
    for (ssid, passphrase) in found {
        adopt(&mut service.borrow_mut().manager, ssid, passphrase);
    }
    let mut net = Client::new(Wire(Rc::clone(&service)));
    service.borrow_mut().run(1_000);
    volume.open.set(false);
    net.connect("Gare").unwrap();
    // La boucle du service écrit au même tour que la demande.
    assert_ne!(service.borrow_mut().save(&mut keeper), Saved::Written);
    volume.open.set(true);
    assert!(matches!(keeper.follow(Volume::Open), Turn::Same));
    service.borrow_mut().run(5_000);
    assert_eq!(net.status().unwrap().phase, Phase::Connected);
    assert_eq!(service.borrow_mut().save(&mut keeper), Saved::Unchanged);
    assert_eq!(volume.text(), MAISON);
    net.forget("Gare").unwrap();
    service.borrow_mut().save(&mut keeper);
    net.connect("Gare").unwrap();
    assert_eq!(service.borrow_mut().save(&mut keeper), Saved::Written);
    assert_eq!(volume.text(), format!("{MAISON}\nssid=Gare\n"));
}

/// Le réseau protégé du fichier l'emporte à l'écriture même : ni un jumeau
/// ouvert rejoint pendant une fermeture que rien n'a montrée, ni une phrase
/// absente de la mémoire ne l'abaissent ou ne l'effacent.
#[test]
fn writing_never_lowers_nor_erases_a_protected_network_of_the_file() {
    let service = Service::new(vec![ap(1, "Maison", -40, None), ap(2, "Gare", -50, None)]);
    let volume = Locked::new(MAISON);
    volume.open.set(true);
    let (mut keeper, (found, _)) = Keeper::open(Some(Box::new(volume.clone())));
    for (ssid, passphrase) in found {
        adopt(&mut service.borrow_mut().manager, ssid, passphrase);
    }
    let mut net = Client::new(Wire(Rc::clone(&service)));
    service.borrow_mut().run(1_000);
    // Oublié, mais l'oubli n'a pas pu s'écrire ; puis le jumeau, au moment
    // où le volume est déjà rouvert.
    volume.open.set(false);
    net.forget("Maison").unwrap();
    assert_ne!(service.borrow_mut().save(&mut keeper), Saved::Written);
    volume.open.set(true);
    net.connect("Maison").unwrap();
    service.borrow_mut().save(&mut keeper);
    assert_eq!(volume.text(), MAISON, "réseau retenu abaissé");
    // Une phrase que la mémoire n'a plus reste au fichier, un autre réseau
    // s'y ajoute.
    let secret = Passphrase::new(b"cle-de-maison").unwrap();
    net.forget("Maison").unwrap();
    adopt(
        &mut service.borrow_mut().manager,
        ssid("Maison"),
        Some(secret),
    );
    let profiles = service.borrow().manager.profiles().clone();
    forget_secrets(&profiles, service.borrow_mut().manager.secrets_mut());
    net.connect("Gare").unwrap();
    assert_eq!(service.borrow_mut().save(&mut keeper), Saved::Written);
    let text = volume.text();
    assert!(text.contains(MAISON) && text.contains("ssid=Gare\n"));
    assert_eq!(service.borrow_mut().save(&mut keeper), Saved::Unchanged);
}

/// Un fichier dont un bloc est refusé, au démarrage ou au moment d'écrire,
/// n'est pas réécrit : il perdrait ce bloc, et peut-être une phrase.
#[test]
fn a_file_with_a_refused_block_is_never_rewritten() {
    let damaged = format!("{MAISON}\nssid=Bureau\npsk=court\n");
    for damaged_at_start in [true, false] {
        let service = Service::new(vec![ap(1, "Gare", -40, None)]);
        let volume = Locked::new(if damaged_at_start { &damaged } else { MAISON });
        volume.open.set(true);
        let (mut keeper, (found, _)) = Keeper::open(Some(Box::new(volume.clone())));
        for (ssid, passphrase) in found {
            adopt(&mut service.borrow_mut().manager, ssid, passphrase);
        }
        *volume.text.borrow_mut() = damaged.clone().into_bytes();
        let mut net = Client::new(Wire(Rc::clone(&service)));
        service.borrow_mut().run(1_000);
        net.connect("Gare").unwrap();
        assert_ne!(service.borrow_mut().save(&mut keeper), Saved::Written);
        assert_eq!(volume.text(), damaged);
    }
}

/// Un réseau déjà connu protégé n'est jamais abaissé par une seconde source
/// (l'entrée de l'image, puis le fichier) qui le dit ouvert.
#[test]
fn adopting_never_lowers_a_known_network() {
    let service = Service::new(Vec::new());
    let mut service = service.borrow_mut();
    let secret = Passphrase::new(b"cle-de-maison").unwrap();
    adopt(&mut service.manager, ssid("Maison"), Some(secret));
    adopt(&mut service.manager, ssid("Maison"), None);
    assert_eq!(
        service.security("Maison"),
        Some(tourmaline_link::Security::Wpa2Personal)
    );
}
