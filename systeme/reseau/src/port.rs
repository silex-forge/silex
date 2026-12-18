//! La carte du pilote de Quartz, en lien Ethernet de Tourmaline.

use quartz_wire::frames::{
    self, Client, MAX_FRAME, MIN_FRAME, RECEIVE_OFFSET, SEND_OFFSET, WINDOW_BYTES,
};
use tourmaline_link::{Link, LinkError, LinkKind, MacAddress};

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
    /// Faux une fois que le pilote a cessé de répondre.
    alive: bool,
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
        })
    }

    /// Le point d'appel du pilote.
    pub fn link_mut(&mut self) -> &mut L {
        &mut self.link
    }
}

impl<L: frames::Link, W: Window> Link for Port<L, W> {
    fn kind(&self) -> LinkKind {
        LinkKind::Ethernet
    }

    fn mac(&self) -> MacAddress {
        MacAddress(self.client.mac())
    }

    fn is_up(&self) -> bool {
        self.alive && self.client.link_up()
    }

    fn transmit(&mut self, frame: &[u8]) -> Result<(), LinkError> {
        let len = u32::try_from(frame.len()).map_err(|_| LinkError::BadFrame)?;
        if !(MIN_FRAME..=MAX_FRAME).contains(&len) {
            return Err(LinkError::BadFrame);
        }
        if !self.window.store(SEND_OFFSET, frame) {
            return Err(LinkError::Down);
        }
        match self.client.send(&mut self.link, u64::from(len)) {
            Ok(true) => Ok(()),
            Ok(false) => Err(LinkError::Busy),
            Err(_) => {
                self.alive = false;
                Err(LinkError::Down)
            }
        }
    }

    fn receive(&mut self, buffer: &mut [u8]) -> Option<usize> {
        match self.client.receive(&mut self.link) {
            Ok(Some((len, _))) => {
                let target = buffer.get_mut(..len)?;
                self.window.load(RECEIVE_OFFSET, target).then_some(len)
            }
            Ok(None) => None,
            Err(_) => {
                self.alive = false;
                None
            }
        }
    }
}
