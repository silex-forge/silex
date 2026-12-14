//! Événements du pilote d'entrées de Quartz (`quartz_wire::input`, le
//! protocole que sert `quartz-ps2d`) traduits pour le bureau de Jaspe
//! (`docs/interface-bureau.md` de Jaspe, 2.2).

use jaspe_desktop::{Device, DeviceEvent};
use jaspe_ui::Button;
use quartz_hid::Transition;
use quartz_wire::input::Event;

/// Traducteur : garde les boutons tenus, pour n'annoncer que ceux qui
/// changent.
#[derive(Debug, Clone, Default)]
pub struct Translator {
    /// Boutons tenus au dernier paquet : principal, secondaire, milieu.
    held: [bool; 3],
}

/// Boutons du bureau, dans l'ordre de [`Translator::held`] et des bits du
/// protocole (0 gauche, 1 droit, 2 milieu).
const BUTTONS: [Button; 3] = [Button::Primary, Button::Secondary, Button::Middle];

impl Translator {
    /// Aucun bouton tenu.
    #[must_use]
    pub const fn new() -> Self {
        Self { held: [false; 3] }
    }

    /// Donne à `sink` les événements du bureau que forme `event`.
    ///
    /// Une touche répétée par le clavier est un nouvel appui. Un paquet du
    /// pointeur donne, dans l'ordre : le déplacement s'il n'est pas nul (le
    /// sens vertical du protocole est retourné : l'écran compte vers le
    /// bas), un événement par bouton qui a changé, puis la molette. Les
    /// boutons 4 et 5 ne sont pas transmis. « Perdu » relâche tout
    /// ([`Translator::lost`]). Ce que le pilote a trouvé est annoncé
    /// périphérique par périphérique, clavier d'abord.
    pub fn translate(&mut self, event: Event, sink: &mut impl FnMut(DeviceEvent)) {
        match event {
            Event::Key { usage, transition } => sink(DeviceEvent::Key {
                usage,
                pressed: transition != Transition::Released,
            }),
            Event::Lost => self.lost(sink),
            Event::Present(found) => {
                for (device, present) in [
                    (Device::Keyboard, found.keyboard),
                    (Device::Pointer, found.pointer),
                ] {
                    sink(DeviceEvent::Presence { device, present });
                }
            }
            Event::Pointer {
                dx,
                dy,
                wheel,
                buttons,
            } => {
                if dx != 0 || dy != 0 {
                    sink(DeviceEvent::Motion {
                        dx: i32::from(dx),
                        dy: -i32::from(dy),
                    });
                }
                for (i, button) in BUTTONS.into_iter().enumerate() {
                    let now = buttons & (1 << i) != 0;
                    if now != self.held[i] {
                        self.held[i] = now;
                        sink(DeviceEvent::Button {
                            button,
                            pressed: now,
                        });
                    }
                }
                if wheel != 0 {
                    sink(DeviceEvent::Wheel {
                        dx: 0,
                        dy: i32::from(wheel),
                    });
                }
            }
        }
    }

    /// L'état des entrées est perdu : annonce le clavier perdu et relâche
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

    use super::*;

    fn key(usage: u8, transition: Transition) -> Event {
        Event::Key { usage, transition }
    }

    /// Paquet du pointeur tel que le protocole le porte, passé par son mot
    /// (ce que le client reçoit vraiment).
    fn packet(buttons: u8, dx: i16, dy: i16, wheel: i8) -> Event {
        let event = Event::Pointer {
            dx,
            dy,
            wheel,
            buttons,
        };
        Event::decode(event.encode()).expect("événement du protocole")
    }

    fn all(t: &mut Translator, event: Event) -> Vec<DeviceEvent> {
        let mut out = Vec::new();
        t.translate(event, &mut |e| out.push(e));
        out
    }

    fn button(button: Button, pressed: bool) -> DeviceEvent {
        DeviceEvent::Button { button, pressed }
    }

    #[test]
    fn what_the_driver_found_is_announced_device_by_device() {
        use quartz_wire::input::Presence;
        let mut t = Translator::new();
        let found = Presence {
            keyboard: true,
            pointer: false,
        };
        // Passé par son mot, comme le client le reçoit.
        let event = Event::decode(Event::Present(found).encode()).expect("événement du protocole");
        assert_eq!(
            all(&mut t, event),
            [
                DeviceEvent::Presence {
                    device: Device::Keyboard,
                    present: true
                },
                DeviceEvent::Presence {
                    device: Device::Pointer,
                    present: false
                },
            ]
        );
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
    fn motion_goes_down_the_screen_when_the_mouse_goes_down() {
        let mut t = Translator::new();
        // 5 vers la droite, 3 vers le haut (sens du protocole).
        assert_eq!(
            all(&mut t, packet(0, 5, 3, 0)),
            [DeviceEvent::Motion { dx: 5, dy: -3 }]
        );
        assert_eq!(
            all(&mut t, packet(0, -300, -200, 0)),
            [DeviceEvent::Motion { dx: -300, dy: 200 }]
        );
    }

    #[test]
    fn a_still_packet_without_change_says_nothing() {
        let mut t = Translator::new();
        assert_eq!(all(&mut t, packet(0, 0, 0, 0)), []);
    }

    #[test]
    fn a_button_is_announced_once_per_change() {
        let mut t = Translator::new();
        assert_eq!(
            all(&mut t, packet(1, 0, 0, 0)),
            [button(Button::Primary, true)]
        );
        assert_eq!(all(&mut t, packet(1, 0, 0, 0)), []);
        assert_eq!(
            all(&mut t, packet(0, 0, 0, 0)),
            [button(Button::Primary, false)]
        );
        assert_eq!(all(&mut t, packet(0, 0, 0, 0)), []);
    }

    #[test]
    fn motion_comes_first_then_buttons_in_order_then_the_wheel() {
        let mut t = Translator::new();
        // Les cinq boutons tenus : les deux derniers ne sont pas transmis.
        assert_eq!(
            all(&mut t, packet(0x1F, 1, 1, 1)),
            [
                DeviceEvent::Motion { dx: 1, dy: -1 },
                button(Button::Primary, true),
                button(Button::Secondary, true),
                button(Button::Middle, true),
                DeviceEvent::Wheel { dx: 0, dy: 1 },
            ]
        );
    }

    #[test]
    fn a_lost_state_releases_the_keyboard_and_every_held_button_once() {
        let mut t = Translator::new();
        assert_eq!(all(&mut t, packet(0b011, 0, 0, 0)).len(), 2);
        assert_eq!(
            all(&mut t, Event::Lost),
            [
                DeviceEvent::KeyboardLost,
                button(Button::Primary, false),
                button(Button::Secondary, false),
            ]
        );
        assert_eq!(all(&mut t, Event::Lost), [DeviceEvent::KeyboardLost]);
        // Après la perte, un bouton encore tenu est de nouveau annoncé.
        assert_eq!(
            all(&mut t, packet(1, 0, 0, 0)),
            [button(Button::Primary, true)]
        );
    }
}
