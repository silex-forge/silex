//! Bandeau d'état du bureau : ce qui manque pour le piloter, dit à l'écran.
//!
//! Sur une machine réelle, le contrôleur PS/2 peut être absent ou muet, et
//! le pavé tactile d'un portable est souvent hors de portée (I2C). Le
//! bureau s'affiche quand même ; ce bandeau, posé sur les dernières lignes
//! de l'écran, dit pourquoi il ne répond pas ou comment s'en servir sans
//! souris.

extern crate alloc;

use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use jaspe_geom::{Fixed, Point};
use jaspe_raster::{Canvas, Color};
use jaspe_text::{Font, GlyphCache, Layout, Paragraph, Style};

/// Hauteur du bandeau, en lignes de l'écran.
pub const HEIGHT: u32 = 28;
/// Plus petit écran qui porte un bandeau : en dessous, rien n'est réservé.
pub const MIN_SCREEN_HEIGHT: u32 = 8 * HEIGHT;

/// Fond du bandeau (ambre) et couleur de son texte, `0xAARRGGBB`.
pub const BACKGROUND: u32 = 0xFFF2_C14E;
/// Couleur du texte.
pub const INK: u32 = 0xFF14_161A;

/// Marge à gauche et à droite du texte.
const PADDING: u32 = 12;
/// Corps du texte et hauteur de sa ligne.
const TEXT_PX: i32 = 14;
const LINE_PX: i32 = 20;
/// Mémoire des glyphes d'un rendu.
const GLYPH_BYTES: usize = 64 << 10;

/// Police de l'interface de Jaspe (la même que celle du bureau).
static FONT: &[u8] =
    include_bytes!("../../../freres/jaspe/assets/fonts/AtkinsonHyperlegibleNext[wght].ttf");

/// Dit pendant la mise en service des entrées, avant la première image.
pub const STARTING: &str = "Silex démarre : recherche du clavier et de la souris…";
/// Dit quand les entrées s'arrêtent après le démarrage.
pub const LOST: &str = "Clavier et souris perdus : le contrôleur PS/2 ne répond plus. Pour éteindre : bouton d'alimentation maintenu.";

/// Dit quand l'écran dépasse ce que le bureau sait couvrir : il n'en occupe
/// que `shown` (largeur, hauteur), au milieu.
#[must_use]
pub fn reduced(screen: (u32, u32), shown: (u32, u32)) -> String {
    format!(
        "Écran de {} × {} : le bureau n'en occupe que {} × {} pour l'instant.",
        screen.0, screen.1, shown.0, shown.1
    )
}

/// Ce que la mise en service des entrées a trouvé.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Inputs {
    /// Clavier et souris.
    Both,
    /// Clavier sans souris (cas d'un portable à pavé tactile I2C).
    KeyboardOnly,
    /// Souris sans clavier.
    MouseOnly,
    /// Un contrôleur, aucun périphérique.
    NoDevice,
    /// Pas de contrôleur, ou il ne répond pas.
    NoController,
}

impl Inputs {
    /// D'après ce qui répond derrière un contrôleur en service.
    #[must_use]
    pub const fn found(keyboard: bool, mouse: bool) -> Self {
        match (keyboard, mouse) {
            (true, true) => Self::Both,
            (true, false) => Self::KeyboardOnly,
            (false, true) => Self::MouseOnly,
            (false, false) => Self::NoDevice,
        }
    }

    /// Texte du bandeau ; `None` : rien ne manque, pas de bandeau.
    #[must_use]
    pub const fn notice(self) -> Option<&'static str> {
        match self {
            Self::Both => None,
            Self::KeyboardOnly => Some(
                "Pas de souris PS/2 (pavé tactile non géré) : touche Silex pour le lanceur, Alt-Tab pour les fenêtres.",
            ),
            Self::MouseOnly => Some("Pas de clavier PS/2 : souris seulement."),
            Self::NoDevice => Some(
                "Ni clavier ni souris PS/2 : le bureau ne peut pas être piloté. Pour éteindre : bouton d'alimentation maintenu.",
            ),
            Self::NoController => Some(
                "Aucun contrôleur PS/2 ne répond : ni clavier ni souris. Pour éteindre : bouton d'alimentation maintenu.",
            ),
        }
    }
}

/// Lignes de l'écran laissées au bureau quand un bandeau est posé sur un
/// écran de `height` lignes.
#[must_use]
pub const fn rows_above(height: u32) -> u32 {
    if height < MIN_SCREEN_HEIGHT {
        height
    } else {
        height - HEIGHT
    }
}

/// Image du bandeau : `width × HEIGHT` points `0xAARRGGBB`, `text` sur une
/// ligne, élidé s'il est trop long. `None` si la largeur est nulle ou hors
/// de ce qu'un canevas porte.
#[must_use]
pub fn render(width: u32, text: &str) -> Option<Vec<u32>> {
    if width == 0 {
        return None;
    }
    let len = (width as usize).checked_mul(HEIGHT as usize)?;
    let mut px = vec![BACKGROUND; len];
    let mut canvas = Canvas::new(&mut px, width, HEIGHT, width as usize).ok()?;
    // Sans police lisible, le bandeau reste une bande de couleur.
    if let Ok(font) = Font::parse(FONT) {
        let fonts = [font.with_weight(600)];
        let room = i32::try_from(width.saturating_sub(2 * PADDING)).unwrap_or(0);
        let layout = Layout {
            max_width: Some(Fixed::from_int(room)),
            max_lines: Some(1),
            ..Layout::new(LINE_PX)
        };
        let paragraph = Paragraph::new(&fonts, text.as_bytes(), &Style::new(TEXT_PX), &layout);
        let origin = Point::new(PADDING.cast_signed(), (HEIGHT.cast_signed() - LINE_PX) / 2);
        let ink = Color::from_argb(INK);
        let _ = paragraph.draw(
            &fonts,
            &mut GlyphCache::new(GLYPH_BYTES),
            0,
            &mut canvas,
            origin,
            ink,
            ink,
        );
    }
    Some(px)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Colonnes extrêmes des points qui ne sont pas du fond.
    fn ink_columns(px: &[u32], width: u32) -> Option<(u32, u32)> {
        let columns = px
            .iter()
            .enumerate()
            .filter(|(_, p)| **p != BACKGROUND)
            .map(|(i, _)| i as u32 % width);
        columns.fold(None, |range, x| match range {
            None => Some((x, x)),
            Some((a, b)) => Some((a.min(x), b.max(x))),
        })
    }

    #[test]
    fn nothing_is_said_when_keyboard_and_mouse_answer() {
        assert_eq!(Inputs::found(true, true), Inputs::Both);
        assert_eq!(Inputs::Both.notice(), None);
    }

    #[test]
    fn each_missing_input_has_its_own_words() {
        let cases = [
            (Inputs::found(true, false), "souris"),
            (Inputs::found(false, true), "clavier"),
            (Inputs::found(false, false), "Ni clavier ni souris"),
            (Inputs::NoController, "contrôleur"),
        ];
        let mut seen = Vec::new();
        for (inputs, word) in cases {
            let text = inputs.notice().expect("un bandeau");
            assert!(text.contains(word), "{text}");
            assert!(!seen.contains(&text));
            seen.push(text);
        }
        // Sans souris, le bandeau dit comment faire au clavier.
        let keyboard_only = Inputs::KeyboardOnly.notice().unwrap();
        assert!(keyboard_only.contains("touche Silex") && keyboard_only.contains("Alt-Tab"));
        // Sans clavier, il dit comment sortir.
        for inputs in [Inputs::NoDevice, Inputs::NoController] {
            assert!(inputs.notice().unwrap().contains("bouton d'alimentation"));
        }
        assert!(LOST.contains("bouton d'alimentation"));
    }

    #[test]
    fn the_band_takes_the_last_rows_of_a_screen_that_can_spare_them() {
        assert_eq!(rows_above(600), 600 - HEIGHT);
        assert_eq!(rows_above(MIN_SCREEN_HEIGHT), MIN_SCREEN_HEIGHT - HEIGHT);
        assert_eq!(rows_above(MIN_SCREEN_HEIGHT - 1), MIN_SCREEN_HEIGHT - 1);
        assert_eq!(rows_above(0), 0);
    }

    #[test]
    fn the_text_is_drawn_inside_the_margins_on_the_background() {
        let px = render(800, STARTING).unwrap();
        assert_eq!(px.len(), 800 * HEIGHT as usize);
        assert_eq!(px[0], BACKGROUND);
        assert!(px.contains(&INK), "aucun point à la couleur du texte");
        let (first, last) = ink_columns(&px, 800).unwrap();
        assert!(first >= PADDING && last < 800 - PADDING, "{first}..{last}");
        // Première et dernière lignes : du fond seulement.
        assert!(px[..800].iter().all(|p| *p == BACKGROUND));
        assert!(px[px.len() - 800..].iter().all(|p| *p == BACKGROUND));
    }

    #[test]
    fn every_notice_fits_an_800_point_screen_without_being_cut() {
        let texts = [
            Some(STARTING),
            Some(LOST),
            Inputs::KeyboardOnly.notice(),
            Inputs::MouseOnly.notice(),
            Inputs::NoDevice.notice(),
            Inputs::NoController.notice(),
        ];
        for text in texts.into_iter().flatten() {
            let wide = render(4000, text).unwrap();
            let (_, last) = ink_columns(&wide, 4000).unwrap();
            assert!(last < 800 - PADDING, "{text} : jusqu'à la colonne {last}");
        }
    }

    #[test]
    fn a_reduced_desktop_names_both_sizes() {
        let text = reduced((2880, 1800), (2560, 1600));
        assert!(
            text.contains("2880 × 1800") && text.contains("2560 × 1600"),
            "{text}"
        );
        let wide = render(4000, &text).unwrap();
        let (_, last) = ink_columns(&wide, 4000).unwrap();
        assert!(last < 800 - PADDING);
    }

    #[test]
    fn a_text_too_long_is_cut_inside_the_margins() {
        let px = render(200, LOST).unwrap();
        let (first, last) = ink_columns(&px, 200).unwrap();
        assert!(first >= PADDING && last < 200 - PADDING, "{first}..{last}");
    }

    #[test]
    fn a_screen_without_width_has_no_band() {
        assert_eq!(render(0, STARTING), None);
    }
}
