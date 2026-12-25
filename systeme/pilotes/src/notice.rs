//! Bandeau d'état du bureau : ce qui manque pour le piloter, dit à l'écran.
//!
//! Sur une machine réelle, le contrôleur PS/2 peut être absent ou muet :
//! son pilote est alors abandonné. Le bureau s'affiche quand même ; ce
//! bandeau, posé sur les dernières lignes de l'écran, dit pourquoi il ne
//! répond pas.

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

/// Dit dès que l'écran est projeté, avant la première image.
pub const STARTING: &str = "Silex démarre : recherche du clavier et de la souris…";
/// Dit quand le pilote des entrées ne répond pas (abandonné par son
/// Dit qu'aucun pilote n'a trouvé ni clavier ni souris.
pub const NO_INPUT: &str =
    "Ni clavier ni souris reconnus (PS/2, USB). Pour éteindre : bouton d'alimentation maintenu.";
/// Dit que la machine ne s'est pas éteinte à la demande.
pub const NO_POWER_OFF: &str =
    "Cette machine ne s'éteint pas à la demande : maintenir le bouton d'alimentation.";
/// Dit qu'un réseau retenu se montre moins protégé qu'il ne l'était : le
/// rejoindre serait un déclassement, refusé.
pub const WEAKER_NETWORK: &str = "Réseau refusé : il était mieux protégé quand il a été retenu. Pour le rejoindre, oubliez-le d'abord.";
/// Dit au déverrouillage qu'un réseau du même nom qu'un réseau retenu,
/// mais moins protégé, avait été rejoint : il est coupé et oublié.
pub const TWIN_NETWORK: &str = "Réseau coupé : un réseau retenu porte ce nom, mais protégé. Un faux point d'accès est possible.";
/// Dit que la carte n'a pas confirmé la coupure d'un tel réseau : plus rien
/// ne passe par elle en attendant.
pub const UNCUT_NETWORK: &str =
    "Coupure non confirmée d'un faux réseau possible : le Wi-Fi reste fermé en attendant.";
/// Dit que les réseaux retenus ne sont pas encore connus : aucun jumeau ne
/// peut être reconnu, et un réseau ouvert rejoint n'est pas retenu.
pub const UNKNOWN_NETWORKS: &str =
    "Volume verrouillé : réseaux retenus encore inconnus, un réseau ouvert ne sera pas retenu.";
/// Clés changées, l'ancienne table restée sur le disque.
pub const OLD_KEY_LEFT: &str = "C'est fait, mais l'ancienne clé n'a pas pu être effacée. Redémarrez : fichiers en lecture seule d'ici là.";
/// Changement de phrase que le disque n'a pas confirmé.
pub const PHRASE_UNSETTLED: &str = "Disque sans confirmation : gardez les deux phrases. Redémarrez, essayez la nouvelle d'abord, puis recommencez.";
/// Clé de secours neuve que le disque n'a pas confirmée.
pub const RECOVERY_UNSETTLED: &str = "Disque sans confirmation : notez cette clé, mais gardez aussi l'ancienne. Redémarrez, puis recommencez.";
/// Changement de phrase dont la réponse s'est perdue.
pub const PHRASE_UNKNOWN: &str = "Réponse perdue : la phrase a peut-être changé. Gardez les deux, redémarrez, essayez la nouvelle d'abord.";
/// Clé de secours neuve dont la réponse s'est perdue.
pub const RECOVERY_UNKNOWN: &str = "Réponse perdue : l'ancienne clé ne vaut peut-être plus. Redémarrez, ouvrez par la phrase, redemandez une clé.";
/// Opération de clés refusée par le disque.
pub const KEYS_NOT_CHANGED: &str = "Rien n'a changé, le disque a refusé : l'ancien secret vaut toujours. Fichiers en lecture seule, redémarrez.";
/// Ce que l'explorateur dit du volume de la partition d'essai.
pub const PARTITION_VOLUME: &str =
    "Partition d'essai « silex-essai » : les fichiers restent après l'arrêt.";
/// Dit quand un clavier ou une souris revient après un bandeau [`NO_INPUT`].
pub const BACK: &str = "Clavier ou souris de nouveau en service.";

/// Dit quand l'écran dépasse ce que le bureau sait couvrir : il n'en occupe
/// que `shown` (largeur, hauteur), au milieu.
#[must_use]
pub fn reduced(screen: (u32, u32), shown: (u32, u32)) -> String {
    format!(
        "Écran de {} × {} : le bureau n'en occupe que {} × {} pour l'instant.",
        screen.0, screen.1, shown.0, shown.1
    )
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
    fn a_silent_driver_is_named_with_the_way_out() {
        assert!(NO_INPUT.contains("clavier") && NO_INPUT.contains("bouton d'alimentation"));
        assert!(BACK.contains("de nouveau"));
        assert_ne!(NO_INPUT, BACK);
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
            STARTING,
            NO_INPUT,
            BACK,
            NO_POWER_OFF,
            WEAKER_NETWORK,
            TWIN_NETWORK,
            UNCUT_NETWORK,
            UNKNOWN_NETWORKS,
            OLD_KEY_LEFT,
            PHRASE_UNSETTLED,
            RECOVERY_UNSETTLED,
            PHRASE_UNKNOWN,
            RECOVERY_UNKNOWN,
            KEYS_NOT_CHANGED,
        ];
        for text in texts {
            let wide = render(4000, text).unwrap();
            let (_, last) = ink_columns(&wide, 4000).unwrap();
            assert!(last < 800 - PADDING, "{text} : jusqu'à la colonne {last}");
        }
    }

    /// Le bandeau d'un volume refusé ou verrouillé tient sur 800 points,
    /// pour la plus longue des raisons.
    #[test]
    fn every_volume_band_fits_an_800_point_screen() {
        use crate::files::VolumeCase;
        // Fermé, le volume n'a pas de bandeau : le dialogue de Jaspe le dit.
        assert_eq!(VolumeCase::Locked.band(), None);
        for case in [
            VolumeCase::Refused("disque sans écriture durable"),
            VolumeCase::Refused("volume abîmé, jamais reformaté"),
            VolumeCase::Refused("elle porte un autre système"),
        ] {
            let text = case.band().unwrap();
            let wide = render(4000, &text).unwrap();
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
        let px = render(200, NO_INPUT).unwrap();
        let (first, last) = ink_columns(&px, 200).unwrap();
        assert!(first >= PADDING && last < 200 - PADDING, "{first}..{last}");
    }

    #[test]
    fn a_screen_without_width_has_no_band() {
        assert_eq!(render(0, STARTING), None);
    }
}
