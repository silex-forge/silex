//! Captures d'écran : lecture du PPM écrit par `screendump` de QEMU,
//! écriture en PNG (sans compression : aucune dépendance), comparaisons.

/// Image de 24 bits par pixel, rangée par rangée.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Picture {
    pub width: u32,
    pub height: u32,
    /// Trois octets par pixel : rouge, vert, bleu.
    pub rgb: Vec<u8>,
}

/// Plus grande dimension acceptée d'une capture.
const MAX_DIMENSION: u32 = 16_384;

/// Ce que donne [`Picture::against`], en points.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Drawn {
    pub same: u64,
    pub shaded: u64,
    pub wrong: u64,
}

impl Picture {
    /// Lit un PPM binaire (`P6`, 255 niveaux). `None` s'il est incomplet
    /// ou d'un autre genre.
    pub fn from_ppm(bytes: &[u8]) -> Option<Self> {
        let mut at = 0;
        let mut field = || {
            while bytes.get(at)?.is_ascii_whitespace() {
                at += 1;
            }
            let start = at;
            while !bytes.get(at)?.is_ascii_whitespace() {
                at += 1;
            }
            core::str::from_utf8(&bytes[start..at]).ok()
        };
        if field()? != "P6" {
            return None;
        }
        let width: u32 = field()?.parse().ok()?;
        let height: u32 = field()?.parse().ok()?;
        if field()? != "255" || width == 0 || height == 0 {
            return None;
        }
        if width > MAX_DIMENSION || height > MAX_DIMENSION {
            return None;
        }
        // Un seul blanc sépare l'en-tête des pixels.
        let data = bytes.get(at + 1..)?;
        let len = width as usize * height as usize * 3;
        (data.len() == len).then(|| Self {
            width,
            height,
            rgb: data.to_vec(),
        })
    }

    /// L'image en PPM binaire, que [`Picture::from_ppm`] relit.
    pub fn to_ppm(&self) -> Vec<u8> {
        let mut out = format!("P6\n{} {}\n255\n", self.width, self.height).into_bytes();
        out.extend_from_slice(&self.rgb);
        out
    }

    /// Le rectangle `[x0, x1) × [y0, y1)`, ramené à l'image.
    pub fn crop(&self, (x0, y0, x1, y1): (u32, u32, u32, u32)) -> Self {
        let (x1, y1) = (x1.min(self.width), y1.min(self.height));
        let rgb = (y0..y1)
            .flat_map(|y| (x0..x1).map(move |x| self.pixel(x, y)))
            .flat_map(|p| p.to_be_bytes().into_iter().skip(1))
            .collect();
        Self {
            width: x1.saturating_sub(x0),
            height: y1.saturating_sub(y0),
            rgb,
        }
    }

    /// Pixel `(x, y)` : `0xRRGGBB`.
    pub fn pixel(&self, x: u32, y: u32) -> u32 {
        let at = (y as usize * self.width as usize + x as usize) * 3;
        u32::from(self.rgb[at]) << 16
            | u32::from(self.rgb[at + 1]) << 8
            | u32::from(self.rgb[at + 2])
    }

    /// Pixels qui diffèrent de `other` dans le rectangle `[x0, x1) × [y0,
    /// y1)` ; `None` si les tailles diffèrent.
    pub fn changed_in(&self, other: &Self, (x0, y0, x1, y1): (u32, u32, u32, u32)) -> Option<u64> {
        if (self.width, self.height) != (other.width, other.height) {
            return None;
        }
        let mut n = 0;
        for y in y0..y1.min(self.height) {
            for x in x0..x1.min(self.width) {
                n += u64::from(self.pixel(x, y) != other.pixel(x, y));
            }
        }
        Some(n)
    }

    /// Pixels qui diffèrent de `other` ; `None` si les tailles diffèrent.
    pub fn changed(&self, other: &Self) -> Option<u64> {
        self.changed_in(other, (0, 0, self.width, self.height))
    }

    /// Plus petit rectangle `(x0, y0, x1, y1)` qui contient tous les
    /// pixels différents de `other` ; `None` si rien ne diffère ou si les
    /// tailles diffèrent.
    pub fn changed_box(&self, other: &Self) -> Option<(u32, u32, u32, u32)> {
        if (self.width, self.height) != (other.width, other.height) {
            return None;
        }
        let mut found: Option<(u32, u32, u32, u32)> = None;
        for y in 0..self.height {
            for x in 0..self.width {
                if self.pixel(x, y) != other.pixel(x, y) {
                    let b = found.unwrap_or((x, y, x + 1, y + 1));
                    found = Some((b.0.min(x), b.1.min(y), b.2.max(x + 1), b.3.max(y + 1)));
                }
            }
        }
        found
    }

    /// Cette image, dessinée par la carte, contre `other`, la même dessinée par
    /// le processeur, hors du rectangle `except` ; `None` si les tailles
    /// diffèrent. Un point est le même à `tolerance` niveaux près par couleur
    /// (la carte mélange avec d'autres arrondis) ; plus sombre, il est à
    /// l'ombre, que seule la carte dessine ; sinon il est faux.
    pub fn against(
        &self,
        other: &Self,
        tolerance: u8,
        except: (u32, u32, u32, u32),
    ) -> Option<Drawn> {
        if (self.width, self.height) != (other.width, other.height) {
            return None;
        }
        let (x0, y0, x1, y1) = except;
        let mut drawn = Drawn::default();
        let points = self.rgb.chunks_exact(3).zip(other.rgb.chunks_exact(3));
        for (at, (ours, theirs)) in (0_u32..).zip(points) {
            let (x, y) = (at % self.width, at / self.width);
            if (x0..x1).contains(&x) && (y0..y1).contains(&y) {
                continue;
            }
            let pairs = || ours.iter().zip(theirs);
            if pairs().all(|(a, b)| a.abs_diff(*b) <= tolerance) {
                drawn.same += 1;
            } else if pairs().all(|(a, b)| *a <= b.saturating_add(tolerance)) {
                drawn.shaded += 1;
            } else {
                drawn.wrong += 1;
            }
        }
        Some(drawn)
    }

    /// Où `part` se trouve, au point près ; `None` si nulle part.
    pub fn find(&self, part: &Self) -> Option<(u32, u32)> {
        let row = |of: &Self, x: u32, y: u32| {
            let at = (y as usize * of.width as usize + x as usize) * 3;
            at..at + part.width as usize * 3
        };
        let (right, low) = (
            self.width.checked_sub(part.width)?,
            self.height.checked_sub(part.height)?,
        );
        (0..=low)
            .flat_map(|y| (0..=right).map(move |x| (x, y)))
            .find(|(x, y)| {
                (0..part.height)
                    .all(|dy| self.rgb[row(self, *x, y + dy)] == part.rgb[row(part, 0, dy)])
            })
    }

    /// La même, le rectangle `(x0, y0, x1, y1)` noirci.
    pub fn masked(&self, (x0, y0, x1, y1): (u32, u32, u32, u32)) -> Self {
        let mut rgb = self.rgb.clone();
        let wide = self.width as usize;
        let (left, right) = (x0.min(self.width) as usize, x1.min(self.width) as usize);
        for y in y0.min(self.height)..y1.min(self.height) {
            let row = y as usize * wide;
            if left < right {
                rgb[(row + left) * 3..(row + right) * 3].fill(0);
            }
        }
        Self {
            width: self.width,
            height: self.height,
            rgb,
        }
    }

    /// Nombre de couleurs différentes, compté jusqu'à `limit`.
    pub fn colors(&self, limit: usize) -> usize {
        let mut seen = std::collections::BTreeSet::new();
        for p in self.rgb.chunks_exact(3) {
            seen.insert([p[0], p[1], p[2]]);
            if seen.len() >= limit {
                break;
            }
        }
        seen.len()
    }

    /// PNG de l'image (couleurs vraies, 8 bits, blocs « stockés »).
    pub fn to_png(&self) -> Vec<u8> {
        let row = self.width as usize * 3;
        let mut raw = Vec::with_capacity((row + 1) * self.height as usize);
        for line in self.rgb.chunks_exact(row) {
            raw.push(0); // filtre : aucun
            raw.extend_from_slice(line);
        }
        let mut zlib = vec![0x78, 0x01];
        let mut blocks = raw.chunks(0xFFFF).peekable();
        while let Some(block) = blocks.next() {
            let len = block.len() as u16;
            zlib.push(u8::from(blocks.peek().is_none()));
            zlib.extend_from_slice(&len.to_le_bytes());
            zlib.extend_from_slice(&(!len).to_le_bytes());
            zlib.extend_from_slice(block);
        }
        zlib.extend_from_slice(&adler32(&raw).to_be_bytes());

        let mut header = Vec::new();
        header.extend_from_slice(&self.width.to_be_bytes());
        header.extend_from_slice(&self.height.to_be_bytes());
        header.extend_from_slice(&[8, 2, 0, 0, 0]);
        let mut png = b"\x89PNG\r\n\x1a\n".to_vec();
        for (kind, data) in [(b"IHDR", &header), (b"IDAT", &zlib), (b"IEND", &Vec::new())] {
            png.extend_from_slice(&(data.len() as u32).to_be_bytes());
            let mut body = kind.to_vec();
            body.extend_from_slice(data);
            png.extend_from_slice(&body);
            png.extend_from_slice(&crc32(&body).to_be_bytes());
        }
        png
    }
}

/// CRC-32 (polynôme de PNG et de zlib).
fn crc32(bytes: &[u8]) -> u32 {
    let mut crc = u32::MAX;
    for b in bytes {
        crc ^= u32::from(*b);
        for _ in 0..8 {
            crc = if crc & 1 == 1 {
                crc >> 1 ^ 0xEDB8_8320
            } else {
                crc >> 1
            };
        }
    }
    !crc
}

/// Adler-32 (somme de contrôle de zlib).
fn adler32(bytes: &[u8]) -> u32 {
    let (mut a, mut b) = (1u32, 0u32);
    for byte in bytes {
        a = (a + u32::from(*byte)) % 65_521;
        b = (b + a) % 65_521;
    }
    b << 16 | a
}

#[cfg(test)]
mod tests {
    use super::*;

    fn two_by_one() -> Picture {
        Picture::from_ppm(b"P6\n2 1\n255\n\x01\x02\x03\x0A\x0B\x0C").unwrap()
    }

    #[test]
    fn a_ppm_is_read_pixel_by_pixel() {
        let p = two_by_one();
        assert_eq!((p.width, p.height), (2, 1));
        assert_eq!((p.pixel(0, 0), p.pixel(1, 0)), (0x01_02_03, 0x0A_0B_0C));
    }

    #[test]
    fn a_crop_is_written_and_read_back() {
        let p = two_by_one();
        assert_eq!(Picture::from_ppm(&p.to_ppm()), Some(p.clone()));
        let right = p.crop((1, 0, 9, 9));
        assert_eq!((right.width, right.height), (1, 1));
        assert_eq!(right.pixel(0, 0), 0x0A_0B_0C);
    }

    #[test]
    fn a_truncated_or_foreign_file_is_refused() {
        assert_eq!(Picture::from_ppm(b"P6\n2 1\n255\n\x01\x02\x03"), None);
        assert_eq!(Picture::from_ppm(b"P5\n1 1\n255\n\x01"), None);
        assert_eq!(Picture::from_ppm(b"P6\n1 1\n65535\n\x01\x02\x03"), None);
        assert_eq!(Picture::from_ppm(b"P6\n0 1\n255\n"), None);
        assert_eq!(Picture::from_ppm(b"P6\n99999 99999\n255\n"), None);
        assert_eq!(Picture::from_ppm(b""), None);
    }

    #[test]
    fn checksums_match_their_published_values() {
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
        assert_eq!(adler32(b"Wikipedia"), 0x11E6_0398);
    }

    #[test]
    fn a_png_has_its_signature_its_size_and_its_three_chunks() {
        let png = two_by_one().to_png();
        assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n");
        assert_eq!(&png[12..16], b"IHDR");
        assert_eq!(&png[16..24], [0, 0, 0, 2, 0, 0, 0, 1]);
        // IDAT : en-tête zlib, un bloc stocké final de 7 octets (filtre
        // puis six octets de couleur).
        let idat = png.windows(4).position(|w| w == b"IDAT").unwrap() + 4;
        assert_eq!(
            &png[idat..idat + 14],
            [0x78, 0x01, 1, 7, 0, 0xF8, 0xFF, 0, 1, 2, 3, 10, 11, 12]
        );
        assert_eq!(&png[png.len() - 8..png.len() - 4], b"IEND");
    }

    #[test]
    fn differences_are_counted_and_boxed() {
        let a = two_by_one();
        let mut b = a.clone();
        assert_eq!((a.changed(&b), a.changed_box(&b)), (Some(0), None));
        b.rgb[5] = 0;
        assert_eq!(a.changed(&b), Some(1));
        assert_eq!(a.changed_box(&b), Some((1, 0, 2, 1)));
        assert_eq!(a.changed_in(&b, (0, 0, 1, 1)), Some(0));
        let other = Picture::from_ppm(b"P6\n1 1\n255\n\x01\x02\x03").unwrap();
        assert_eq!(a.changed(&other), None);
    }

    #[test]
    fn a_part_is_found_where_it_is_and_nowhere_else() {
        let p = two_by_one();
        assert_eq!(p.find(&p.crop((1, 0, 2, 1))), Some((1, 0)));
        assert_eq!(p.find(&p), Some((0, 0)));
        assert_eq!(p.find(&p.masked((0, 0, 1, 1))), None);
        assert_eq!(p.crop((0, 0, 1, 1)).find(&p), None);
    }

    #[test]
    fn a_masked_picture_is_black_there_and_the_same_elsewhere() {
        let p = two_by_one();
        let hidden = p.masked((1, 0, 9, 9));
        assert_eq!(hidden.pixel(0, 0), p.pixel(0, 0));
        assert_eq!(hidden.pixel(1, 0), 0);
        assert!(p.masked((5, 5, 9, 9)) == p);
    }

    #[test]
    fn colors_are_counted_up_to_the_limit() {
        assert_eq!(two_by_one().colors(16), 2);
        assert_eq!(two_by_one().colors(1), 1);
    }

    /// L'ombre n'est ni une erreur ni la même chose ; un point plus clair, ou
    /// d'une autre teinte, est faux.
    #[test]
    fn a_picture_of_the_card_may_only_be_darker() {
        let of = |points: [[u8; 3]; 5]| Picture {
            width: 5,
            height: 1,
            rgb: points.concat(),
        };
        let processor = of([[100, 100, 100]; 5]);
        let card = of([
            [101, 99, 100],
            [60, 60, 60],
            [103, 100, 100],
            [60, 60, 110],
            [0, 200, 0],
        ]);
        let found = card.against(&processor, 1, (4, 0, 5, 1));
        let wanted = super::Drawn {
            same: 1,
            shaded: 1,
            wrong: 2,
        };
        assert_eq!(found, Some(wanted));
        assert_eq!(
            card.against(&of([[0; 3]; 5]).crop((0, 0, 4, 1)), 1, (0, 0, 0, 0)),
            None
        );
    }
}
