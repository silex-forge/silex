//! L'image du bureau recopiée vers le tampon d'écran
//! (`docs/interface-bureau.md` de Jaspe, 2.1).

use jaspe_geom::Rect;
use jaspe_raster::Pixels;
use quartz_fb::{Geometry, GeometryError, RawFormat, RawMode};

/// Format de pixel annoncé par Basalte dans le bloc de départ : octets
/// rouge, vert, bleu, réservé.
pub const FORMAT_RGB: u32 = 0;
/// Octets bleu, vert, rouge, réservé (celui de QEMU).
pub const FORMAT_BGR: u32 = 1;

/// Géométrie vérifiée par `quartz-fb` du tampon annoncé par Basalte :
/// `stride` en pixels par ligne, `format` [`FORMAT_RGB`] ou
/// [`FORMAT_BGR`], `bytes` la taille de l'objet mémoire reçu.
///
/// # Errors
///
/// [`GeometryError`] : le mode est refusé, rien ne doit être dessiné.
pub fn geometry(
    width: u32,
    height: u32,
    stride: u32,
    format: u32,
    bytes: u64,
) -> Result<Geometry, GeometryError> {
    let format = match format {
        FORMAT_RGB => RawFormat::Rgbx,
        FORMAT_BGR => RawFormat::Bgrx,
        _ => RawFormat::BltOnly,
    };
    Geometry::new(&RawMode {
        width,
        height,
        stride: stride.saturating_mul(4),
        bytes,
        format,
    })
}

/// Le tampon d'écran, vu comme une suite de mots de 32 bits.
pub trait Scanout {
    /// Écrit `words` à partir du mot d'indice `first`. La géométrie
    /// garantit que la suite tient dans le tampon.
    fn write(&mut self, first: usize, words: &[u32]);
}

/// Mots convertis par appel de [`Scanout::write`].
const CHUNK: usize = 256;

/// La part de l'écran où le bureau est dessiné.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Area {
    /// Coin haut gauche sur l'écran.
    pub left: u32,
    pub top: u32,
    /// Taille : celle de l'image du bureau.
    pub width: u32,
    pub height: u32,
}

impl Area {
    /// La plus grande part, de `max` (largeur, hauteur) au plus, des `rows`
    /// premières lignes d'un écran large de `width` points, centrée.
    #[must_use]
    pub const fn centered(width: u32, rows: u32, max: (u32, u32)) -> Self {
        let w = if width < max.0 { width } else { max.0 };
        let h = if rows < max.1 { rows } else { max.1 };
        Self {
            left: (width - w) / 2,
            top: (rows - h) / 2,
            width: w,
            height: h,
        }
    }
}

/// Recopie la zone `rect` de `frame` au même endroit de l'écran, chaque
/// pixel converti au format de `geometry`. Ce qui dépasse de l'image ou
/// de l'écran n'est pas écrit.
pub fn present(frame: &Pixels<'_>, rect: Rect, geometry: &Geometry, out: &mut impl Scanout) {
    let all = Area {
        left: 0,
        top: 0,
        width: geometry.width(),
        height: geometry.height(),
    };
    present_in(frame, rect, geometry, &all, out);
}

/// Comme [`present`], l'image posée dans `area` : rien n'est écrit hors
/// de cette part de l'écran (le reste est à autre chose : un bandeau, un
/// fond).
pub fn present_in(
    frame: &Pixels<'_>,
    rect: Rect,
    geometry: &Geometry,
    area: &Area,
    out: &mut impl Scanout,
) {
    let size = (
        frame.width().min(area.width),
        frame.height().min(area.height),
    );
    copy(frame, rect, size, (area.left, area.top), geometry, out);
}

/// Pose `band` sur les dernières lignes de l'écran, à partir de la gauche.
/// Une bande plus haute que l'écran n'est pas posée.
pub fn present_band(band: &Pixels<'_>, geometry: &Geometry, out: &mut impl Scanout) {
    let Some(top) = geometry.height().checked_sub(band.height()) else {
        return;
    };
    let all = Rect::from_ltrb(0, 0, i32::MAX, i32::MAX);
    let size = (band.width(), band.height());
    copy(band, all, size, (0, top), geometry, out);
}

/// Couvre tout l'écran de la couleur `argb` (`0xAARRGGBB`).
pub fn fill(argb: u32, geometry: &Geometry, out: &mut impl Scanout) {
    let words = [geometry.format().encode(argb); CHUNK];
    let stride = (geometry.stride() / 4) as usize;
    let width = geometry.width() as usize;
    for y in 0..geometry.height() as usize {
        let mut x = 0;
        while x < width {
            let n = (width - x).min(CHUNK);
            out.write(y * stride + x, &words[..n]);
            x += n;
        }
    }
}

/// Recopie la zone `rect` de `frame`, bornée à ses `size` (largeur,
/// hauteur) premiers points, décalée de `at` (droite, bas) sur l'écran.
fn copy(
    frame: &Pixels<'_>,
    rect: Rect,
    size: (u32, u32),
    at: (u32, u32),
    geometry: &Geometry,
    out: &mut impl Scanout,
) {
    let width = size.0.min(geometry.width().saturating_sub(at.0));
    let height = size.1.min(geometry.height().saturating_sub(at.1));
    let clamp = |v: i32, max: u32| u32::try_from(v).unwrap_or(0).min(max);
    let (x0, x1) = (clamp(rect.x0(), width), clamp(rect.x1(), width));
    let (y0, y1) = (clamp(rect.y0(), height), clamp(rect.y1(), height));
    if x0 >= x1 {
        return;
    }
    let stride = (geometry.stride() / 4) as usize;
    let format = geometry.format();
    for y in y0..y1 {
        let Some(row) = frame.pixel_row(y) else {
            return;
        };
        let Some(row) = row.get(x0 as usize..x1 as usize) else {
            return;
        };
        let mut first = (at.1 + y) as usize * stride + (at.0 + x0) as usize;
        for part in row.chunks(CHUNK) {
            let mut words = [0u32; CHUNK];
            for (word, argb) in words.iter_mut().zip(part) {
                *word = format.encode(*argb);
            }
            out.write(first, &words[..part.len()]);
            first += part.len();
        }
    }
}

#[cfg(test)]
mod tests {
    extern crate alloc;
    use alloc::vec;
    use alloc::vec::Vec;

    use super::*;

    /// Écran simulé : refuse toute écriture hors du tampon.
    struct Fake(Vec<u32>);

    /// Mot jamais écrit par `present` (alpha non nul).
    const UNTOUCHED: u32 = 0xEEEE_EEEE;

    impl Scanout for Fake {
        fn write(&mut self, first: usize, words: &[u32]) {
            self.0[first..first + words.len()].copy_from_slice(words);
        }
    }

    /// Image `width × height` dont le pixel (x, y) vaut `0xFF00_0000 |
    /// y << 16 | x`.
    fn image(width: u32, height: u32) -> Vec<u32> {
        (0..height)
            .flat_map(|y| (0..width).map(move |x| 0xFF00_0000 | y << 16 | x))
            .collect()
    }

    fn screen(width: u32, height: u32, stride: u32, format: u32) -> (Geometry, Fake) {
        let bytes = u64::from(stride) * u64::from(height) * 4;
        let g = geometry(width, height, stride, format, bytes).unwrap();
        (g, Fake(vec![UNTOUCHED; (stride * height) as usize]))
    }

    #[test]
    fn only_the_zone_is_copied_at_the_same_place() {
        let px = image(4, 3);
        let frame = Pixels::new(&px, 4, 3, 4).unwrap();
        let (g, mut out) = screen(4, 3, 5, FORMAT_BGR);
        present(&frame, Rect::from_ltrb(1, 1, 3, 2), &g, &mut out);
        let mut expected = vec![UNTOUCHED; 15];
        expected[5 + 1] = 0x0001_0001;
        expected[5 + 2] = 0x0001_0002;
        assert_eq!(out.0, expected);
    }

    #[test]
    fn red_and_blue_are_swapped_for_an_rgb_screen() {
        let px = [0xFF11_2233];
        let frame = Pixels::new(&px, 1, 1, 1).unwrap();
        let (g, mut out) = screen(1, 1, 1, FORMAT_RGB);
        present(&frame, Rect::from_ltrb(0, 0, 1, 1), &g, &mut out);
        assert_eq!(out.0, [0x0033_2211]);
    }

    #[test]
    fn a_zone_larger_than_the_screen_is_clipped() {
        let px = image(4, 4);
        let frame = Pixels::new(&px, 4, 4, 4).unwrap();
        // Écran plus petit que l'image, pas plus large que l'écran.
        let (g, mut out) = screen(2, 2, 3, FORMAT_BGR);
        present(&frame, Rect::from_ltrb(-5, -5, 50, 50), &g, &mut out);
        assert_eq!(
            out.0,
            [0, 1, UNTOUCHED, 0x0001_0000, 0x0001_0001, UNTOUCHED]
        );
    }

    #[test]
    fn an_empty_or_outside_zone_writes_nothing() {
        let px = image(4, 4);
        let frame = Pixels::new(&px, 4, 4, 4).unwrap();
        let (g, mut out) = screen(4, 4, 4, FORMAT_BGR);
        present(&frame, Rect::from_ltrb(2, 2, 2, 4), &g, &mut out);
        present(&frame, Rect::from_ltrb(4, 0, 9, 4), &g, &mut out);
        present(&frame, Rect::from_ltrb(0, 7, 4, 9), &g, &mut out);
        assert!(out.0.iter().all(|w| *w == UNTOUCHED));
    }

    #[test]
    fn a_row_wider_than_a_chunk_is_whole_and_in_order() {
        let width = 2 * CHUNK as u32 + 44;
        let px = image(width, 2);
        let frame = Pixels::new(&px, width, 2, width as usize).unwrap();
        let (g, mut out) = screen(width, 2, width, FORMAT_BGR);
        present(&frame, Rect::from_ltrb(0, 0, width as i32, 2), &g, &mut out);
        let expected: Vec<u32> = px.iter().map(|p| p & 0x00FF_FFFF).collect();
        assert_eq!(out.0, expected);
    }

    #[test]
    fn a_fill_covers_the_visible_points_and_nothing_else() {
        // Plus large qu'un paquet, pas plus large que l'écran, écran RGB.
        let width = CHUNK as u32 + 7;
        let (g, mut out) = screen(width, 2, width + 3, FORMAT_RGB);
        fill(0xFF11_2233, &g, &mut out);
        for (i, word) in out.0.iter().enumerate() {
            let visible = i % (width as usize + 3) < width as usize;
            assert_eq!(*word, if visible { 0x0033_2211 } else { UNTOUCHED }, "{i}");
        }
    }

    #[test]
    fn rows_kept_for_a_band_are_never_written_by_the_desktop() {
        let px = image(3, 4);
        let frame = Pixels::new(&px, 3, 4, 3).unwrap();
        let (g, mut out) = screen(3, 4, 3, FORMAT_BGR);
        let area = Area::centered(3, 2, (9, 9));
        present_in(&frame, Rect::from_ltrb(0, 0, 3, 4), &g, &area, &mut out);
        assert!(out.0[..6].iter().all(|w| *w != UNTOUCHED));
        assert!(out.0[6..].iter().all(|w| *w == UNTOUCHED));
    }

    #[test]
    fn a_screen_too_large_keeps_the_desktop_centered_above_the_band() {
        assert_eq!(
            Area::centered(2880, 1772, (2560, 1600)),
            Area {
                left: 160,
                top: 86,
                width: 2560,
                height: 1600
            }
        );
        // Un écran qui tient n'est pas réduit.
        assert_eq!(
            Area::centered(800, 600, (2560, 1600)),
            Area {
                left: 0,
                top: 0,
                width: 800,
                height: 600
            }
        );
    }

    #[test]
    fn an_image_placed_in_an_area_writes_nothing_outside_it() {
        // Écran 6 × 5 (pas de 7), bureau de 2 × 2 au milieu des 4
        // premières lignes ; l'image est plus grande que sa part.
        let px = image(4, 4);
        let frame = Pixels::new(&px, 4, 4, 4).unwrap();
        let (g, mut out) = screen(6, 5, 7, FORMAT_BGR);
        let area = Area::centered(6, 4, (2, 2));
        assert_eq!((area.left, area.top), (2, 1));
        present_in(&frame, Rect::from_ltrb(-9, -9, 99, 99), &g, &area, &mut out);
        let mut expected = vec![UNTOUCHED; 35];
        expected[7 + 2] = 0;
        expected[7 + 3] = 1;
        expected[14 + 2] = 0x0001_0000;
        expected[14 + 3] = 0x0001_0001;
        assert_eq!(out.0, expected);
        // Une zone abîmée de l'image arrive décalée d'autant.
        let (g, mut out) = screen(6, 5, 7, FORMAT_BGR);
        present_in(&frame, Rect::from_ltrb(1, 1, 2, 2), &g, &area, &mut out);
        let mut expected = vec![UNTOUCHED; 35];
        expected[14 + 3] = 0x0001_0001;
        assert_eq!(out.0, expected);
    }

    #[test]
    fn a_band_lands_on_the_last_rows_in_the_screen_format() {
        let px = [0xFF11_2233; 6];
        let band = Pixels::new(&px, 3, 2, 3).unwrap();
        // Pas plus large que l'écran, écran RGB.
        let (g, mut out) = screen(3, 5, 4, FORMAT_RGB);
        present_band(&band, &g, &mut out);
        let mut expected = vec![UNTOUCHED; 20];
        for row in 3..5 {
            expected[row * 4..row * 4 + 3].fill(0x0033_2211);
        }
        assert_eq!(out.0, expected);
    }

    #[test]
    fn a_band_wider_or_taller_than_the_screen_stays_inside() {
        let px = [0xFF00_0001; 8 * 2];
        let wide = Pixels::new(&px, 8, 2, 8).unwrap();
        let (g, mut out) = screen(3, 3, 3, FORMAT_BGR);
        present_band(&wide, &g, &mut out);
        assert_eq!(out.0[..3], [UNTOUCHED; 3]);
        assert_eq!(out.0[3..], [1; 6]);
        let tall_px = [0xFF00_0002; 2 * 9];
        let tall = Pixels::new(&tall_px, 2, 9, 2).unwrap();
        let (g, mut out) = screen(2, 3, 2, FORMAT_BGR);
        present_band(&tall, &g, &mut out);
        assert!(out.0.iter().all(|w| *w == UNTOUCHED));
    }

    #[test]
    fn an_unknown_format_or_a_short_buffer_is_refused() {
        assert!(geometry(4, 4, 4, 2, 64).is_err());
        assert!(geometry(4, 4, 4, FORMAT_BGR, 63).is_err());
        assert!(geometry(4, 4, 3, FORMAT_BGR, 64).is_err());
        assert!(geometry(4, 4, 4, FORMAT_BGR, 64).is_ok());
    }
}
