//! Juste assez de QMP pour tenir une touche : `sendkey`, au moniteur, appuie
//! et relâche d'un seul tenant, et n'envoie jamais deux fois le même appui.
//! Ici chaque événement part seul, comme d'un vrai clavier : une touche tenue
//! pendant que d'autres se pressent, et les appuis qu'un clavier PS/2 répète.

use std::io::{self, BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::time::Duration;

/// Délai d'une réponse attendue.
const DEADLINE: Duration = Duration::from_secs(20);
/// Un clavier PS/2 répète après ce délai, puis à cet intervalle (valeurs de
/// mise sous tension : 500 ms, 10,9 fois par seconde).
const TYPEMATIC_DELAY: Duration = Duration::from_millis(500);
const TYPEMATIC_PERIOD: Duration = Duration::from_millis(92);

/// Un client QMP, au clavier de la machine.
pub struct Keyboard {
    stream: BufReader<UnixStream>,
}

/// L'événement d'une touche (nom de QEMU), appuyée ou relâchée.
fn event(name: &str, down: bool) -> String {
    format!(
        "{{\"execute\":\"input-send-event\",\"arguments\":{{\"events\":[{{\"type\":\"key\",\
         \"data\":{{\"down\":{down},\"key\":{{\"type\":\"qcode\",\"data\":\"{name}\"}}}}}}]}}}}"
    )
}

impl Keyboard {
    /// Se connecte à la prise `path` et négocie.
    pub fn connect(path: &Path) -> io::Result<Self> {
        let stream = UnixStream::connect(path)?;
        stream.set_read_timeout(Some(DEADLINE))?;
        let mut keyboard = Self {
            stream: BufReader::new(stream),
        };
        keyboard.line()?;
        keyboard.ask("{\"execute\":\"qmp_capabilities\"}")?;
        Ok(keyboard)
    }

    fn line(&mut self) -> io::Result<String> {
        let mut line = String::new();
        if self.stream.read_line(&mut line)? == 0 {
            return Err(io::Error::other("QMP : prise fermée"));
        }
        Ok(line)
    }

    /// Envoie `command` et attend sa réponse ; les événements que QEMU
    /// intercale sont passés.
    fn ask(&mut self, command: &str) -> io::Result<()> {
        writeln!(self.stream.get_mut(), "{command}")?;
        loop {
            let line = self.line()?;
            if line.starts_with("{\"return\"") {
                return Ok(());
            }
            if line.starts_with("{\"error\"") {
                return Err(io::Error::other(format!("QMP : {}", line.trim())));
            }
        }
    }

    /// Appuie sur `name`.
    pub fn down(&mut self, name: &str) -> io::Result<()> {
        self.ask(&event(name, true))
    }

    /// Relâche `name`.
    pub fn up(&mut self, name: &str) -> io::Result<()> {
        self.ask(&event(name, false))
    }
}

/// Un clavier PS/2 pendant qu'une touche est tenue : quand il répète l'appui.
pub struct Typematic {
    next: Duration,
}

impl Typematic {
    pub const fn new() -> Self {
        Self {
            next: TYPEMATIC_DELAY,
        }
    }

    /// Tenue depuis `held`, la touche se répète-t-elle maintenant ? Une fois au
    /// plus par intervalle.
    pub fn due(&mut self, held: Duration) -> bool {
        let due = held >= self.next;
        if due {
            // Compté d'ici : après un retard, pas de rafale.
            self.next = held + TYPEMATIC_PERIOD;
        }
        due
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::net::UnixListener;

    #[test]
    fn a_held_key_repeats_like_a_ps2_keyboard() {
        let mut keys = Typematic::new();
        let pressed: Vec<u64> = (0..=700)
            .filter(|ms| keys.due(Duration::from_millis(*ms)))
            .collect();
        assert_eq!(pressed, [500, 592, 684]);
        // Un retard de l'hôte n'en rapproche pas deux.
        assert!(keys.due(Duration::from_millis(1000)));
        assert!(!keys.due(Duration::from_millis(1091)));
        assert!(keys.due(Duration::from_millis(1092)));
    }

    #[test]
    fn each_event_waits_for_its_own_answer_and_a_refusal_is_said() {
        let dir = crate::build::work_dir().join("essais").join("qmp");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = crate::qemu::socket(&dir, "q.sock");
        let listener = UnixListener::bind(&path).unwrap();
        let server = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            stream.write_all(b"{\"QMP\": {}}\n").unwrap();
            let mut asked = BufReader::new(stream.try_clone().unwrap()).lines();
            let mut seen = Vec::new();
            for answer in [
                "{\"return\": {}}\n",
                "{\"timestamp\": {}, \"event\": \"X\"}\n{\"return\": {}}\n",
                "{\"error\": {\"desc\": \"non\"}}\n",
            ] {
                seen.push(asked.next().unwrap().unwrap());
                stream.write_all(answer.as_bytes()).unwrap();
            }
            seen
        });
        let mut keyboard = Keyboard::connect(&path).unwrap();
        keyboard.down("x").unwrap();
        assert!(keyboard.up("x").unwrap_err().to_string().contains("non"));
        let seen = server.join().unwrap();
        assert_eq!(seen[1], event("x", true));
        assert_eq!(seen[2], event("x", false));
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
