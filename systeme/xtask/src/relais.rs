//! Le relais des serveurs HTTPS d'essai : l'émulateur le lance pour chaque
//! connexion de Silex vers 10.0.2.100:443 à 446 (`guestfwd=…-cmd:`), son
//! entrée et sa sortie branchées sur la connexion ; il la mène au serveur
//! de l'hôte et finit quand les deux sens sont clos. Une redirection vers
//! un périphérique (`-tcp:`) ne finit jamais ses connexions : la pile de
//! Silex, qui n'en tient que quatre, garderait chacune pour toujours.

use std::io::{self, Read, Write};
use std::net::{Shutdown, TcpStream};
use std::thread;

/// La sous-commande de `cargo xtask` que l'émulateur lance.
pub const COMMAND: &str = "relais";

/// Mène `input` vers le serveur de l'hôte au port `port`, et sa réponse
/// vers `output`, jusqu'à ce que les deux sens soient clos.
pub fn relay<R, W>(port: u16, mut input: R, mut output: W) -> io::Result<()>
where
    R: Read + Send + 'static,
    W: Write,
{
    let server = TcpStream::connect(("127.0.0.1", port))?;
    let mut upstream = server.try_clone()?;
    let sending = thread::spawn(move || {
        let _ = io::copy(&mut input, &mut upstream);
        // Silex a fermé : le serveur le voit.
        let _ = upstream.shutdown(Shutdown::Write);
    });
    // Chaque morceau vidé aussitôt : la sortie standard ne se vide
    // d'elle-même qu'aux fins de ligne, que TLS n'a pas.
    let mut downstream = server;
    let mut buffer = [0u8; 16 * 1024];
    loop {
        let n = downstream.read(&mut buffer)?;
        if n == 0 {
            break;
        }
        output.write_all(buffer.get(..n).unwrap_or(&[]))?;
        output.flush()?;
    }
    let _ = sending.join();
    Ok(())
}

/// `cargo xtask relais <port>` : entrée et sortie standard.
pub fn run(rest: &[String]) -> io::Result<()> {
    let port = rest
        .first()
        .and_then(|p| p.parse().ok())
        .ok_or_else(|| io::Error::other("relais : <port> attendu"))?;
    relay(port, io::stdin(), io::stdout().lock())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::TcpListener;
    use std::sync::{Arc, Mutex};

    /// Ce que Silex envoie arrive au serveur, sa fin aussi ; la réponse
    /// revient vidée morceau par morceau, avant que le serveur ferme (sans
    /// quoi la poignée de main TLS attendrait pour toujours), et le relais
    /// finit quand il ferme.
    #[test]
    fn both_ways_are_carried_flushed_and_the_relay_ends_with_the_server() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let (close, closing) = std::sync::mpsc::channel::<()>();
        let server = thread::spawn(move || {
            let (mut conn, _) = listener.accept().unwrap();
            let mut asked = Vec::new();
            conn.read_to_end(&mut asked).unwrap();
            conn.write_all(&asked.to_ascii_uppercase()).unwrap();
            // Ouvert tant que la réponse n'est pas vue.
            let _ = closing.recv_timeout(std::time::Duration::from_secs(5));
            asked
        });
        let flushed = Arc::new(Mutex::new(Vec::new()));
        let out = Flushed {
            pending: Vec::new(),
            flushed: Arc::clone(&flushed),
        };
        let relaying =
            thread::spawn(move || relay(port, io::Cursor::new(b"bonjour".to_vec()), out));
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(4);
        while flushed.lock().unwrap().as_slice() != b"BONJOUR" {
            assert!(std::time::Instant::now() < deadline, "réponse non vidée");
            thread::sleep(std::time::Duration::from_millis(10));
        }
        close.send(()).unwrap();
        assert_eq!(server.join().unwrap(), b"bonjour");
        relaying.join().unwrap().unwrap();
    }

    /// Une sortie qui ne rend que ce qui a été vidé, comme la sortie
    /// standard sans fin de ligne.
    struct Flushed {
        pending: Vec<u8>,
        flushed: Arc<Mutex<Vec<u8>>>,
    }

    impl Write for Flushed {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            self.pending.extend_from_slice(bytes);
            Ok(bytes.len())
        }

        fn flush(&mut self) -> io::Result<()> {
            self.flushed.lock().unwrap().append(&mut self.pending);
            Ok(())
        }
    }

    #[test]
    fn a_missing_port_is_refused() {
        assert!(run(&[]).is_err());
        assert!(run(&["x".to_string()]).is_err());
    }
}
