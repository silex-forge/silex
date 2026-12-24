//! Ce que le service `reseau` écrit au journal du noyau, que « Terminal »
//! montre et que Galet garde d'un démarrage à l'autre.
//!
//! Règle (0.48.1) : jamais le nom d'un réseau (sa longueur seulement),
//! jamais une adresse matérielle entière (la moitié qui désigne l'appareil
//! est masquée), jamais la sortie `Debug` d'une valeur qui porte un nom,
//! une adresse ou un secret. Des phrases courtes et stables, écrites ici et
//! nulle part ailleurs : `service.rs` n'écrit au journal qu'une [`Line`],
//! que seul ce module construit. Un texte composé à l'exécution n'y entre
//! que par une fonction d'ici ; un texte fixe, par [`Line::fixed`].

use alloc::borrow::Cow;
use alloc::format;
use alloc::string::String;
use core::ops::Deref;

use jaspe_reseau::Status;
use tourmaline_link::{Bss, MacAddress, Security, Ssid};
use tourmaline_manager::machine::{Failure, Phase, PromptReason};
use tourmaline_manager::{Announcement, Event, Ipv4Config};

use crate::kept::Keeping;
use crate::saved::SavedError;

/// Une ligne que `reseau` a le droit d'écrire au journal.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line(Cow<'static, str>);

impl Line {
    /// Un texte écrit dans le programme : il ne porte rien d'une machine.
    #[must_use]
    pub const fn fixed(text: &'static str) -> Self {
        Self(Cow::Borrowed(text))
    }

    /// Un texte composé ici.
    const fn made(text: String) -> Self {
        Self(Cow::Owned(text))
    }

    /// Une ligne de la sonde de l'image d'essai, qui ne parle que de ses
    /// serveurs d'essai. L'image livrée n'a pas cette fonction.
    #[cfg(feature = "essai-sonde")]
    #[must_use]
    pub const fn probe(text: String) -> Self {
        Self::made(text)
    }
}

impl Deref for Line {
    type Target = str;

    fn deref(&self) -> &str {
        &self.0
    }
}

/// Une adresse matérielle, sa seconde moitié masquée : le fabricant se lit,
/// pas l'appareil.
fn masked(mac: MacAddress) -> String {
    let [a, b, c, ..] = mac.0;
    format!("{a:02x}:{b:02x}:{c:02x}:xx:xx:xx")
}

/// Un nom de réseau : sa longueur seulement.
fn name(ssid: &Ssid) -> String {
    format!("name of {} bytes", ssid.as_bytes().len())
}

/// La carte trouvée.
#[must_use]
pub fn card(wifi: bool, mac: MacAddress) -> Line {
    let kind = if wifi { "wifi" } else { "network" };
    Line::made(format!("{kind} card {}", masked(mac)))
}

/// L'adresse obtenue.
#[must_use]
pub fn address(config: &Ipv4Config) -> Line {
    let mut line = format!("address {}/{}", config.address, config.prefix_len);
    if let Some(gateway) = config.gateway {
        line.push_str(&format!(", gateway {gateway}"));
    }
    for server in &config.dns_servers {
        line.push_str(&format!(", dns {server}"));
    }
    Line::made(line)
}

/// Un point d'accès du dernier balayage, au rang `rank` (à partir de 1).
#[must_use]
pub fn network(rank: usize, bss: &Bss) -> Line {
    let security = match bss.security {
        Security::Open => "open",
        Security::Wep => "WEP",
        Security::Wpa2Personal => "WPA2",
        Security::Wpa3Personal => "WPA3",
        Security::Enterprise => "enterprise",
    };
    Line::made(format!(
        "network {rank}: {}, {}, channel {}, {} dBm, {security}",
        name(&bss.ssid),
        masked(bss.bssid),
        bss.channel,
        bss.signal_dbm
    ))
}

/// Un réseau enregistré repris au démarrage.
#[must_use]
pub fn saved(ssid: &Ssid, from_image: bool) -> Line {
    let from = if from_image {
        " from the boot image"
    } else {
        ""
    };
    Line::made(format!("saved wifi network, {}{from}", name(ssid)))
}

/// Un réseau enregistré refusé.
#[must_use]
pub const fn refused(why: SavedError) -> Line {
    Line::fixed(match why {
        SavedError::NoSsid => "a saved network was refused (no name)",
        SavedError::BadSsid => "a saved network was refused (bad name)",
        SavedError::BadPassphrase => "a saved network was refused (bad passphrase)",
        SavedError::Repeated => "a saved network was refused (repeated line)",
        SavedError::UnknownLine => "a saved network was refused (unknown line)",
        SavedError::TooLarge => "a saved network was refused (file too large)",
    })
}

/// Un événement du gestionnaire ; `None` pour la fin d'un balayage, dont
/// chaque réseau a sa ligne ([`network`]).
#[must_use]
pub fn event(event: &Event) -> Option<Line> {
    let line = match event {
        Event::ScanCompleted => return None,
        Event::Connected(config) => return Some(address(config)),
        Event::PhaseChanged(phase) => match phase {
            Phase::Disconnected => "disconnected",
            Phase::Associating => "Associating",
            Phase::Authenticating => "Authenticating",
            Phase::AwaitingPassphrase => "AwaitingPassphrase",
            Phase::Addressing => "Addressing",
            Phase::Connected => "Connected",
        },
        Event::PassphraseRequired(request) => match request.reason {
            PromptReason::Missing => "passphrase needed, none saved",
            PromptReason::Rejected => "passphrase needed, the last one was refused",
        },
        Event::GaveUp { failure, .. } => match failure {
            Failure::Association => "gave up (Association)",
            Failure::Authentication => "gave up (Authentication)",
            Failure::Addressing => "gave up (Addressing)",
        },
    };
    Some(Line::fixed(line))
}

/// Un réseau protégé rejoint sans que l'annonce de sa balise ait pu être
/// comparée au message 3 : le pilote ne la rapporte pas.
#[must_use]
pub const fn announcement(of: Announcement) -> Option<Line> {
    match of {
        Announcement::Unverifiable => Some(Line::fixed(
            "connected, announced security not verifiable (not reported by the driver)",
        )),
        Announcement::None | Announcement::Verified => None,
    }
}

/// Ce que le panneau Réseau montre : l'état et l'adresse, jamais le nom.
#[must_use]
pub fn panel(status: &Status) -> Line {
    let phase = match status.phase {
        jaspe_reseau::Phase::Disconnected => "Disconnected",
        jaspe_reseau::Phase::Connecting => "Connecting",
        jaspe_reseau::Phase::AwaitingPassphrase => "AwaitingPassphrase",
        jaspe_reseau::Phase::Connected => "Connected",
    };
    Line::made(match status.address {
        Some(address) => format!("settings panel shown {phase}, address {address}"),
        None => format!("settings panel shown {phase}"),
    })
}

/// Le volume s'est fermé : `forgotten` phrases oubliées.
#[must_use]
pub fn locked(forgotten: usize) -> Line {
    Line::made(format!(
        "volume locked: {forgotten} wifi passphrases forgotten, file kept, a connection stays"
    ))
}

/// Le volume s'est rouvert : `read` réseaux relus, `adopted` repris.
#[must_use]
pub fn opened(read: usize, adopted: usize, keeping: Keeping) -> Line {
    Line::made(format!(
        "volume open: {read} saved networks read again, {adopted} taken back, {}",
        keeping.line()
    ))
}

/// `twins` jumeaux moins protégés de réseaux retenus, rejoints volume
/// fermé, oubliés au déverrouillage, coupure confirmée par la carte.
#[must_use]
pub fn twins(twins: usize) -> Line {
    Line::made(format!(
        "{twins} less protected twins of saved networks dropped, connection cut"
    ))
}

/// La carte n'a pas confirmé la coupure d'un jumeau.
#[must_use]
pub const fn uncut() -> Line {
    Line::fixed("twin of a saved network: cut NOT confirmed by the card, port kept closed")
}

/// Le pilote de la carte est revenu après `tries` essais.
#[must_use]
pub fn reopened(tries: u32) -> Line {
    Line::made(format!(
        "card driver back after {tries} tries, port reopened, window attached again"
    ))
}
