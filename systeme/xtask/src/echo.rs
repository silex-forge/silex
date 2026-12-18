//! Serveur d'écho TCP de l'hôte, pour le scénario du réseau : il renvoie
//! ce qu'il reçoit et le garde, pour que le scénario vérifie que la sonde
//! de Silex a bien envoyé ses octets.

use std::io::{self, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::thread;

/// Octets que la sonde envoie : l'octet `i` vaut `i mod 251`
/// (`silex_reseau::payload`).
pub const PROBE_BYTES: usize = 4096;

/// L'octet `i` de la sonde.
fn probe_byte(i: usize) -> u8 {
    u8::try_from(i % 251).unwrap_or(0)
}

/// Le serveur, à l'écoute sur 127.0.0.1, un port choisi par le système.
pub struct EchoServer {
    port: u16,
    received: Arc<Mutex<Vec<u8>>>,
}

impl EchoServer {
    /// Ouvre le serveur ; un fil sert chaque connexion jusqu'à sa fin.
    pub fn start() -> io::Result<Self> {
        let listener = TcpListener::bind("127.0.0.1:0")?;
        let port = listener.local_addr()?.port();
        let received = Arc::new(Mutex::new(Vec::new()));
        let kept = Arc::clone(&received);
        thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let kept = Arc::clone(&kept);
                thread::spawn(move || serve(stream, &kept));
            }
        });
        Ok(Self { port, received })
    }

    /// Port d'écoute.
    pub fn port(&self) -> u16 {
        self.port
    }

    /// Les octets reçus sont-ils ceux de la sonde ?
    pub fn check(&self) -> io::Result<()> {
        let received = self
            .received
            .lock()
            .map_or_else(|e| e.into_inner().clone(), |r| r.clone());
        let expected: Vec<u8> = (0..PROBE_BYTES).map(probe_byte).collect();
        if received == expected {
            Ok(())
        } else {
            Err(io::Error::other(format!(
                "le serveur d'écho de l'hôte a reçu {} octets, pas les {PROBE_BYTES} de la sonde",
                received.len()
            )))
        }
    }
}

/// Renvoie ce que `stream` apporte, et le garde.
fn serve(mut stream: TcpStream, kept: &Mutex<Vec<u8>>) {
    let mut buffer = [0u8; 2048];
    while let Ok(n) = stream.read(&mut buffer) {
        let Some(got) = buffer.get(..n).filter(|got| !got.is_empty()) else {
            return;
        };
        if let Ok(mut kept) = kept.lock() {
            kept.extend_from_slice(got);
        }
        if stream.write_all(got).is_err() {
            return;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn probe() -> Vec<u8> {
        (0..PROBE_BYTES).map(probe_byte).collect()
    }

    #[test]
    fn the_server_echoes_and_checks_the_probe_bytes() {
        let server = EchoServer::start().unwrap();
        assert!(server.check().is_err(), "rien reçu : refusé");
        let mut client = TcpStream::connect(("127.0.0.1", server.port())).unwrap();
        let sent = probe();
        client.write_all(&sent).unwrap();
        let mut back = vec![0; sent.len()];
        client.read_exact(&mut back).unwrap();
        assert_eq!(back, sent);
        drop(client);
        server.check().unwrap();
    }

    #[test]
    fn other_bytes_are_refused() {
        let server = EchoServer::start().unwrap();
        let mut client = TcpStream::connect(("127.0.0.1", server.port())).unwrap();
        let mut sent = probe();
        sent[100] ^= 1;
        client.write_all(&sent).unwrap();
        let mut back = vec![0; sent.len()];
        client.read_exact(&mut back).unwrap();
        let err = server.check().unwrap_err().to_string();
        assert!(err.contains("4096 octets"), "{err}");
    }

    #[test]
    fn the_pattern_is_the_one_of_the_probe() {
        let probe = probe();
        assert_eq!(probe[250], 250);
        assert_eq!(probe[251], 0);
    }
}
