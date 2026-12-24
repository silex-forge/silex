//! L'inventaire de la machine pour l'application « Matériel » de Jaspe
//! (`jaspe_bureau::Inventory`) : les lignes que sert le service
//! d'inventaire de Quartz (`quartz_wire::inventory`), puis celles que le
//! bureau sait lui-même et que Quartz ne sert pas — le mode de l'écran,
//! l'échelle, le clavier et la souris trouvés par les pilotes d'entrées.
//! Depuis la 0.48.1, aussi les périphériques USB, que le pilote xHCI de
//! Quartz sert à son propre point d'appel, et les disques et le
//! micrologiciel, que sert `materiel` ([`crate::materiel`]).

extern crate alloc;
use alloc::format;
use alloc::rc::Rc;
use alloc::string::String;
use core::cell::Cell;

use jaspe_bureau::{Inventory, Section};
use quartz_wire::input::Presence;
use quartz_wire::inventory::{self, Link};

use crate::materiel;
use crate::octets::Wire;

/// Ce que le bureau sait de son écran.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScreenFacts {
    /// Points par ligne.
    pub width: u32,
    /// Lignes.
    pub height: u32,
    /// Échelle entière du bureau.
    pub scale: u32,
}

/// Ce que les pilotes d'entrées disent avoir trouvé : PS/2, puis USB.
/// `None` : le pilote n'a rien dit ou ne répond pas.
pub type Inputs = [Option<Presence>; 2];

/// L'inventaire montré par « Matériel ».
#[derive(Debug)]
pub struct MachineInventory<L, W> {
    link: L,
    usb: L,
    hardware: W,
    screen: ScreenFacts,
    inputs: Rc<Cell<Inputs>>,
}

impl<L: Link, W: Wire> MachineInventory<L, W> {
    /// Sur ces liens vers le service d'inventaire, le pilote USB et le
    /// service `materiel` ; `inputs` est tenu à jour par le bureau.
    #[must_use]
    pub const fn new(
        link: L,
        usb: L,
        hardware: W,
        screen: ScreenFacts,
        inputs: Rc<Cell<Inputs>>,
    ) -> Self {
        Self {
            link,
            usb,
            hardware,
            screen,
            inputs,
        }
    }
}

/// Rien de tel dans la machine.
pub(crate) const NONE: &str = "aucun";

/// Les pilotes qui ont le périphérique que `has` lit.
fn drivers(inputs: Inputs, has: fn(&Presence) -> bool) -> &'static str {
    let [ps2, usb] = inputs.map(|said| said.as_ref().is_some_and(has));
    match (ps2, usb) {
        (true, true) => "PS/2, USB",
        (true, false) => "PS/2",
        (false, true) => "USB",
        (false, false) => NONE,
    }
}

/// Les lignes que sert `link` ; rend leur nombre, `None` si le service ne
/// répond pas. Une ligne qu'il refuse est sautée, un service qui cesse de
/// répondre n'est plus appelé ; `only` : les seules
/// lignes de cette section.
fn relay<L: Link>(
    link: &mut L,
    only: Option<Section>,
    line: &mut dyn FnMut(Section, &str, &str),
) -> Option<usize> {
    let mut shown = 0;
    for index in 0..inventory::count(link).ok()? {
        let served = match inventory::line(link, index) {
            Ok(served) => served,
            // Plus de réponse : les lignes suivantes attendraient chacune.
            Err(inventory::Error::Link(_)) => break,
            Err(_) => continue,
        };
        if let Some(section) = Section::from_number(served.section as u8)
            && only.is_none_or(|wanted| wanted == section)
        {
            line(section, served.label(), served.value());
            shown += 1;
        }
    }
    Some(shown)
}

/// Le compte des lignes que « Matériel » a reçues pour les sections qui
/// viennent d'un pilote ou de `materiel`, pour le journal : jamais leur
/// contenu.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Shown {
    disks: usize,
    usb: usize,
    firmware: usize,
}

impl Shown {
    /// Compte une ligne montrée ; celle qui dit « aucun » n'en est pas une.
    pub fn count(&mut self, section: Section, value: &str) {
        let of = match section {
            Section::Storage => &mut self.disks,
            Section::Usb => &mut self.usb,
            Section::Firmware => &mut self.firmware,
            _ => return,
        };
        *of += usize::from(value != NONE);
    }

    /// La ligne du journal.
    #[must_use]
    pub fn line(self) -> String {
        let Self {
            disks,
            usb,
            firmware,
        } = self;
        format!("hardware shown: disk lines {disks}, usb lines {usb}, firmware lines {firmware}")
    }
}

impl<L: Link, W: Wire> Inventory for MachineInventory<L, W> {
    /// Un service absent ou défaillant ne retire que ses lignes ; un
    /// pilote USB qui répond sans rien décrire se dit « aucun ».
    fn read(&mut self, line: &mut dyn FnMut(Section, &str, &str)) {
        relay(&mut self.link, None, line);
        if relay(&mut self.usb, Some(Section::Usb), line) == Some(0) {
            line(Section::Usb, "", NONE);
        }
        materiel::read(&mut self.hardware, line);
        let ScreenFacts {
            width,
            height,
            scale,
        } = self.screen;
        line(Section::Screen, "mode", &format!("{width}x{height}"));
        line(Section::Screen, "scale", &format!("{scale}"));
        let inputs = self.inputs.get();
        line(Section::Input, "keyboard", drivers(inputs, |p| p.keyboard));
        line(Section::Input, "pointer", drivers(inputs, |p| p.pointer));
    }
}

#[cfg(test)]
mod tests {
    extern crate std;
    use alloc::vec::Vec;

    use quartz_wire::inventory::Catalog;
    use quartz_wire::{Call, Words};

    use super::*;
    use crate::octets::Unanswered;

    /// `materiel` : ces réponses, par rang ; vide : service mort.
    struct Hardware(&'static [&'static [u8]]);

    impl Wire for Hardware {
        fn exchange(
            &mut self,
            label: u32,
            request: &[u8],
            reply: &mut Vec<u8>,
        ) -> Result<(), Unanswered> {
            assert_eq!(label, materiel::LABEL);
            if self.0.is_empty() {
                return Err(Unanswered);
            }
            let line = self.0.get(usize::from(request[0]));
            *reply = line.map_or_else(Vec::new, |line| line.to_vec());
            Ok(())
        }
    }

    /// Le catalogue de Quartz, servi dans le processus de l'essai ; `None` :
    /// service mort.
    struct Served(Option<Catalog>);

    impl Link for Served {
        type Error = ();

        fn call(&mut self, label: u32, words: Words) -> Result<Words, ()> {
            let catalog = self.0.as_ref().ok_or(())?;
            Ok(catalog.serve(&Call {
                caller: 1,
                label,
                bytes: 0,
                handles: 0,
                words,
            }))
        }
    }

    const SCREEN: ScreenFacts = ScreenFacts {
        width: 2560,
        height: 1600,
        scale: 2,
    };

    fn catalog() -> Catalog {
        let mut catalog = Catalog::new();
        assert!(catalog.push(inventory::Section::Processor, b"vendor", b"GenuineIntel"));
        assert!(catalog.push(
            inventory::Section::Pci,
            b"00:02.0",
            b"1b36:000d class 0c.03.30"
        ));
        catalog
    }

    fn lines(link: Served, inputs: Inputs) -> Vec<(Section, String, String)> {
        all_lines(link, Served(None), Hardware(&[]), inputs)
    }

    fn all_lines(
        link: Served,
        usb: Served,
        hardware: Hardware,
        inputs: Inputs,
    ) -> Vec<(Section, String, String)> {
        let inputs = Rc::new(Cell::new(inputs));
        let mut inventory = MachineInventory::new(link, usb, hardware, SCREEN, inputs);
        let mut out = Vec::new();
        inventory.read(&mut |section, label, value| {
            out.push((section, String::from(label), String::from(value)));
        });
        out
    }

    fn line(section: Section, label: &str, value: &str) -> (Section, String, String) {
        (section, String::from(label), String::from(value))
    }

    const fn found(keyboard: bool, pointer: bool) -> Option<Presence> {
        Some(Presence { keyboard, pointer })
    }

    #[test]
    fn the_lines_of_quartz_come_first_then_what_the_desktop_knows() {
        let got = lines(
            Served(Some(catalog())),
            [found(true, false), found(false, true)],
        );
        assert_eq!(
            got,
            [
                line(Section::Processor, "vendor", "GenuineIntel"),
                line(Section::Pci, "00:02.0", "1b36:000d class 0c.03.30"),
                line(Section::Screen, "mode", "2560x1600"),
                line(Section::Screen, "scale", "2"),
                line(Section::Input, "keyboard", "PS/2"),
                line(Section::Input, "pointer", "USB"),
            ]
        );
    }

    /// Les trois sections que l'essai sur un portable montrait « Non
    /// disponible » alors que leurs pilotes tournaient.
    #[test]
    fn usb_disks_and_firmware_come_from_their_own_services() {
        let mut usb = Catalog::new();
        assert!(usb.push(
            inventory::Section::Usb,
            b"00:05.0 port 1",
            b"0627:0001 keyboard"
        ));
        // Le pilote USB n'a pas à parler d'une autre section.
        assert!(usb.push(inventory::Section::Memory, b"total", b"1 MiB"));
        let hardware = Hardware(&[b"\x0700:04.0\tDisque, 64 MiB", b"\x09vendor\tFabricant"]);
        let got = all_lines(
            Served(Some(Catalog::new())),
            Served(Some(usb)),
            hardware,
            [None, None],
        );
        assert_eq!(
            got[..3],
            [
                line(Section::Usb, "00:05.0 port 1", "0627:0001 keyboard"),
                line(Section::Storage, "00:04.0", "Disque, 64 MiB"),
                line(Section::Firmware, "vendor", "Fabricant"),
            ]
        );
        assert_eq!(got.len(), 3 + 4);
        let mut shown = Shown::default();
        for (section, _, value) in &got {
            shown.count(*section, value);
        }
        assert_eq!(
            shown.line(),
            "hardware shown: disk lines 1, usb lines 1, firmware lines 1"
        );
    }

    /// Un service qui cesse de répondre en cours de lecture (échéance) n'est
    /// plus appelé : le bureau n'attend pas à chaque ligne.
    #[test]
    fn a_service_that_stops_answering_is_not_called_again() {
        struct Stops(Served, usize);
        impl Link for Stops {
            type Error = ();
            fn call(&mut self, label: u32, words: Words) -> Result<Words, ()> {
                self.1 += 1;
                if self.1 > 1 {
                    return Err(());
                }
                self.0.call(label, words)
            }
        }
        let mut link = Stops(Served(Some(catalog())), 0);
        assert_eq!(relay(&mut link, None, &mut |_, _, _| {}), Some(0));
        assert_eq!(link.1, 2, "le compte, puis une ligne sans réponse");
    }

    #[test]
    fn a_usb_driver_without_devices_says_none() {
        let got = all_lines(
            Served(Some(Catalog::new())),
            Served(Some(Catalog::new())),
            Hardware(&[]),
            [None, None],
        );
        assert_eq!(got[0], line(Section::Usb, "", "aucun"));
        let mut shown = Shown::default();
        shown.count(got[0].0, &got[0].2);
        assert_eq!(shown, Shown::default());
    }

    #[test]
    fn each_device_names_the_drivers_that_have_it() {
        let input = |inputs| lines(Served(Some(Catalog::new())), inputs).split_off(2);
        assert_eq!(
            input([found(true, true), found(true, false)]),
            [
                line(Section::Input, "keyboard", "PS/2, USB"),
                line(Section::Input, "pointer", "PS/2"),
            ]
        );
        // Un pilote muet ne compte pas ; rien nulle part se dit.
        assert_eq!(
            input([None, found(false, false)]),
            [
                line(Section::Input, "keyboard", "aucun"),
                line(Section::Input, "pointer", "aucun"),
            ]
        );
    }

    #[test]
    fn without_the_service_the_desktop_still_says_what_it_knows() {
        let got = lines(Served(None), [found(true, true), None]);
        assert_eq!(
            got,
            [
                line(Section::Screen, "mode", "2560x1600"),
                line(Section::Screen, "scale", "2"),
                line(Section::Input, "keyboard", "PS/2"),
                line(Section::Input, "pointer", "PS/2"),
            ]
        );
    }
}
