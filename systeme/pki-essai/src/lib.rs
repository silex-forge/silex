//! Autorité de certification d'essai de Silex, sur l'hôte seulement.
//!
//! - [`Authority`] : une autorité racine Ed25519, tirée au hasard, gardée
//!   sur disque par [`Authority::save`] (dans `target/`, jamais commitée)
//!   et relue par [`Authority::load`] ;
//! - [`Authority::issue`] : un certificat de serveur au nom demandé,
//!   [`VALID`] ou [`EXPIRED`] ; [`Authority::issue_numbered`] : de même, au
//!   numéro de série donné ([`REVOKED_SERIAL`]) ;
//! - [`Authority::revocation_list`] : sa liste de révocation (CRL v2,
//!   RFC 5280 § 5), signée par elle, qui nomme les numéros donnés ;
//! - [`Responder`] : un serveur HTTPS d'une page, sans entrée-sortie, qui
//!   dit ce qu'il a vu (poignée de main finie, demande reçue, alerte du
//!   client).
//!
//! Les certificats sont des X.509 v3 réduits (RFC 5280), encodés ici :
//! nom commun, contraintes de base pour l'autorité, nom DNS et usage
//! « serveur » pour la feuille. Rien de cela n'entre dans une image : seul
//! le certificat racine est donné à l'image d'essai.

use std::fs::{self, File};
use std::io::{self, Read as _, Write as _};
use std::path::Path;
use std::sync::Arc;

use ed25519_dalek::Signer as _;
use onyx_crypto::RandomError;
use onyx_rustls::SharedEntropy;
use rustls::pki_types::CertificateDer;
use rustls::sign::{CertifiedKey, SingleCertAndKey};
use rustls::{ServerConfig, ServerConnection, SignatureAlgorithm, SignatureScheme};

/// Le hasard de l'hôte (`/dev/urandom`).
#[derive(Debug)]
pub struct Urandom;

impl SharedEntropy for Urandom {
    fn fill(&self, out: &mut [u8]) -> Result<(), RandomError> {
        let mut file = File::open("/dev/urandom").map_err(|_| RandomError)?;
        file.read_exact(out).map_err(|_| RandomError)
    }
}

/// La source de hasard des clés, des numéros de série et des serveurs.
pub static URANDOM: Urandom = Urandom;

fn random<const N: usize>() -> [u8; N] {
    let mut out = [0u8; N];
    // Sans `/dev/urandom`, l'hôte ne peut pas jouer d'essai de TLS.
    #[allow(clippy::expect_used)]
    URANDOM.fill(&mut out).expect("/dev/urandom illisible");
    out
}

/// Une clé Ed25519 qui signe pour `rustls`.
#[derive(Clone)]
pub struct Key(ed25519_dalek::SigningKey);

impl std::fmt::Debug for Key {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Key(Ed25519)")
    }
}

impl Key {
    /// Une clé tirée au hasard.
    #[must_use]
    pub fn random() -> Self {
        Self(ed25519_dalek::SigningKey::from_bytes(&random::<32>()))
    }

    fn public(&self) -> [u8; 32] {
        self.0.verifying_key().to_bytes()
    }
}

impl rustls::sign::SigningKey for Key {
    fn choose_scheme(&self, offered: &[SignatureScheme]) -> Option<Box<dyn rustls::sign::Signer>> {
        offered
            .contains(&SignatureScheme::ED25519)
            .then(|| Box::new(self.clone()) as Box<dyn rustls::sign::Signer>)
    }

    fn algorithm(&self) -> SignatureAlgorithm {
        SignatureAlgorithm::ED25519
    }
}

impl rustls::sign::Signer for Key {
    fn sign(&self, message: &[u8]) -> Result<Vec<u8>, rustls::Error> {
        Ok(self.0.sign(message).to_bytes().to_vec())
    }

    fn scheme(&self) -> SignatureScheme {
        SignatureScheme::ED25519
    }
}

/// Période de validité d'un certificat, en `UTCTime` (`AAMMJJhhmmssZ`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Validity {
    /// Premier instant valable.
    pub from: &'static str,
    /// Dernier instant valable.
    pub until: &'static str,
}

/// Du 1er janvier 2020 au 31 décembre 2049 : valable à toute heure
/// plausible de la machine d'essai.
pub const VALID: Validity = Validity {
    from: "200101000000Z",
    until: "491231235959Z",
};

/// Numéro de série du certificat que la liste de l'autorité d'essai
/// révoque : fixe, pour que la liste posée dans l'image d'essai et le
/// serveur du scénario parlent du même certificat.
pub const REVOKED_SERIAL: [u8; 16] = *b"\x5e\x11\xe0revoque-essai";

/// Du 1er janvier 2020 au 1er janvier 2021 : expiré.
pub const EXPIRED: Validity = Validity {
    from: "200101000000Z",
    until: "210101000000Z",
};

// --- Un encodeur DER réduit -------------------------------------------------

fn der(tag: u8, content: &[u8]) -> Vec<u8> {
    let mut out = vec![tag];
    let len = content.len();
    match u8::try_from(len) {
        Ok(short) if short < 0x80 => out.push(short),
        _ => {
            let bytes: Vec<u8> = len
                .to_be_bytes()
                .into_iter()
                .skip_while(|&b| b == 0)
                .collect();
            out.push(0x80 | u8::try_from(bytes.len()).unwrap_or(0));
            out.extend_from_slice(&bytes);
        }
    }
    out.extend_from_slice(content);
    out
}

fn seq(parts: &[&[u8]]) -> Vec<u8> {
    der(0x30, &parts.concat())
}

const OID_ED25519: &[u8] = &[0x06, 0x03, 0x2b, 0x65, 0x70];
const OID_COMMON_NAME: &[u8] = &[0x06, 0x03, 0x55, 0x04, 0x03];
const OID_BASIC_CONSTRAINTS: &[u8] = &[0x06, 0x03, 0x55, 0x1d, 0x13];
const OID_SUBJECT_ALT_NAME: &[u8] = &[0x06, 0x03, 0x55, 0x1d, 0x11];
const OID_EXT_KEY_USAGE: &[u8] = &[0x06, 0x03, 0x55, 0x1d, 0x25];
const OID_CRL_NUMBER: &[u8] = &[0x06, 0x03, 0x55, 0x1d, 0x14];
const OID_SERVER_AUTH: &[u8] = &[0x06, 0x08, 0x2b, 0x06, 0x01, 0x05, 0x05, 0x07, 0x03, 0x01];

fn name(common_name: &str) -> Vec<u8> {
    let attribute = seq(&[OID_COMMON_NAME, &der(0x0c, common_name.as_bytes())]);
    seq(&[&der(0x31, &attribute)])
}

fn extension(oid: &[u8], critical: bool, value: &[u8]) -> Vec<u8> {
    let critical: &[u8] = if critical { &[0x01, 0x01, 0xff] } else { &[] };
    seq(&[oid, critical, &der(0x04, value)])
}

/// Certificat de `subject` (clé publique `public`) signé par `issuer_key`
/// au nom `issuer`.
fn certificate(
    serial: &[u8],
    subject: &str,
    public: [u8; 32],
    issuer: &str,
    issuer_key: &Key,
    validity: Validity,
    extensions: &[Vec<u8>],
) -> CertificateDer<'static> {
    let algorithm = seq(&[OID_ED25519]);
    let public = der(0x03, &[&[0u8][..], &public].concat());
    let tbs = seq(&[
        &der(0xa0, &der(0x02, &[2])),
        &der(0x02, serial),
        &algorithm,
        &name(issuer),
        &seq(&[
            &der(0x17, validity.from.as_bytes()),
            &der(0x17, validity.until.as_bytes()),
        ]),
        &name(subject),
        &seq(&[&algorithm, &public]),
        &der(
            0xa3,
            &seq(&extensions.iter().map(Vec::as_slice).collect::<Vec<_>>()),
        ),
    ]);
    let signature = der(
        0x03,
        &[&[0u8][..], &issuer_key.0.sign(&tbs).to_bytes()].concat(),
    );
    CertificateDer::from(seq(&[&tbs, &algorithm, &signature]))
}

/// Un numéro de série tiré au hasard, positif et sans zéro de tête.
fn random_serial() -> [u8; 16] {
    let mut serial = random::<16>();
    serial[0] = (serial[0] & 0x7f) | 0x01;
    serial
}

// --- L'autorité ---------------------------------------------------------------

/// Nom de l'autorité d'essai de Silex.
pub const AUTHORITY: &str = "Autorite d'essai Silex";
/// Fichier de la clé privée de l'autorité (32 octets), dans son dossier.
const KEY_FILE: &str = "autorite.cle";
/// Fichier de son certificat racine (DER), dans son dossier.
pub const ROOT_FILE: &str = "autorite.der";

/// Une autorité racine : son nom, sa clé, son certificat auto-signé.
#[derive(Debug, Clone)]
pub struct Authority {
    name: String,
    key: Key,
    root: CertificateDer<'static>,
}

/// Un certificat de serveur (chaîne : feuille puis racine) et sa clé.
#[derive(Debug, Clone)]
pub struct Served {
    chain: Vec<CertificateDer<'static>>,
    key: Key,
}

impl Default for Authority {
    fn default() -> Self {
        Self::new()
    }
}

impl Authority {
    /// L'autorité d'essai de Silex, tirée au hasard.
    #[must_use]
    pub fn new() -> Self {
        Self::named(AUTHORITY)
    }

    /// Une autorité nommée `name`, tirée au hasard.
    #[must_use]
    pub fn named(name: &str) -> Self {
        let key = Key::random();
        let root = certificate(
            &random_serial(),
            name,
            key.public(),
            name,
            &key,
            VALID,
            &[extension(
                OID_BASIC_CONSTRAINTS,
                true,
                &seq(&[&[0x01, 0x01, 0xff]]),
            )],
        );
        Self {
            name: name.to_owned(),
            key,
            root,
        }
    }

    /// Son certificat racine, celui que le client doit croire.
    #[must_use]
    pub fn root(&self) -> &CertificateDer<'static> {
        &self.root
    }

    /// Un certificat de serveur au nom DNS `dns_name`, signé par elle.
    #[must_use]
    pub fn issue(&self, dns_name: &str, validity: Validity) -> Served {
        self.issue_numbered(dns_name, validity, &random_serial())
    }

    /// Comme [`Authority::issue`], au numéro de série `serial` (positif,
    /// sans zéro de tête).
    #[must_use]
    pub fn issue_numbered(&self, dns_name: &str, validity: Validity, serial: &[u8]) -> Served {
        let key = Key::random();
        let leaf = certificate(
            serial,
            dns_name,
            key.public(),
            &self.name,
            &self.key,
            validity,
            &[
                extension(
                    OID_SUBJECT_ALT_NAME,
                    false,
                    &seq(&[&der(0x82, dns_name.as_bytes())]),
                ),
                extension(OID_EXT_KEY_USAGE, false, &seq(&[OID_SERVER_AUTH])),
            ],
        );
        Served {
            chain: vec![leaf, self.root.clone()],
            key,
        }
    }

    /// Sa liste de révocation (CRL v2, RFC 5280 § 5, DER), signée par elle,
    /// valable de 2020 à 2049 comme [`VALID`], qui révoque les numéros
    /// `revoked` (numéro de liste 1).
    #[must_use]
    pub fn revocation_list(&self, revoked: &[&[u8]]) -> Vec<u8> {
        let algorithm = seq(&[OID_ED25519]);
        let entries: Vec<Vec<u8>> = revoked
            .iter()
            .map(|number| seq(&[&der(0x02, number), &der(0x17, VALID.from.as_bytes())]))
            .collect();
        let mut tbs = vec![
            der(0x02, &[1]),
            algorithm.clone(),
            name(&self.name),
            der(0x17, VALID.from.as_bytes()),
            der(0x17, VALID.until.as_bytes()),
        ];
        if !entries.is_empty() {
            tbs.push(seq(&entries.iter().map(Vec::as_slice).collect::<Vec<_>>()));
        }
        tbs.push(der(
            0xa0,
            &seq(&[&extension(OID_CRL_NUMBER, false, &der(0x02, &[1]))]),
        ));
        let tbs = seq(&tbs.iter().map(Vec::as_slice).collect::<Vec<_>>());
        let signature = der(
            0x03,
            &[&[0u8][..], &self.key.0.sign(&tbs).to_bytes()].concat(),
        );
        seq(&[&tbs, &algorithm, &signature])
    }

    /// Une liste qui révoque `revoked` et assez d'autres numéros (huit
    /// octets, commençant par `0x7e`, qu'aucun certificat de l'essai ne
    /// porte) pour mesurer environ `size` octets : de quoi éprouver la
    /// mémoire de qui la lit.
    #[must_use]
    pub fn revocation_list_of(&self, revoked: &[u8], size: usize) -> Vec<u8> {
        let base = self.revocation_list(&[revoked]).len();
        // Une entrée : numéro de huit octets et date, environ 27 octets.
        let more = size.saturating_sub(base) / 27;
        let numbers: Vec<[u8; 8]> = (0..u64::try_from(more).unwrap_or(0))
            .map(|n| (0x7e00_0000_0000_0000_u64 | n).to_be_bytes())
            .collect();
        let mut all: Vec<&[u8]> = vec![revoked];
        all.extend(numbers.iter().map(<[u8; 8]>::as_slice));
        self.revocation_list(&all)
    }

    /// Garde l'autorité d'essai de Silex dans `dir` : sa clé et son
    /// certificat racine.
    ///
    /// # Errors
    /// Celles de l'écriture.
    pub fn save(&self, dir: &Path) -> io::Result<()> {
        fs::create_dir_all(dir)?;
        let mut key = File::create(dir.join(KEY_FILE))?;
        key.write_all(&self.key.0.to_bytes())?;
        fs::write(dir.join(ROOT_FILE), self.root.as_ref())
    }

    /// Relit l'autorité d'essai de Silex gardée dans `dir`.
    ///
    /// # Errors
    /// Celles de la lecture ; une clé qui n'a pas 32 octets.
    pub fn load(dir: &Path) -> io::Result<Self> {
        let seed: [u8; 32] = fs::read(dir.join(KEY_FILE))?
            .try_into()
            .map_err(|_| io::Error::other("clé de l'autorité d'essai illisible"))?;
        let root = CertificateDer::from(fs::read(dir.join(ROOT_FILE))?);
        Ok(Self {
            name: AUTHORITY.to_owned(),
            key: Key(ed25519_dalek::SigningKey::from_bytes(&seed)),
            root,
        })
    }
}

impl Served {
    /// La configuration d'un serveur TLS 1.3 (fournisseur d'Onyx) qui
    /// présente ce certificat.
    ///
    /// # Panics
    /// Si `rustls` refuse TLS 1.3 avec le fournisseur d'Onyx (jamais).
    #[must_use]
    pub fn server_config(&self) -> Arc<ServerConfig> {
        let key: Arc<dyn rustls::sign::SigningKey> = Arc::new(self.key.clone());
        let certified = CertifiedKey::new(self.chain.clone(), key);
        #[allow(clippy::expect_used)]
        let config = ServerConfig::builder_with_provider(Arc::new(onyx_rustls::provider(&URANDOM)))
            .with_protocol_versions(&[&rustls::version::TLS13])
            .expect("TLS 1.3 avec le fournisseur d'Onyx")
            .with_no_client_auth()
            .with_cert_resolver(Arc::new(SingleCertAndKey::from(certified)));
        Arc::new(config)
    }
}

// --- Le serveur d'une page ----------------------------------------------------

/// Un serveur HTTPS d'une page, sans entrée-sortie : il lit la demande,
/// envoie la réponse et `close_notify`.
pub struct Responder {
    conn: ServerConnection,
    body: String,
    request: Vec<u8>,
    answered: bool,
    alert: Option<String>,
}

impl Responder {
    /// Un serveur qui présente `served` et sert `body`.
    ///
    /// # Panics
    /// Si `rustls` refuse sa propre configuration (jamais).
    #[must_use]
    pub fn new(served: &Served, body: &str) -> Self {
        #[allow(clippy::expect_used)]
        let conn = ServerConnection::new(served.server_config()).expect("connexion serveur");
        Self {
            conn,
            body: body.to_owned(),
            request: Vec::new(),
            answered: false,
            alert: None,
        }
    }

    /// Rend les octets à envoyer en réponse à `received`.
    pub fn exchange(&mut self, received: &[u8]) -> Vec<u8> {
        let mut input = received;
        while !input.is_empty() && self.alert.is_none() {
            if self.conn.read_tls(&mut input).is_err() {
                break;
            }
            if let Err(error) = self.conn.process_new_packets() {
                self.alert = Some(format!("{error:?}"));
            }
        }
        let mut plain = Vec::new();
        let _ = self.conn.reader().read_to_end(&mut plain);
        self.request.extend_from_slice(&plain);
        if !self.answered && self.request.windows(4).any(|w| w == b"\r\n\r\n") {
            let response = format!(
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                self.body.len(),
                self.body
            );
            let _ = self.conn.writer().write_all(response.as_bytes());
            self.conn.send_close_notify();
            self.answered = true;
        }
        let mut out = Vec::new();
        while self.conn.wants_write() {
            if self.conn.write_tls(&mut out).is_err() {
                break;
            }
        }
        out
    }

    /// Vrai quand la page est partie : rien n'attend plus d'être envoyé.
    #[must_use]
    pub fn finished(&self) -> bool {
        (self.answered || self.alert.is_some()) && !self.conn.wants_write()
    }

    /// La poignée de main est-elle finie ?
    #[must_use]
    pub fn handshaken(&self) -> bool {
        !self.conn.is_handshaking()
    }

    /// Le texte clair reçu du client.
    #[must_use]
    pub fn request(&self) -> &[u8] {
        &self.request
    }

    /// L'erreur qui a mis fin à la session côté serveur (l'alerte du
    /// client qui refuse le certificat, par exemple).
    #[must_use]
    pub fn alert(&self) -> Option<&str> {
        self.alert.as_deref()
    }
}
