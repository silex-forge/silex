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

/// Recopie la zone `rect` de `frame` au même endroit de l'écran, chaque
/// pixel converti au format de `geometry`. Ce qui dépasse de l'image ou
/// de l'écran n'est pas écrit.
pub fn present(frame: &Pixels<'_>, rect: Rect, geometry: &Geometry, out: &mut impl Scanout) {
    let width = frame.width().min(geometry.width());
    let height = frame.height().min(geometry.height());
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
        let mut first = y as usize * stride + x0 as usize;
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
    fn an_unknown_format_or_a_short_buffer_is_refused() {
        assert!(geometry(4, 4, 4, 2, 64).is_err());
        assert!(geometry(4, 4, 4, FORMAT_BGR, 63).is_err());
        assert!(geometry(4, 4, 3, FORMAT_BGR, 64).is_err());
        assert!(geometry(4, 4, 4, FORMAT_BGR, 64).is_ok());
    }
}
