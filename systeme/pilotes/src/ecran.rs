//! L'écran d'un bureau précédent, effacé dès que la carte est prise.
//!
//! Le pilote prête la même mémoire à qui prend l'écran. Une mémoire déjà
//! noire ne dit rien de ce qui est **montré** : la carte affiche peut-être
//! encore l'image du moteur de rendu, ou une copie d'avant. Le noir est donc
//! toujours présenté, et le curseur caché ; tant que le pilote ne l'a pas
//! confirmé, l'écran n'est pas tenu.

use quartz_fb::RawRect;
use quartz_wire::gpu::{self, Error, Link};

/// Met `image` au noir, la montre tout entière (`size` : largeur et hauteur)
/// et cache le curseur, si la carte en a un.
///
/// # Errors
/// Ce que le pilote a refusé : rien n'est alors tenu pour effacé.
pub fn blank<L: Link>(
    link: &mut L,
    image: &mut [u32],
    size: (u32, u32),
    cursor: bool,
) -> Result<(), Error<L::Error>> {
    image.fill(0);
    let side = |n: u32| i32::try_from(n).unwrap_or(i32::MAX);
    let all = RawRect {
        x0: 0,
        y0: 0,
        x1: side(size.0),
        y1: side(size.1),
    };
    gpu::present(link, &[all])?;
    if cursor {
        gpu::cursor_hide(link)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec::Vec;
    use quartz_wire::Words;
    use quartz_wire::gpu::{Granted, OP_CURSOR_HIDE, OP_PRESENT, STATUS_STALE};

    /// Un pilote qui répond oui, sauf à l'opération `refused`.
    #[derive(Default)]
    struct Driver {
        refused: Option<u64>,
        asked: Vec<u64>,
    }

    impl Link for Driver {
        type Error = ();
        fn call_for_handle(
            &mut self,
            _: u32,
            words: Words,
        ) -> Result<(Words, Option<Granted>), ()> {
            let op = words[0] & 0xFF;
            self.asked.push(op);
            let status = if self.refused == Some(op) {
                STATUS_STALE
            } else {
                0
            };
            Ok(([status, 0, 0, 0], None))
        }
        fn discard(&mut self, _: u64) {}
    }

    #[test]
    fn a_black_memory_is_shown_all_the_same() {
        for mut image in [[0_u32; 4], [7; 4]] {
            let mut driver = Driver::default();
            assert_eq!(blank(&mut driver, &mut image, (2, 2), true), Ok(()));
            assert_eq!(image, [0; 4]);
            assert_eq!(driver.asked, [OP_PRESENT, OP_CURSOR_HIDE]);
        }
    }

    #[test]
    fn a_refusal_is_never_an_erased_screen() {
        for refused in [OP_PRESENT, OP_CURSOR_HIDE] {
            let mut driver = Driver {
                refused: Some(refused),
                asked: Vec::new(),
            };
            let done = blank(&mut driver, &mut [7; 4], (2, 2), true);
            assert_eq!(done, Err(Error::Refused(STATUS_STALE)));
        }
    }

    #[test]
    fn a_card_without_a_cursor_is_not_asked_to_hide_it() {
        let mut driver = Driver::default();
        assert_eq!(blank(&mut driver, &mut [7; 4], (2, 2), false), Ok(()));
        assert_eq!(driver.asked, [OP_PRESENT]);
    }
}
