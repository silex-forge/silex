//! QEMU (q35 + OVMF) : lancement, moniteur (touches, souris, captures),
//! journal du noyau lu sur le port série.

use std::env;
use std::fs;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::thread::sleep;
use std::time::{Duration, Instant};

use crate::picture::Picture;

/// Micrologiciels essayés : (code, variables).
const OVMF: [(&str, &str); 3] = [
    (
        "/usr/share/edk2/x64/OVMF_CODE.4m.fd",
        "/usr/share/edk2/x64/OVMF_VARS.4m.fd",
    ),
    (
        "/usr/share/OVMF/OVMF_CODE_4M.fd",
        "/usr/share/OVMF/OVMF_VARS_4M.fd",
    ),
    (
        "/usr/share/edk2/ovmf/OVMF_CODE.fd",
        "/usr/share/edk2/ovmf/OVMF_VARS.fd",
    ),
];

/// Mémoire de la machine, en Mio.
const MEMORY_MIB: u32 = 512;
/// Plus grand journal série relu.
const MAX_LOG: u64 = 4 << 20;
/// Pas des attentes.
const STEP: Duration = Duration::from_millis(100);

/// OVMF : `SILEX_OVMF_CODE` et `SILEX_OVMF_VARS` ensemble, sinon le premier
/// couple installé.
fn locate_ovmf() -> io::Result<(PathBuf, PathBuf)> {
    if let (Ok(code), Ok(vars)) = (env::var("SILEX_OVMF_CODE"), env::var("SILEX_OVMF_VARS")) {
        return Ok((code.into(), vars.into()));
    }
    OVMF.iter()
        .map(|(c, v)| (PathBuf::from(c), PathBuf::from(v)))
        .find(|(c, v)| c.is_file() && v.is_file())
        .ok_or_else(|| {
            io::Error::other(
                "micrologiciel OVMF introuvable (SILEX_OVMF_CODE et SILEX_OVMF_VARS le désignent)",
            )
        })
}

/// Comment la machine est montrée et écoutée.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// Fenêtre de QEMU, port série sur la sortie standard.
    Window,
    /// Sans fenêtre : moniteur sur l'entrée standard de QEMU, port série
    /// dans le fichier donné.
    Driven,
}

/// Arguments de QEMU.
fn args(code: &Path, vars: &Path, esp: &Path, kvm: bool, mode: Mode, serial: &Path) -> Vec<String> {
    let mut args: Vec<String> = ["-machine", "q35", "-no-reboot"].map(String::from).to_vec();
    let cpu = if kvm { "host,la57=off" } else { "max,la57=off" };
    args.extend(["-cpu".to_string(), cpu.to_string()]);
    if kvm {
        args.extend(["-accel", "kvm"].map(String::from));
    }
    args.extend([
        "-m".to_string(),
        format!("{MEMORY_MIB}M"),
        "-drive".to_string(),
        format!("if=pflash,format=raw,readonly=on,file={}", code.display()),
        "-drive".to_string(),
        format!("if=pflash,format=raw,file={}", vars.display()),
        "-drive".to_string(),
        format!("format=raw,file=fat:rw:{}", esp.display()),
        "-nic".to_string(),
        "none".to_string(),
    ]);
    match mode {
        Mode::Window => args.extend(["-serial", "stdio"].map(String::from)),
        Mode::Driven => args.extend([
            "-display".to_string(),
            "none".to_string(),
            "-monitor".to_string(),
            "stdio".to_string(),
            "-serial".to_string(),
            format!("file:{}", serial.display()),
        ]),
    }
    args
}

/// KVM si l'hôte l'offre et que `SILEX_NO_KVM` n'est pas défini.
fn kvm() -> bool {
    env::var_os("SILEX_NO_KVM").is_none() && Path::new("/dev/kvm").exists()
}

/// Prépare la commande : copie fraîche des variables d'OVMF dans `dir`.
fn command(esp: &Path, dir: &Path, mode: Mode) -> io::Result<Command> {
    let (code, vars) = locate_ovmf()?;
    fs::create_dir_all(dir)?;
    let vars_copy = dir.join("ovmf-vars.fd");
    fs::copy(&vars, &vars_copy)?;
    let mut cmd = Command::new("qemu-system-x86_64");
    cmd.args(args(
        &code,
        &vars_copy,
        esp,
        kvm(),
        mode,
        &dir.join("serial.log"),
    ));
    Ok(cmd)
}

/// Lance Silex dans une fenêtre et attend la fin de QEMU.
pub fn run_window(esp: &Path, dir: &Path) -> io::Result<()> {
    let status = command(esp, dir, Mode::Window)?.status()?;
    if status.success() {
        Ok(())
    } else {
        Err(io::Error::other(format!("QEMU a fini en {status}")))
    }
}

/// Une machine pilotée par son moniteur.
pub struct Machine {
    child: Child,
    monitor: ChildStdin,
    dir: PathBuf,
}

impl Machine {
    /// Démarre l'ESP `esp` ; fichiers de travail dans `dir`.
    pub fn start(esp: &Path, dir: &Path) -> io::Result<Self> {
        let mut cmd = command(esp, dir, Mode::Driven)?;
        let serial = dir.join("serial.log");
        if serial.exists() {
            fs::remove_file(&serial)?;
        }
        let mut child = cmd
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()?;
        let monitor = child.stdin.take().expect("entrée du moniteur");
        Ok(Self {
            child,
            monitor,
            dir: dir.to_path_buf(),
        })
    }

    /// Journal du noyau écrit jusqu'ici (borné).
    pub fn log(&self) -> String {
        let path = self.dir.join("serial.log");
        let mut text = Vec::new();
        if let Ok(file) = fs::File::open(path) {
            let _ = file.take(MAX_LOG).read_to_end(&mut text);
        }
        String::from_utf8_lossy(&text).into_owned()
    }

    /// Attend que le journal contienne `needle`.
    pub fn wait_for(&mut self, needle: &str, timeout: Duration) -> io::Result<()> {
        let end = Instant::now() + timeout;
        loop {
            if self.log().contains(needle) {
                return Ok(());
            }
            if let Some(status) = self.child.try_wait()? {
                return Err(io::Error::other(format!(
                    "QEMU a fini ({status}) avant « {needle} »"
                )));
            }
            if Instant::now() >= end {
                return Err(io::Error::other(format!(
                    "« {needle} » absent du journal après {} s",
                    timeout.as_secs()
                )));
            }
            sleep(STEP);
        }
    }

    /// Envoie une commande au moniteur.
    pub fn monitor(&mut self, command: &str) -> io::Result<()> {
        writeln!(self.monitor, "{command}")?;
        self.monitor.flush()
    }

    /// Appuie et relâche une touche (nom du moniteur : `a`, `ret`,
    /// `meta_l`, `shift-a`…).
    pub fn key(&mut self, name: &str) -> io::Result<()> {
        self.monitor(&format!("sendkey {name}"))?;
        // `sendkey` tient la touche 100 ms : la suivante part après.
        sleep(Duration::from_millis(200));
        Ok(())
    }

    /// Déplace la souris de `(dx, dy)` points (vers la droite, vers le bas).
    pub fn mouse_move(&mut self, dx: i32, dy: i32) -> io::Result<()> {
        self.monitor(&format!("mouse_move {dx} {dy}"))?;
        sleep(STEP);
        Ok(())
    }

    /// Enfonce (`true`) ou relâche le bouton gauche.
    pub fn mouse_left(&mut self, pressed: bool) -> io::Result<()> {
        self.monitor(&format!("mouse_button {}", u8::from(pressed)))?;
        sleep(STEP);
        Ok(())
    }

    /// Capture l'écran.
    pub fn screenshot(&mut self) -> io::Result<Picture> {
        let path = self.dir.join("screen.ppm");
        if path.exists() {
            fs::remove_file(&path)?;
        }
        self.monitor(&format!("screendump {}", path.display()))?;
        let end = Instant::now() + Duration::from_secs(10);
        loop {
            sleep(STEP);
            let ready = fs::metadata(&path).is_ok_and(|m| m.is_file() && m.len() < 1 << 30);
            if ready && let Some(picture) = Picture::from_ppm(&fs::read(&path)?) {
                return Ok(picture);
            }
            if Instant::now() >= end {
                return Err(io::Error::other("capture d'écran absente après 10 s"));
            }
        }
    }

    /// Capture l'écran une fois qu'il ne change plus (deux captures de
    /// suite identiques).
    pub fn settled(&mut self) -> io::Result<Picture> {
        let mut last = self.screenshot()?;
        for _ in 0..40 {
            sleep(Duration::from_millis(150));
            let next = self.screenshot()?;
            if next == last {
                return Ok(next);
            }
            last = next;
        }
        Err(io::Error::other("l'écran change encore après 6 s"))
    }
}

impl Drop for Machine {
    fn drop(&mut self) {
        let _ = self.monitor("quit");
        let end = Instant::now() + Duration::from_secs(3);
        while Instant::now() < end {
            if matches!(self.child.try_wait(), Ok(Some(_))) {
                return;
            }
            sleep(STEP);
        }
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn joined(kvm: bool, mode: Mode) -> String {
        args(
            Path::new("/c.fd"),
            Path::new("/v.fd"),
            Path::new("/esp"),
            kvm,
            mode,
            Path::new("/s.log"),
        )
        .join(" ")
    }

    #[test]
    fn a_driven_machine_has_no_window_a_monitor_and_a_serial_file() {
        let a = joined(false, Mode::Driven);
        for part in [
            "-machine q35",
            "-cpu max,la57=off",
            "-m 512M",
            "if=pflash,format=raw,readonly=on,file=/c.fd",
            "if=pflash,format=raw,file=/v.fd",
            "format=raw,file=fat:rw:/esp",
            "-display none",
            "-monitor stdio",
            "-serial file:/s.log",
            "-nic none",
            "-no-reboot",
        ] {
            assert!(a.contains(part), "{part} absent de {a}");
        }
        assert!(!a.contains("kvm"), "{a}");
    }

    #[test]
    fn a_window_shows_the_screen_and_the_serial_port() {
        let a = joined(true, Mode::Window);
        assert!(
            a.contains("-serial stdio") && !a.contains("-display none"),
            "{a}"
        );
        assert!(
            a.contains("-cpu host,la57=off") && a.contains("-accel kvm"),
            "{a}"
        );
    }
}
