//! Ce que le service `reseau` écrit au journal du noyau, que « Terminal »
//! montre et que Galet garde d'un démarrage à l'autre.
//!
//! Règle (0.48.1) : jamais le nom d'un réseau (sa longueur seulement),
//! jamais une adresse matérielle entière (la moitié qui désigne l'appareil
//! est masquée), jamais la sortie `Debug` d'une valeur qui porte un nom,
//! une adresse ou un secret. Des phrases courtes et stables, écrites ici et
//! nulle part ailleurs : `service.rs` ne met en forme aucun nom de réseau.

use alloc::format;
use alloc::string::String;

use jaspe_reseau::Status;
use tourmaline_link::{Bss, MacAddress, Security, Ssid};
use tourmaline_manager::machine::{Failure, Phase, PromptReason};
use tourmaline_manager::{Event, Ipv4Config};

use crate::saved::SavedError;

/// Une adresse matérielle, sa seconde moitié masquée : le fabricant se lit,
/// pas l'appareil.
#[must_use]
pub fn masked(mac: MacAddress) -> String {
    let [a, b, c, ..] = mac.0;
    format!("{a:02x}:{b:02x}:{c:02x}:**:**:**")
}

/// Un nom de réseau : sa longueur seulement.
fn name(ssid: &Ssid) -> String {
    format!("name of {} bytes", ssid.as_bytes().len())
}

/// La carte trouvée.
#[must_use]
pub fn card(wifi: bool, mac: MacAddress) -> String {
    let kind = if wifi { "wifi" } else { "network" };
    format!("{kind} card {}", masked(mac))
}

/// L'adresse obtenue.
#[must_use]
pub fn address(config: &Ipv4Config) -> String {
    let mut line = format!("address {}/{}", config.address, config.prefix_len);
    if let Some(gateway) = config.gateway {
        line.push_str(&format!(", gateway {gateway}"));
    }
    for server in &config.dns_servers {
        line.push_str(&format!(", dns {server}"));
    }
    line
}

/// Un point d'accès du dernier balayage, au rang `rank` (à partir de 1).
#[must_use]
pub fn network(rank: usize, bss: &Bss) -> String {
    let security = match bss.security {
        Security::Open => "open",
        Security::Wep => "WEP",
        Security::Wpa2Personal => "WPA2",
        Security::Wpa3Personal => "WPA3",
        Security::Enterprise => "enterprise",
    };
    format!(
        "network {rank}: {}, {}, channel {}, {} dBm, {security}",
        name(&bss.ssid),
        masked(bss.bssid),
        bss.channel,
        bss.signal_dbm
    )
}

/// Un réseau enregistré repris au démarrage.
#[must_use]
pub fn saved(ssid: &Ssid, from_image: bool) -> String {
    let from = if from_image {
        " from the boot image"
    } else {
        ""
    };
    format!("saved wifi network, {}{from}", name(ssid))
}

/// Un réseau enregistré refusé.
#[must_use]
pub const fn refused(why: SavedError) -> &'static str {
    match why {
        SavedError::NoSsid => "a saved network was refused (no name)",
        SavedError::BadSsid => "a saved network was refused (bad name)",
        SavedError::BadPassphrase => "a saved network was refused (bad passphrase)",
        SavedError::Repeated => "a saved network was refused (repeated line)",
        SavedError::UnknownLine => "a saved network was refused (unknown line)",
        SavedError::TooLarge => "a saved network was refused (file too large)",
    }
}

/// Un événement du gestionnaire ; `None` pour la fin d'un balayage, dont
/// chaque réseau a sa ligne ([`network`]).
#[must_use]
pub fn event(event: &Event) -> Option<String> {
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
    Some(String::from(line))
}

/// Ce que le panneau Réseau montre : l'état et l'adresse, jamais le nom.
#[must_use]
pub fn panel(status: &Status) -> String {
    let phase = match status.phase {
        jaspe_reseau::Phase::Disconnected => "Disconnected",
        jaspe_reseau::Phase::Connecting => "Connecting",
        jaspe_reseau::Phase::AwaitingPassphrase => "AwaitingPassphrase",
        jaspe_reseau::Phase::Connected => "Connected",
    };
    match status.address {
        Some(address) => format!("settings panel shown {phase}, address {address}"),
        None => format!("settings panel shown {phase}"),
    }
}
