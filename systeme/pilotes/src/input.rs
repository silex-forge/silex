//! Événements du pilote d'entrées de Quartz (`quartz_wire::input`, le
//! protocole que sert `quartz-ps2d`) traduits pour le bureau de Jaspe
//! (`docs/interface-bureau.md` de Jaspe, 2.2).

use jaspe_desktop::{Device, DeviceEvent};
use jaspe_ui::Button;
use quartz_hid::Transition;
use quartz_wire::input::{Event, Presence};

/// Traducteur : garde les boutons tenus, pour n'annoncer que ceux qui
/// changent.
#[derive(Debug, Clone, Default)]
pub struct Translator {
    /// Boutons tenus au dernier paquet : principal, secondaire, milieu.
    held: [bool; 3],
}

/// Ce que `N` pilotes d'entrées disent avoir trouvé, combiné : un clavier
/// est présent dès qu'un pilote en a un, de même pour le pointeur. Un
/// pilote qui n'a rien dit, ou qui ne répond plus, ne compte pas.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Found<const N: usize> {
    /// Dernière annonce de chaque pilote.
    said: [Option<Presence>; N],
    /// Dernier ensemble rendu par [`Found::set`].
    all: Option<Presence>,
}

impl<const N: usize> Default for Found<N> {
    fn default() -> Self {
        Self::new()
    }
}

impl<const N: usize> Found<N> {
    /// Aucun pilote n'a rien dit.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            said: [None; N],
            all: None,
        }
    }

    /// L'ensemble : ce qu'au moins un pilote a.
    #[must_use]
    pub fn all(&self) -> Presence {
        let any = |has: fn(&Presence) -> bool| self.said.iter().flatten().any(has);
        Presence {
            keyboard: any(|p| p.keyboard),
            pointer: any(|p| p.pointer),
        }
    }

    /// Note ce que dit le pilote `source` (`None` : il ne répond plus) et
    /// rend l'ensemble s'il a changé depuis le dernier rendu. Un rang hors
    /// de `N` est ignoré.
    pub fn set(&mut self, source: usize, said: Option<Presence>) -> Option<Presence> {
        *self.said.get_mut(source)? = said;
        let all = self.all();
        if self.all == Some(all) {
            return None;
        }
        self.all = Some(all);
        Some(all)
    }

    /// Les événements du bureau qui annoncent l'ensemble `all` : clavier,
    /// puis pointeur.
    #[must_use]
    pub const fn events(all: Presence) -> [DeviceEvent; 2] {
        [
            DeviceEvent::Presence {
                device: Device::Keyboard,
                present: all.keyboard,
            },
            DeviceEvent::Presence {
                device: Device::Pointer,
                present: all.pointer,
            },
        ]
    }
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
    /// Ce qu'un clavier répète de lui-même (PS/2) n'est pas transmis : le bureau
    /// lit tous les claviers ensemble et répète la touche tenue de chacun ; un
    /// seul qui le ferait à sa place l'en empêcherait pour les autres.
    ///
    /// Un paquet du pointeur donne, dans l'ordre : le déplacement s'il n'est pas nul (le
    /// sens vertical du protocole est retourné : l'écran compte vers le
    /// bas), un événement par bouton qui a changé, puis la molette. Les
    /// boutons 4 et 5 ne sont pas transmis. « Perdu » relâche tout
    /// ([`Translator::lost`]). Ce que le pilote a trouvé ne passe pas par
    /// ici : [`Found`] le combine entre pilotes.
    pub fn translate(&mut self, event: Event, sink: &mut impl FnMut(DeviceEvent)) {
        match event {
            Event::Key { usage, transition } => match transition {
                Transition::Pressed => sink(DeviceEvent::Key {
                    usage,
                    pressed: true,
                }),
                Transition::Released => sink(DeviceEvent::Key {
                    usage,
                    pressed: false,
                }),
                Transition::Repeated => {}
            },
            Event::Lost => self.lost(sink),
            // Ce que le pilote a trouvé se combine entre pilotes : [`Found`].
            Event::Present(_) => {}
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

    const fn found(keyboard: bool, pointer: bool) -> Presence {
        Presence { keyboard, pointer }
    }

    #[test]
    fn the_translator_leaves_presence_to_the_combiner() {
        let mut t = Translator::new();
        let event = Event::decode(Event::Present(found(true, false)).encode())
            .expect("événement du protocole");
        assert_eq!(all(&mut t, event), []);
    }

    #[test]
    fn a_device_is_present_as_soon_as_one_driver_has_it() {
        let mut f = Found::<2>::new();
        assert_eq!(f.all(), Presence::NONE);
        // Le clavier PS/2 seul : le cas du portable essayé.
        assert_eq!(f.set(0, Some(found(true, false))), Some(found(true, false)));
        // Le pilote USB n'a rien : l'ensemble ne change pas, rien à dire.
        assert_eq!(f.set(1, Some(Presence::NONE)), None);
        // Une souris USB arrive.
        assert_eq!(f.set(1, Some(found(false, true))), Some(found(true, true)));
        // Le pilote PS/2 ne répond plus : son clavier ne compte plus.
        assert_eq!(f.set(0, None), Some(found(false, true)));
        assert_eq!(f.set(1, None), Some(Presence::NONE));
        assert_eq!(f.set(1, None), None);
    }

    #[test]
    fn nothing_found_anywhere_is_said_once_and_a_foreign_rank_is_ignored() {
        let mut f = Found::<2>::new();
        assert_eq!(f.set(0, Some(Presence::NONE)), Some(Presence::NONE));
        assert_eq!(f.set(1, Some(Presence::NONE)), None);
        assert_eq!(f.set(2, Some(found(true, true))), None);
        assert_eq!(f.all(), Presence::NONE);
    }

    #[test]
    fn the_whole_is_announced_keyboard_first() {
        assert_eq!(
            Found::<2>::events(found(true, false)),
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
    fn a_key_keeps_its_usage_and_a_repeat_is_left_to_the_desktop() {
        let mut t = Translator::new();
        let told = |pressed| DeviceEvent::Key {
            usage: 0x28,
            pressed,
        };
        assert_eq!(all(&mut t, key(0x28, Transition::Pressed)), [told(true)]);
        assert_eq!(all(&mut t, key(0x28, Transition::Repeated)), []);
        assert_eq!(all(&mut t, key(0x28, Transition::Released)), [told(false)]);
    }

    /// Une touche tenue sur un clavier PS/2, qui répète lui-même, n'ôte rien au
    /// clavier USB branché à côté, qui ne répète pas : le bureau, qui les lit
    /// ensemble, répète pour l'un comme pour l'autre.
    #[test]
    fn a_key_held_on_one_keyboard_leaves_the_other_repeating() {
        use jaspe_desktop::{Devices, Layout};
        let mut devices = Devices::new(jaspe_geom::Size::new(1360, 768), Layout::Fr);
        devices.set_releases(true);
        let (mut ps2, mut usb) = (Translator::new(), Translator::new());
        let mut now = 0;
        let mut held = |t: &mut Translator, usage, repeats| {
            let mut send = |transition| {
                t.translate(key(usage, transition), &mut |e| {
                    let _ = devices.feed(e);
                });
            };
            send(Transition::Pressed);
            for _ in 0..repeats {
                send(Transition::Repeated);
            }
            // Daté, puis passé le délai : la touche se répète.
            let _ = devices.tick(now);
            now += 10_000;
            let again = devices.tick(now).count();
            t.translate(key(usage, Transition::Released), &mut |e| {
                let _ = devices.feed(e);
            });
            again
        };
        assert!(held(&mut ps2, 0x1B, 12) > 0, "PS/2");
        assert!(held(&mut usb, 0x1B, 0) > 0, "USB, après le PS/2");
        assert!(held(&mut ps2, 0x1B, 12) > 0, "PS/2 de nouveau");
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
