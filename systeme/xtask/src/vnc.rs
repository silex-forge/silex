//! Juste assez de RFB 3.8 (sans sécurité, sur une prise Unix) pour voir ce
//! que QEMU montre de la carte graphique : la forme du curseur qu'elle
//! tient (pseudo-encodage `Cursor` : le curseur n'est pas dans l'image) et
//! demander une autre taille d'écran (`SetDesktopSize`), que QEMU fait
//! suivre à la carte virtio-gpu comme un changement de définition. Calqué
//! sur le client des scénarios de Quartz.

use std::io::{self, Read, Write};
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::thread::sleep;
use std::time::{Duration, Instant};

use crate::picture::Picture;

/// Encodages RFB : pixels bruts, et pseudo-encodages du curseur et de la
/// taille de l'écran (étendue, celle qui permet de la demander).
const RAW: i32 = 0;
const CURSOR: i32 = -239;
const EXTENDED_DESKTOP_SIZE: i32 = -308;
/// Délai d'une lecture attendue.
const DEADLINE: Duration = Duration::from_secs(20);

/// La forme du curseur reçue : point actif, côtés, pixels `0x00RRGGBB`
/// et masque (vrai : montré).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Shape {
    pub hot: (u16, u16),
    pub width: u16,
    pub height: u16,
    pub pixels: Vec<u32>,
    pub shown: Vec<bool>,
}

/// Un client VNC.
pub struct Vnc {
    stream: UnixStream,
    pub width: u16,
    pub height: u16,
    /// Dernière forme du curseur reçue.
    pub cursor: Option<Shape>,
    /// L'image, trois octets par point (rouge, vert, bleu), et ce que la
    /// dernière mise à jour en a donné (points).
    frame: Vec<u8>,
    painted: usize,
}

fn refused(what: String) -> io::Error {
    io::Error::other(format!("VNC : {what}"))
}

fn be16(bytes: &[u8]) -> u16 {
    u16::from_be_bytes([bytes[0], bytes[1]])
}

fn be32(bytes: &[u8]) -> u32 {
    u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]])
}

impl Vnc {
    /// Se connecte à la prise `path` (attendue jusqu'à 10 s).
    pub fn connect(path: &Path) -> io::Result<Self> {
        let end = Instant::now() + Duration::from_secs(10);
        while !path.exists() && Instant::now() < end {
            sleep(Duration::from_millis(100));
        }
        let stream = UnixStream::connect(path)?;
        stream.set_read_timeout(Some(DEADLINE))?;
        let mut vnc = Self {
            stream,
            width: 0,
            height: 0,
            cursor: None,
            frame: Vec::new(),
            painted: 0,
        };
        if !vnc.read(12)?.starts_with(b"RFB 003.") {
            return Err(refused("bannière inattendue".into()));
        }
        vnc.stream.write_all(b"RFB 003.008\n")?;
        let count = vnc.read(1)?[0];
        let types = vnc.read(usize::from(count))?;
        if !types.contains(&1) {
            return Err(refused(format!(
                "pas de connexion sans sécurité ({types:?})"
            )));
        }
        vnc.stream.write_all(&[1])?;
        if vnc.read(4)? != [0; 4] {
            return Err(refused("connexion refusée".into()));
        }
        // Partagée.
        vnc.stream.write_all(&[1])?;
        let size = vnc.read(4)?;
        (vnc.width, vnc.height) = (be16(&size), be16(&size[2..]));
        vnc.read(16)?;
        let name = be32(&vnc.read(4)?) as usize;
        vnc.read(name)?;
        // 32 bits par pixel, petit-boutiste, rouge en 16, vert en 8, bleu
        // en 0.
        let mut format = vec![0, 0, 0, 0, 32, 24, 0, 1];
        format.extend_from_slice(&255u16.to_be_bytes());
        format.extend_from_slice(&255u16.to_be_bytes());
        format.extend_from_slice(&255u16.to_be_bytes());
        format.extend_from_slice(&[16, 8, 0, 0, 0, 0]);
        vnc.stream.write_all(&format)?;
        let encodings = [RAW, CURSOR, EXTENDED_DESKTOP_SIZE];
        let mut message = vec![2, 0];
        message.extend_from_slice(&(encodings.len() as u16).to_be_bytes());
        for code in encodings {
            message.extend_from_slice(&code.to_be_bytes());
        }
        vnc.stream.write_all(&message)?;
        Ok(vnc)
    }

    fn read(&mut self, count: usize) -> io::Result<Vec<u8>> {
        let mut data = vec![0; count];
        self.stream.read_exact(&mut data)?;
        Ok(data)
    }

    /// Demande une mise à jour de tout l'écran.
    pub fn request(&mut self) -> io::Result<()> {
        let mut message = vec![3, 0, 0, 0, 0, 0];
        message.extend_from_slice(&self.width.to_be_bytes());
        message.extend_from_slice(&self.height.to_be_bytes());
        self.stream.write_all(&message)
    }

    /// Lit ce que QEMU envoie pendant `time` : taille de l'écran et forme
    /// du curseur retenues, pixels ignorés.
    pub fn drain(&mut self, time: Duration) -> io::Result<()> {
        self.read_until(Instant::now() + time, |_| false)
    }

    /// L'image entière, demandée et reçue maintenant, sans le curseur.
    pub fn picture(&mut self) -> io::Result<Picture> {
        // Une taille changée entre-temps : l'image est redemandée.
        for _ in 0..5 {
            self.painted = 0;
            self.request()?;
            self.read_until(Instant::now() + DEADLINE, |vnc| vnc.painted > 0)?;
            let (width, height) = (u32::from(self.width), u32::from(self.height));
            if self.painted == width as usize * height as usize {
                return Ok(Picture {
                    width,
                    height,
                    rgb: self.frame.clone(),
                });
            }
        }
        Err(refused("aucune image entière reçue".into()))
    }

    /// Lit ce que QEMU envoie jusqu'à `end`, ou jusqu'à ce que `done` le dise.
    fn read_until(&mut self, end: Instant, done: impl Fn(&Self) -> bool) -> io::Result<()> {
        while !done(self) {
            let left = end.saturating_duration_since(Instant::now());
            if left.is_zero() {
                break;
            }
            self.stream.set_read_timeout(Some(left))?;
            let mut kind = [0u8; 1];
            match self.stream.read_exact(&mut kind) {
                Ok(()) => {}
                Err(e)
                    if matches!(
                        e.kind(),
                        io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut
                    ) =>
                {
                    break;
                }
                Err(e) => return Err(e),
            }
            self.stream.set_read_timeout(Some(DEADLINE))?;
            match kind[0] {
                0 => self.update()?,
                // Couleurs.
                1 => {
                    let head = self.read(5)?;
                    self.read(6 * usize::from(be16(&head[3..])))?;
                }
                // Sonnerie.
                2 => {}
                // Presse-papiers.
                3 => {
                    let head = self.read(7)?;
                    self.read(be32(&head[3..]) as usize)?;
                }
                other => return Err(refused(format!("message {other} inconnu"))),
            }
        }
        self.stream.set_read_timeout(Some(DEADLINE))
    }

    /// Une mise à jour : ses rectangles.
    fn update(&mut self) -> io::Result<()> {
        let head = self.read(3)?;
        for _ in 0..be16(&head[1..]) {
            let r = self.read(12)?;
            let (x, y, width, height) = (be16(&r), be16(&r[2..]), be16(&r[4..]), be16(&r[6..]));
            let encoding = be32(&r[8..]) as i32;
            let area = usize::from(width) * usize::from(height);
            match encoding {
                RAW => {
                    let bytes = self.read(area * 4)?;
                    self.paint((x, y, width, height), &bytes);
                }
                CURSOR => {
                    let bytes = self.read(area * 4)?;
                    let stride = usize::from(width).div_ceil(8);
                    let mask = self.read(stride * usize::from(height))?;
                    let pixels = bytes
                        .chunks_exact(4)
                        .map(|p| u32::from_le_bytes([p[0], p[1], p[2], p[3]]) & 0xFF_FFFF)
                        .collect();
                    let shown = (0..area)
                        .map(|i| {
                            let (px, py) = (i % usize::from(width), i / usize::from(width));
                            mask[py * stride + px / 8] >> (7 - px % 8) & 1 == 1
                        })
                        .collect();
                    self.cursor = Some(Shape {
                        hot: (x, y),
                        width,
                        height,
                        pixels,
                        shown,
                    });
                }
                EXTENDED_DESKTOP_SIZE => {
                    let screens = self.read(4)?[0];
                    self.read(16 * usize::from(screens))?;
                    // x : la raison (1 : à la demande de ce client), y : le
                    // résultat (0 : fait ; 4 : demande transmise, ce que
                    // fait QEMU pour une carte virtio-gpu).
                    if x == 1 && y != 0 && y != 4 {
                        return Err(refused(format!("taille {width}x{height} refusée ({y})")));
                    }
                    (self.width, self.height) = (width, height);
                }
                other => return Err(refused(format!("encodage {other} inattendu"))),
            }
        }
        Ok(())
    }

    /// Pose dans l'image le rectangle reçu ; ce qui en sort est ignoré.
    fn paint(&mut self, (x, y, width, height): (u16, u16, u16, u16), bytes: &[u8]) {
        let [x, y, width, height] = [x, y, width, height].map(usize::from);
        let (across, down) = (usize::from(self.width), usize::from(self.height));
        self.frame.resize(across * down * 3, 0);
        if width == 0 || x + width > across || y + height > down {
            return;
        }
        for (row, line) in bytes.chunks_exact(width * 4).enumerate() {
            let at = ((y + row) * across + x) * 3;
            let into = &mut self.frame[at..at + width * 3];
            for (to, from) in into.chunks_exact_mut(3).zip(line.chunks_exact(4)) {
                to.copy_from_slice(&[from[2], from[1], from[0]]);
            }
        }
        self.painted += width * height;
    }

    /// La forme du curseur, après une demande de tout l'écran.
    pub fn shape(&mut self) -> io::Result<Shape> {
        self.request()?;
        self.drain(Duration::from_secs(2))?;
        self.cursor
            .clone()
            .ok_or_else(|| refused("aucun curseur défini par la carte".into()))
    }

    /// Demande un écran de `width` × `height` (`SetDesktopSize`).
    pub fn resize(&mut self, width: u16, height: u16) -> io::Result<()> {
        let mut message = vec![251, 0];
        message.extend_from_slice(&width.to_be_bytes());
        message.extend_from_slice(&height.to_be_bytes());
        message.extend_from_slice(&[1, 0]);
        message.extend_from_slice(&0u32.to_be_bytes());
        message.extend_from_slice(&[0, 0, 0, 0]);
        message.extend_from_slice(&width.to_be_bytes());
        message.extend_from_slice(&height.to_be_bytes());
        message.extend_from_slice(&0u32.to_be_bytes());
        self.stream.write_all(&message)
    }
}
