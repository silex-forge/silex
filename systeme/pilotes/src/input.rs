//! Événements du pilote PS/2 de Quartz traduits pour le bureau de Jaspe
//! (`docs/interface-bureau.md` de Jaspe, 2.2).

use jaspe_desktop::DeviceEvent;
use jaspe_ui::Button;
use quartz_ps2::driver::Event;
use quartz_ps2::keyboard::Transition;

/// Traducteur : garde les boutons tenus, pour n'annoncer que ceux qui
/// changent.
#[derive(Debug, Clone, Default)]
pub struct Translator {
    /// Boutons tenus au dernier paquet : principal, secondaire, milieu.
    held: [bool; 3],
}

/// Boutons du bureau, dans l'ordre de [`Translator::held`].
const BUTTONS: [Button; 3] = [Button::Primary, Button::Secondary, Button::Middle];

impl Translator {
    /// Aucun bouton tenu.
    #[must_use]
    pub const fn new() -> Self {
        Self { held: [false; 3] }
    }

    /// Donne à `sink` les événements du bureau que forme `event`.
    ///
    /// Une touche répétée par le clavier est un nouvel appui. Un paquet de
    /// souris donne, dans l'ordre : le déplacement s'il n'est pas nul (le
    /// sens vertical du protocole est retourné : l'écran compte vers le
    /// bas), un événement par bouton qui a changé, puis la molette. Les
    /// boutons 4 et 5 ne sont pas transmis.
    pub fn translate(&mut self, event: Event, sink: &mut impl FnMut(DeviceEvent)) {
        match event {
            Event::Key(key) => sink(DeviceEvent::Key {
                usage: key.key.usage(),
                pressed: key.transition != Transition::Released,
            }),
            Event::KeyboardLost => sink(DeviceEvent::KeyboardLost),
            Event::Mouse(motion) => {
                if motion.dx != 0 || motion.dy != 0 {
                    sink(DeviceEvent::Motion {
                        dx: i32::from(motion.dx),
                        dy: -i32::from(motion.dy),
                    });
                }
                let now = [
                    motion.buttons.left(),
                    motion.buttons.right(),
                    motion.buttons.middle(),
                ];
                for (i, button) in BUTTONS.into_iter().enumerate() {
                    if now[i] != self.held[i] {
                        self.held[i] = now[i];
                        sink(DeviceEvent::Button {
                            button,
                            pressed: now[i],
                        });
                    }
                }
                if motion.wheel != 0 {
                    sink(DeviceEvent::Wheel {
                        dx: 0,
                        dy: i32::from(motion.wheel),
                    });
                }
            }
        }
    }

    /// Les entrées sont perdues : annonce le clavier perdu et relâche
    /// chaque bouton tenu, pour que rien ne reste enfoncé dans le bureau.
    pub fn lost(&mut self, sink: &mut impl FnMut(DeviceEvent)) {
        sink(DeviceEvent::KeyboardLost);
        for (i, button) in BUTTONS.into_iter().enumerate() {
            if core::mem::take(&mut self.held[i]) {
                sink(DeviceEvent::Button {
                    button,
                    pressed: false,
                });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    extern crate alloc;
    use alloc::vec::Vec;

    use quartz_ps2::Key;
    use quartz_ps2::keyboard::{KeyEvent, Locks, Modifiers};
    use quartz_ps2::mouse::{Decoder, Motion, Protocol};

    use super::*;

    fn key(usage: u8, transition: Transition) -> Event {
        Event::Key(KeyEvent {
            key: Key::from_usage(usage),
            transition,
            modifiers: Modifiers::default(),
            locks: Locks::default(),
        })
    }

    /// Paquet décodé par Quartz à partir des octets du protocole.
    fn packet(protocol: Protocol, bytes: &[u8]) -> Motion {
        let mut decoder = Decoder::new(protocol);
        let mut motion = None;
        for b in bytes {
            motion = decoder.feed(*b);
        }
        motion.expect("paquet complet")
    }

    fn all(t: &mut Translator, event: Event) -> Vec<DeviceEvent> {
        let mut out = Vec::new();
        t.translate(event, &mut |e| out.push(e));
        out
    }

    #[test]
    fn a_key_keeps_its_usage_and_a_repeat_is_a_press() {
        let mut t = Translator::new();
        for (transition, pressed) in [
            (Transition::Pressed, true),
            (Transition::Repeated, true),
            (Transition::Released, false),
        ] {
            assert_eq!(
                all(&mut t, key(0xE3, transition)),
                [DeviceEvent::Key {
                    usage: 0xE3,
                    pressed
                }]
            );
        }
    }

    #[test]
    fn a_lost_keyboard_is_announced() {
        let mut t = Translator::new();
        assert_eq!(
            all(&mut t, Event::KeyboardLost),
            [DeviceEvent::KeyboardLost]
        );
    }

    #[test]
    fn motion_goes_down_the_screen_when_the_mouse_goes_down() {
        let mut t = Translator::new();
        // 5 vers la droite, 3 vers le haut (sens du protocole).
        let up = packet(Protocol::Standard, &[0x08, 5, 3]);
        assert_eq!((up.dx, up.dy), (5, 3));
        assert_eq!(
            all(&mut t, Event::Mouse(up)),
            [DeviceEvent::Motion { dx: 5, dy: -3 }]
        );
    }

    #[test]
    fn a_still_packet_without_change_says_nothing() {
        let mut t = Translator::new();
        let still = packet(Protocol::Standard, &[0x08, 0, 0]);
        assert_eq!(all(&mut t, Event::Mouse(still)), []);
    }

    #[test]
    fn a_button_is_announced_once_per_change() {
        let mut t = Translator::new();
        let held = packet(Protocol::Standard, &[0x09, 0, 0]);
        let free = packet(Protocol::Standard, &[0x08, 0, 0]);
        let press = DeviceEvent::Button {
            button: Button::Primary,
            pressed: true,
        };
        let release = DeviceEvent::Button {
            button: Button::Primary,
            pressed: false,
        };
        assert_eq!(all(&mut t, Event::Mouse(held)), [press]);
        assert_eq!(all(&mut t, Event::Mouse(held)), []);
        assert_eq!(all(&mut t, Event::Mouse(free)), [release]);
        assert_eq!(all(&mut t, Event::Mouse(free)), []);
    }

    #[test]
    fn lost_inputs_release_the_keyboard_and_every_held_button_once() {
        let mut t = Translator::new();
        let held = packet(Protocol::Standard, &[0x0B, 0, 0]);
        assert_eq!(all(&mut t, Event::Mouse(held)).len(), 2);
        let mut out = Vec::new();
        t.lost(&mut |e| out.push(e));
        let release = |button| DeviceEvent::Button {
            button,
            pressed: false,
        };
        assert_eq!(
            out,
            [
                DeviceEvent::KeyboardLost,
                release(Button::Primary),
                release(Button::Secondary),
            ]
        );
        out.clear();
        t.lost(&mut |e| out.push(e));
        assert_eq!(out, [DeviceEvent::KeyboardLost]);
    }

    #[test]
    fn motion_comes_first_then_buttons_in_order_then_the_wheel() {
        let mut t = Translator::new();
        // Trois boutons, 1 à droite, 1 vers le haut, un cran de molette.
        let m = packet(Protocol::Wheel, &[0x0F, 1, 1, 1]);
        assert_ne!(m.wheel, 0);
        let button = |button| DeviceEvent::Button {
            button,
            pressed: true,
        };
        assert_eq!(
            all(&mut t, Event::Mouse(m)),
            [
                DeviceEvent::Motion { dx: 1, dy: -1 },
                button(Button::Primary),
                button(Button::Secondary),
                button(Button::Middle),
                DeviceEvent::Wheel {
                    dx: 0,
                    dy: i32::from(m.wheel)
                },
            ]
        );
    }
}
