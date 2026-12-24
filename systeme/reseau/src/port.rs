//! La carte du pilote de Quartz, en lien de Tourmaline : Ethernet, ou
//! Wi-Fi quand le pilote le dit (balayage, association et clés par le
//! protocole des trames).

use alloc::vec::Vec;

use quartz_wire::frames::{
    self, Client, MAX_FRAME, MIN_FRAME, RECEIVE_OFFSET, SEND_OFFSET, WINDOW_BYTES,
};
use quartz_wire::wifi::{self, BSS_BYTES, SSID_MAX};
use tourmaline_link::{
    Association, Bss, Link, LinkError, LinkKind, MacAddress, Security, Ssid, Wifi,
};

/// Réseaux gardés d'un balayage, au plus.
const MAX_NETWORKS: usize = 64;

/// La fenêtre confiée au pilote, vue du client.
pub trait Window {
    /// Copie dans `bytes` ce qui est à `offset` ; faux hors de la fenêtre.
    fn load(&self, offset: u64, bytes: &mut [u8]) -> bool;
    /// Copie `bytes` à `offset` ; faux hors de la fenêtre.
    fn store(&mut self, offset: u64, bytes: &[u8]) -> bool;
}

/// Pourquoi la carte n'est pas un lien.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpenError {
    /// Le pilote ne décrit pas de carte (pas de carte, ou il ne répond pas).
    Describe,
    /// Le pilote refuse la fenêtre (tenue par un autre client).
    Attach,
}

/// La carte : le point d'appel du pilote, la fenêtre, ce que le pilote en
/// a dit.
#[derive(Debug)]
pub struct Port<L, W> {
    link: L,
    window: W,
    client: Client,
    /// Faux une fois que le pilote a cessé de répondre : le port est
    /// neutre, aucune trame n'y passe.
    alive: bool,
    /// Une désassociation demandée n'est pas confirmée : le port reste
    /// neutre jusqu'à ce qu'elle le soit.
    uncut: bool,
    /// L'association, relue au pilote par [`Port::refresh`].
    association: Association,
    /// La poignée de la mémoire de la fenêtre, redonnée au pilote relancé.
    memory: u64,
    /// La reprise après la mort du pilote.
    retry: Retry,
}

/// Premier délai entre deux essais de reprise, en millisecondes ; il
/// double à chaque échec.
pub const RETRY_FIRST_MS: u64 = 100;
/// Délai au plus entre deux essais de reprise, en millisecondes.
pub const RETRY_MAX_MS: u64 = 2_000;

/// La reprise d'un port dont le pilote a cessé de répondre.
#[derive(Debug, Clone, Copy, Default)]
struct Retry {
    /// Essais faits depuis la perte.
    tries: u32,
    /// Heure du prochain essai.
    at_ms: u64,
    /// Délai jusqu'au suivant, s'il échoue.
    delay_ms: u64,
    /// Le pilote a répondu n'avoir aucune carte : plus d'essai.
    no_card: bool,
}

/// Ce que [`Port::recover`] a trouvé.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Recovery {
    /// Le pilote répond : rien à faire.
    Alive,
    /// Le pilote ne répond pas encore : un essai plus tard.
    Waiting,
    /// Le pilote relancé a décrit la carte et repris la fenêtre.
    Reopened,
    /// Le pilote répond qu'il n'a pas de carte : les essais s'arrêtent.
    NoCard,
}

impl<L: frames::Link, W: Window> Port<L, W> {
    /// Fait décrire la carte au pilote de `link` et lui confie la fenêtre
    /// `window`, dont la mémoire est la poignée `memory`.
    ///
    /// # Errors
    ///
    /// [`OpenError`].
    pub fn open(mut link: L, window: W, memory: u64) -> Result<Self, OpenError> {
        let mut client = Client::open(&mut link).map_err(|_| OpenError::Describe)?;
        client
            .attach(&mut link, memory, WINDOW_BYTES)
            .map_err(|_| OpenError::Attach)?;
        Ok(Self {
            link,
            window,
            client,
            alive: true,
            uncut: false,
            association: Association::Idle,
            memory,
            retry: Retry::default(),
        })
    }

    /// Reprend le port quand le pilote a cessé de répondre (mort, relancé
    /// par `init` sur le même point d'appel) : la carte est décrite de
    /// nouveau et la fenêtre redonnée. Le premier essai est fait aussitôt,
    /// les suivants à des délais qui doublent depuis [`RETRY_FIRST_MS`],
    /// jamais plus de [`RETRY_MAX_MS`]. Un pilote qui répond n'avoir pas
    /// de carte arrête les essais pour de bon. Une coupure restée sans
    /// confirmation ([`Port::uncut`]) est redemandée d'abord : le port n'est
    /// pas rouvert avant. À appeler à chaque tour,
    /// avant le gestionnaire ; `now_ms` est l'heure en millisecondes.
    pub fn recover(&mut self, now_ms: u64) -> Recovery {
        if self.retry.no_card {
            return Recovery::NoCard;
        }
        if self.alive {
            return Recovery::Alive;
        }
        if self.retry.tries > 0 && now_ms < self.retry.at_ms {
            return Recovery::Waiting;
        }
        self.retry.tries = self.retry.tries.saturating_add(1);
        let delay = if self.retry.delay_ms == 0 {
            RETRY_FIRST_MS
        } else {
            self.retry.delay_ms
        };
        self.retry.at_ms = now_ms.saturating_add(delay);
        self.retry.delay_ms = delay.saturating_mul(2).min(RETRY_MAX_MS);
        let mut client = match Client::open(&mut self.link) {
            Ok(client) => client,
            Err(frames::Error::Refused(frames::STATUS_DEVICE)) => {
                self.retry.no_card = true;
                return Recovery::NoCard;
            }
            Err(_) => return Recovery::Waiting,
        };
        if client
            .attach(&mut self.link, self.memory, WINDOW_BYTES)
            .is_err()
        {
            return Recovery::Waiting;
        }
        if self.uncut && client.disassociate(&mut self.link).is_err() {
            return Recovery::Waiting;
        }
        self.client = client;
        self.uncut = false;
        self.alive = true;
        self.association = Association::Idle;
        // Le compte des essais reste lisible jusqu'à la prochaine perte.
        self.retry = Retry {
            tries: self.retry.tries,
            ..Retry::default()
        };
        Recovery::Reopened
    }

    /// Essais de reprise faits depuis la dernière perte du pilote (celui
    /// qui a réussi compris).
    #[must_use]
    pub const fn tries(&self) -> u32 {
        self.retry.tries
    }

    /// La carte n'a pas confirmé la dernière coupure demandée : elle tient
    /// peut-être encore le réseau, et plus rien ne passe par ce port.
    #[must_use]
    pub const fn uncut(&self) -> bool {
        self.uncut
    }

    /// Relit au pilote l'état de l'association (Wi-Fi seulement), que
    /// [`Wifi::association`] rend sans appel. À appeler avant chaque tour
    /// du gestionnaire.
    pub fn refresh(&mut self) {
        if !self.client.is_wifi() || !self.alive {
            return;
        }
        match self.client.association(&mut self.link) {
            Ok(state) => self.association = association(state),
            Err(_) => self.lost(),
        }
    }

    fn lost(&mut self) {
        // Une nouvelle perte : la reprise repart de son premier délai.
        if self.alive {
            self.retry = Retry::default();
        }
        self.alive = false;
        self.association = Association::Failed;
    }

    fn network(&mut self, index: usize) -> Option<Option<Bss>> {
        match self.client.scan_result(&mut self.link, index) {
            Ok(true) => {}
            Ok(false) => return None,
            Err(_) => {
                self.lost();
                return None;
            }
        }
        let mut bytes = [0; BSS_BYTES];
        if !self.window.load(RECEIVE_OFFSET, &mut bytes) {
            return None;
        }
        Some(wifi::Bss::decode(&bytes).and_then(|bss| {
            Some(Bss {
                bssid: MacAddress(bss.bssid),
                ssid: Ssid::new(bss.ssid()).ok()?,
                channel: bss.channel,
                signal_dbm: bss.signal_dbm,
                security: security(bss.security),
                // Le pilote de Quartz ne rapporte pas l'élément RSN de la
                // balise : le message 3 n'est jugé que sur CCMP et la clé
                // partagée (dette D-RSN de la revue de sécurité).
                rsne: None,
            })
        }))
    }

    /// Le point d'appel du pilote.
    pub fn link_mut(&mut self) -> &mut L {
        &mut self.link
    }
}

fn association(state: wifi::Association) -> Association {
    match state {
        wifi::Association::Idle => Association::Idle,
        wifi::Association::Pending => Association::Pending,
        wifi::Association::Associated => Association::Associated,
        wifi::Association::Failed => Association::Failed,
    }
}

fn security(security: wifi::Security) -> Security {
    match security {
        wifi::Security::Open => Security::Open,
        wifi::Security::Wep => Security::Wep,
        wifi::Security::Wpa2Personal => Security::Wpa2Personal,
        wifi::Security::Wpa3Personal => Security::Wpa3Personal,
        wifi::Security::Enterprise => Security::Enterprise,
    }
}

fn security_code(security: Security) -> wifi::Security {
    match security {
        Security::Open => wifi::Security::Open,
        Security::Wep => wifi::Security::Wep,
        Security::Wpa2Personal => wifi::Security::Wpa2Personal,
        Security::Wpa3Personal => wifi::Security::Wpa3Personal,
        Security::Enterprise => wifi::Security::Enterprise,
    }
}

impl<L: frames::Link, W: Window> Link for Port<L, W> {
    fn kind(&self) -> LinkKind {
        if self.client.is_wifi() {
            LinkKind::Wifi
        } else {
            LinkKind::Ethernet
        }
    }

    fn mac(&self) -> MacAddress {
        MacAddress(self.client.mac())
    }

    fn is_up(&self) -> bool {
        if self.client.is_wifi() {
            self.alive && self.association == Association::Associated
        } else {
            self.alive && self.client.link_up()
        }
    }

    fn transmit(&mut self, frame: &[u8]) -> Result<(), LinkError> {
        let len = u32::try_from(frame.len()).map_err(|_| LinkError::BadFrame)?;
        if !(MIN_FRAME..=MAX_FRAME).contains(&len) {
            return Err(LinkError::BadFrame);
        }
        if !self.alive {
            return Err(LinkError::Down);
        }
        if !self.window.store(SEND_OFFSET, frame) {
            return Err(LinkError::Down);
        }
        match self.client.send(&mut self.link, u64::from(len)) {
            Ok(true) => Ok(()),
            Ok(false) => Err(LinkError::Busy),
            Err(frames::Error::Refused(frames::STATUS_NO_WINDOW | frames::STATUS_DEVICE))
                if self.client.is_wifi() =>
            {
                // Pas encore associé : la trame n'est pas partie.
                Err(LinkError::Down)
            }
            Err(_) => {
                self.lost();
                Err(LinkError::Down)
            }
        }
    }

    fn receive(&mut self, buffer: &mut [u8]) -> Option<usize> {
        if !self.alive {
            return None;
        }
        match self.client.receive(&mut self.link) {
            Ok(Some((len, _))) => {
                let target = buffer.get_mut(..len)?;
                self.window.load(RECEIVE_OFFSET, target).then_some(len)
            }
            Ok(None) => None,
            Err(_) => {
                self.lost();
                None
            }
        }
    }

    fn wifi(&mut self) -> Option<&mut dyn Wifi> {
        if self.client.is_wifi() {
            Some(self)
        } else {
            None
        }
    }
}

impl<L: frames::Link, W: Window> Wifi for Port<L, W> {
    fn start_scan(&mut self) -> Result<(), LinkError> {
        if !self.alive {
            return Err(LinkError::Down);
        }
        match self.client.scan(&mut self.link) {
            Ok(true) => Ok(()),
            Ok(false) => Err(LinkError::Busy),
            Err(_) => {
                self.lost();
                Err(LinkError::Down)
            }
        }
    }

    fn scan_results(&mut self) -> Option<Vec<Bss>> {
        let found = match self.client.scan_state(&mut self.link) {
            Ok(found) => found?,
            Err(_) => {
                self.lost();
                return None;
            }
        };
        let mut networks = Vec::new();
        for index in 0..found.min(MAX_NETWORKS) {
            match self.network(index) {
                Some(Some(bss)) => networks.push(bss),
                // Un réseau mal formé est passé ; un pilote muet arrête.
                Some(None) => {}
                None => break,
            }
        }
        Some(networks)
    }

    fn associate(&mut self, bss: &Bss) -> Result<(), LinkError> {
        if !self.alive {
            return Err(LinkError::Down);
        }
        let name = bss.ssid.as_bytes();
        let mut ssid = [0; SSID_MAX];
        ssid.get_mut(..name.len())
            .ok_or(LinkError::Rejected)?
            .copy_from_slice(name);
        let channel = bss.channel;
        let request = wifi::Bss {
            bssid: bss.bssid.0,
            ssid,
            ssid_len: u8::try_from(name.len()).map_err(|_| LinkError::Rejected)?,
            channel,
            signal_dbm: bss.signal_dbm,
            security: security_code(bss.security),
        };
        if !self.window.store(SEND_OFFSET, &request.encode()) {
            return Err(LinkError::Down);
        }
        match self.client.associate(&mut self.link) {
            Ok(()) => {
                self.association = Association::Pending;
                Ok(())
            }
            Err(frames::Error::Refused(_) | frames::Error::Invalid(_)) => Err(LinkError::Rejected),
            Err(_) => {
                self.lost();
                Err(LinkError::Down)
            }
        }
    }

    fn association(&self) -> Association {
        self.association
    }

    fn disassociate(&mut self) {
        self.uncut = self.client.disassociate(&mut self.link).is_err();
        if self.uncut {
            self.lost();
        } else {
            self.association = Association::Idle;
        }
    }

    fn install_keys(
        &mut self,
        pairwise: &[u8],
        group: &[u8],
        group_index: u8,
        // Le compteur de réception de la clé de groupe : le protocole des
        // trames de Quartz (0.39) n'a pas de champ pour lui. Dette D-RSC de
        // la revue de sécurité : à transmettre tel quel dès Quartz 0.40.0.
        _group_rsc: u64,
    ) -> Result<(), LinkError> {
        let key = usize::try_from(wifi::CCMP_KEY_BYTES).map_err(|_| LinkError::Rejected)?;
        if pairwise.len() != key || group.len() != key {
            return Err(LinkError::Rejected);
        }
        let stored = self.window.store(SEND_OFFSET, pairwise)
            && self.window.store(SEND_OFFSET + wifi::CCMP_KEY_BYTES, group);
        if !stored {
            return Err(LinkError::Down);
        }
        let installed = self.client.install_keys(&mut self.link, group_index);
        // Le pilote a copié les clés : elles ne restent pas dans la fenêtre.
        let blank = [0; 2 * wifi::CCMP_KEY_BYTES as usize];
        if !self.window.store(SEND_OFFSET, &blank) {
            return Err(LinkError::Down);
        }
        installed.map_err(|_| LinkError::Rejected)
    }
}
