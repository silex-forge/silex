//! Le réseau enregistré : deux lignes `ssid=` et `psk=`, lues de l'image.
#![allow(clippy::unwrap_used, clippy::panic, clippy::indexing_slicing)]

use silex_reseau::{NO_SAVED_NETWORK, SavedError, saved_entry, saved_network};

#[test]
fn two_lines_give_the_network_and_its_passphrase() {
    let (ssid, passphrase) = saved_network(b"ssid=Maison\npsk=cle-de-maison\n").unwrap();
    assert_eq!(ssid.as_bytes(), b"Maison");
    assert_eq!(passphrase.unwrap().expose(), b"cle-de-maison");
}

#[test]
fn order_spaces_and_line_ends_are_tolerated_but_values_kept_as_is() {
    let (ssid, passphrase) =
        saved_network(b"psk=une phrase = longue\r\nssid=Le Bureau 5G\r\n").unwrap();
    assert_eq!(ssid.as_bytes(), b"Le Bureau 5G");
    assert_eq!(passphrase.unwrap().expose(), b"une phrase = longue");
}

#[test]
fn an_open_network_has_no_psk_line() {
    let (ssid, passphrase) = saved_network(b"ssid=Cafe").unwrap();
    assert_eq!(ssid.as_bytes(), b"Cafe");
    assert!(passphrase.is_none());
}

#[test]
fn anything_else_is_refused_without_showing_the_secret() {
    for (bytes, error) in [
        (&b""[..], SavedError::NoSsid),
        (b"psk=cle-de-maison\n", SavedError::NoSsid),
        (b"ssid=\npsk=cle-de-maison\n", SavedError::BadSsid),
        (
            b"ssid=0123456789012345678901234567890123\n",
            SavedError::BadSsid,
        ),
        (b"ssid=Maison\npsk=court\n", SavedError::BadPassphrase),
        (b"ssid=Maison\nssid=Autre\n", SavedError::Repeated),
        (
            b"ssid=Maison\npsk=cle-de-maison\npsk=cle-de-maison\n",
            SavedError::Repeated,
        ),
        (b"ssid=Maison\nmot=cle-de-maison\n", SavedError::UnknownLine),
    ] {
        let refused = saved_network(bytes).err().unwrap();
        assert_eq!(refused, error, "{:?}", String::from_utf8_lossy(bytes));
        assert!(!format!("{refused:?}").contains("cle"));
    }
}

/// L'entrée `reseau-wifi` est toujours dans l'image (Basalte 0.29.0 refuse
/// une `boot-entry:` absente ou vide) : sans réseau désigné, `cargo xtask`
/// y pose [`NO_SAVED_NETWORK`], qui ne dit aucun réseau ; tout autre texte
/// est lu comme avant.
#[test]
fn an_entry_without_a_network_says_none() {
    assert!(!NO_SAVED_NETWORK.is_empty());
    assert!(saved_entry(NO_SAVED_NETWORK).is_none());
    assert!(saved_entry(b"\r\n\n").is_none());
    let (ssid, _) = saved_entry(b"ssid=Maison\npsk=cle-de-maison\n")
        .unwrap()
        .unwrap();
    assert_eq!(ssid.as_bytes(), b"Maison");
    assert_eq!(
        saved_entry(b"x").map(|read| read.err()),
        Some(Some(SavedError::UnknownLine))
    );
}
