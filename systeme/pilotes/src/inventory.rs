//! L'inventaire de la machine pour l'application « Matériel » de Jaspe
//! (`jaspe_bureau::Inventory`) : les lignes que sert le service
//! d'inventaire de Quartz (`quartz_wire::inventory`), puis celles que le
//! bureau sait lui-même et que Quartz ne sert pas — le mode de l'écran,
//! l'échelle, le clavier et la souris trouvés par les pilotes d'entrées.

extern crate alloc;
use alloc::format;
use alloc::rc::Rc;
use core::cell::Cell;

use jaspe_bureau::{Inventory, Section};
use quartz_wire::input::Presence;
use quartz_wire::inventory::{self, Link};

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
pub struct MachineInventory<L> {
    link: L,
    screen: ScreenFacts,
    inputs: Rc<Cell<Inputs>>,
}

impl<L: Link> MachineInventory<L> {
    /// Sur ce lien vers le service d'inventaire ; `inputs` est tenu à jour
    /// par le bureau.
    #[must_use]
    pub const fn new(link: L, screen: ScreenFacts, inputs: Rc<Cell<Inputs>>) -> Self {
        Self {
            link,
            screen,
            inputs,
        }
    }
}

/// Les pilotes qui ont le périphérique que `has` lit.
fn drivers(inputs: Inputs, has: fn(&Presence) -> bool) -> &'static str {
    let [ps2, usb] = inputs.map(|said| said.as_ref().is_some_and(has));
    match (ps2, usb) {
        (true, true) => "PS/2, USB",
        (true, false) => "PS/2",
        (false, true) => "USB",
        (false, false) => "aucun",
    }
}

impl<L: Link> Inventory for MachineInventory<L> {
    /// Un service d'inventaire absent ou défaillant ne retire que ses
    /// lignes : une ligne qu'il refuse est sautée.
    fn read(&mut self, line: &mut dyn FnMut(Section, &str, &str)) {
        let count = inventory::count(&mut self.link).unwrap_or(0);
        for index in 0..count {
            let Ok(served) = inventory::line(&mut self.link, index) else {
                continue;
            };
            if let Some(section) = Section::from_number(served.section as u8) {
                line(section, served.label(), served.value());
            }
        }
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
    use alloc::string::String;
    use alloc::vec::Vec;

    use quartz_wire::inventory::Catalog;
    use quartz_wire::{Call, Words};

    use super::*;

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
        let mut inventory = MachineInventory::new(link, SCREEN, Rc::new(Cell::new(inputs)));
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
