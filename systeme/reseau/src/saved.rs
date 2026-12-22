//! Le réseau Wi-Fi enregistré, tel que l'image de démarrage le porte : un
//! texte de deux lignes, `ssid=<nom>` et `psk=<phrase secrète>` (cette
//! dernière absente pour un réseau ouvert). Le texte est lu une fois au
//! démarrage du service ; la phrase passe aussitôt dans le magasin du
//! gestionnaire, en octets effacés à la libération.

use tourmaline_link::Ssid;
use tourmaline_manager::Passphrase;

/// Pourquoi le texte est refusé ; ne montre jamais la phrase secrète.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SavedError {
    /// Pas de ligne `ssid=`.
    NoSsid,
    /// Nom vide ou de plus de 32 octets.
    BadSsid,
    /// Phrase refusée par WPA2 (longueur, caractères).
    BadPassphrase,
    /// Une ligne répétée.
    Repeated,
    /// Une ligne qui n'est ni `ssid=` ni `psk=`.
    UnknownLine,
    /// Le fichier des réseaux gardés dépasse la borne des fichiers de
    /// réglages : refusé en entier, jamais lu en partie.
    TooLarge,
}

/// Le nom du réseau enregistré et sa phrase secrète (aucune : réseau
/// ouvert).
///
/// # Errors
///
/// [`SavedError`].
pub fn saved_network(text: &[u8]) -> Result<(Ssid, Option<Passphrase>), SavedError> {
    let mut ssid = None;
    let mut psk = None;
    for line in text.split(|byte| *byte == b'\n') {
        let line = line.strip_suffix(b"\r").unwrap_or(line);
        if line.is_empty() {
            continue;
        }
        let (slot, value) = if let Some(value) = line.strip_prefix(b"ssid=") {
            (&mut ssid, value)
        } else if let Some(value) = line.strip_prefix(b"psk=") {
            (&mut psk, value)
        } else {
            return Err(SavedError::UnknownLine);
        };
        if slot.replace(value).is_some() {
            return Err(SavedError::Repeated);
        }
    }
    let ssid = ssid.ok_or(SavedError::NoSsid)?;
    if ssid.is_empty() {
        return Err(SavedError::BadSsid);
    }
    let ssid = Ssid::new(ssid).map_err(|_| SavedError::BadSsid)?;
    let passphrase = psk
        .map(|psk| Passphrase::new(psk).map_err(|_| SavedError::BadPassphrase))
        .transpose()?;
    Ok((ssid, passphrase))
}

/// Ce que `cargo xtask` pose dans l'entrée `reseau-wifi` quand on ne lui
/// désigne aucun réseau : l'entrée est toujours là (Basalte 0.29.0 refuse
/// une `boot-entry:` absente ou vide), et ce texte n'en dit aucun.
pub const NO_SAVED_NETWORK: &[u8] = b"\n";

/// Le réseau de l'entrée `reseau-wifi` : `None` si elle n'en porte aucun
/// (que des blancs, [`NO_SAVED_NETWORK`]), sinon [`saved_network`].
#[must_use]
pub fn saved_entry(text: &[u8]) -> Option<Result<(Ssid, Option<Passphrase>), SavedError>> {
    if text.iter().all(u8::is_ascii_whitespace) {
        return None;
    }
    Some(saved_network(text))
}
