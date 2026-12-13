//! Scénarios : Silex démarré sous QEMU, piloté par le moniteur, jugé sur
//! le journal du noyau et sur des captures d'écran. Chaque scénario laisse
//! ses captures dans `target/silex/scenarios/<nom>/`.

use std::fs;
use std::io;
use std::path::Path;
use std::time::Duration;

use crate::build;
use crate::picture::Picture;
use crate::qemu::{Machine, Rig};

/// Délai du démarrage jusqu'à la première image du bureau : sans KVM,
/// tout est émulé.
fn boot_timeout(rig: &Rig) -> Duration {
    Duration::from_secs(if rig.kvm { 90 } else { 300 })
}

/// Un scénario.
struct Scenario {
    name: &'static str,
    /// Machine avec un contrôleur i8042.
    i8042: bool,
    /// Mode d'écran imposé ; `None` : joué dans chaque mode demandé.
    mode: Option<(u32, u32)>,
    play: fn(&mut Machine, &Path, &Rig) -> io::Result<()>,
}

/// Les scénarios.
const SCENARIOS: [Scenario; 5] = [
    Scenario {
        name: "bureau",
        i8042: true,
        mode: None,
        play: desktop,
    },
    Scenario {
        name: "clavier",
        i8042: true,
        mode: None,
        play: keyboard,
    },
    Scenario {
        name: "souris",
        i8042: true,
        mode: None,
        play: mouse,
    },
    Scenario {
        name: "sans-ps2",
        i8042: false,
        mode: None,
        play: no_controller,
    },
    Scenario {
        name: "grand-ecran",
        i8042: true,
        mode: Some(LARGE_SCREEN),
        play: large_screen,
    },
];

/// Un écran plus grand que ce que le bureau sait couvrir, et la part
/// qu'il en occupe (`MAX_DESKTOP` du processus `bureau`).
const LARGE_SCREEN: (u32, u32) = (2880, 1800);
const LARGEST_DESKTOP: (u32, u32) = (2560, 1600);
/// Fond d'attente du processus `bureau`, autour d'un bureau réduit.
const BACKDROP: u32 = 0x0016_181D;

/// Hauteur et fond du bandeau d'état (`silex_pilotes::notice`).
const BAND_HEIGHT: u32 = 28;
const BAND_BACKGROUND: u32 = 0x00F2_C14E;
/// Délai accordé au bureau, de l'écran projeté à sa première image, quand
/// le contrôleur PS/2 ne répond pas.
const SILENT_CONTROLLER_TIMEOUT: Duration = Duration::from_secs(15);

/// Part, en millièmes, des points des dernières lignes de l'écran qui ont
/// la couleur de fond du bandeau.
fn band_share(picture: &Picture) -> u64 {
    let top = picture.height.saturating_sub(BAND_HEIGHT);
    let mut same = 0u64;
    for y in top..picture.height {
        for x in 0..picture.width {
            same += u64::from(picture.pixel(x, y) & 0x00FF_FFFF == BAND_BACKGROUND);
        }
    }
    same * 1000 / (u64::from(picture.width) * u64::from(BAND_HEIGHT)).max(1)
}

fn refuse(why: String) -> io::Error {
    io::Error::other(why)
}

fn check(ok: bool, why: impl FnOnce() -> String) -> io::Result<()> {
    if ok { Ok(()) } else { Err(refuse(why())) }
}

/// Écrit `picture` en PNG dans le dossier du scénario.
fn save(dir: &Path, name: &str, picture: &Picture) -> io::Result<()> {
    fs::write(dir.join(format!("{name}.png")), picture.to_png())
}

/// Attend la première image du bureau, puis l'écran au repos. Refuse si le
/// bureau a annoncé un échec.
pub fn desktop_shown(machine: &mut Machine, rig: &Rig) -> io::Result<Picture> {
    machine.wait_for("bureau: first frame", boot_timeout(rig))?;
    let picture = machine.settled()?;
    check(
        (picture.width, picture.height) == (rig.width, rig.height),
        || {
            format!(
                "écran de {} × {} au lieu de {} × {}",
                picture.width, picture.height, rig.width, rig.height
            )
        },
    )?;
    let log = machine.log();
    check(!log.contains("FAILED") && !log.contains("panic"), || {
        format!("échec annoncé dans le journal :\n{log}")
    })?;
    Ok(picture)
}

/// Palier a : le bureau est dessiné dans le tampon d'écran.
fn desktop(machine: &mut Machine, dir: &Path, rig: &Rig) -> io::Result<()> {
    let shown = desktop_shown(machine, rig)?;
    save(dir, "bureau", &shown)?;
    let log = machine.log();
    for line in ["screen: handed to init", "bureau: screen mapped"] {
        check(log.contains(line), || {
            format!("« {line} » absent du journal")
        })?;
    }
    let colors = shown.colors(64);
    check(colors >= 64, || {
        format!("l'écran n'a que {colors} couleurs : pas un bureau")
    })?;
    for line in ["bureau: keyboard ready", "bureau: mouse ready"] {
        check(log.contains(line), || {
            format!("« {line} » absent du journal")
        })?;
    }
    let share = band_share(&shown);
    check(share == 0, || {
        format!(
            "un bandeau reste à l'écran ({share} ‰ des dernières lignes) alors que rien ne manque"
        )
    })
}

/// Écran plus grand que le bureau : le bureau en occupe le milieu, le
/// reste garde le fond d'attente, un bandeau le dit.
fn large_screen(machine: &mut Machine, dir: &Path, rig: &Rig) -> io::Result<()> {
    let shown = desktop_shown(machine, rig)?;
    save(dir, "grand-ecran", &shown)?;
    let log = machine.log();
    check(log.contains("bureau: desktop reduced"), || {
        "« bureau: desktop reduced » absent du journal".to_string()
    })?;
    let share = band_share(&shown);
    check((500..1000).contains(&share), || {
        format!("pas de bandeau lisible : {share} ‰ des dernières lignes à sa couleur de fond")
    })?;
    let rows = rig.height - BAND_HEIGHT;
    let left = (rig.width - LARGEST_DESKTOP.0) / 2;
    let top = (rows - LARGEST_DESKTOP.1) / 2;
    // Autour du bureau : le fond d'attente, jusqu'au bord de sa part.
    let around = [
        (0, 0),
        (left - 1, top + 5),
        (left + 5, top - 1),
        (left + LARGEST_DESKTOP.0, rows - 1),
        (rig.width - 1, rows - 1),
    ];
    for (x, y) in around {
        check(shown.pixel(x, y) == BACKDROP, || {
            format!(
                "le point ({x}, {y}), hors du bureau, vaut {:06x}",
                shown.pixel(x, y)
            )
        })?;
    }
    // Le panneau du bureau commence au coin de sa part.
    check(shown.pixel(left + 5, top + 200) != BACKDROP, || {
        format!("pas de bureau à partir de ({left}, {top})")
    })?;
    let colors = shown.colors(64);
    check(colors >= 64, || {
        format!("l'écran n'a que {colors} couleurs : pas un bureau")
    })
}

/// Machine sans contrôleur i8042 : le bureau s'affiche quand même, dans un
/// délai borné, et un bandeau dit que clavier et souris manquent.
fn no_controller(machine: &mut Machine, dir: &Path, rig: &Rig) -> io::Result<()> {
    machine.wait_for("bureau: screen mapped", boot_timeout(rig))?;
    machine.wait_for("bureau: first frame", SILENT_CONTROLLER_TIMEOUT)?;
    let shown = desktop_shown(machine, rig)?;
    save(dir, "bureau-sans-ps2", &shown)?;
    let log = machine.log();
    for line in ["bureau: no controller", "bureau: notice shown"] {
        check(log.contains(line), || {
            format!("« {line} » absent du journal")
        })?;
    }
    let share = band_share(&shown);
    check((500..1000).contains(&share), || {
        format!("pas de bandeau lisible : {share} ‰ des dernières lignes à sa couleur de fond")
    })?;
    let colors = shown.colors(64);
    check(colors >= 64, || {
        format!("l'écran n'a que {colors} couleurs : pas un bureau au-dessus du bandeau")
    })
}

/// Capture l'écran au repos après les touches `keys`, et la garde sous
/// `name`.
fn after_keys(machine: &mut Machine, dir: &Path, keys: &[&str], name: &str) -> io::Result<Picture> {
    for key in keys {
        machine.key(key)?;
    }
    let picture = machine.settled()?;
    save(dir, name, &picture)?;
    Ok(picture)
}

/// Palier b : la touche Silex ouvre le lanceur, Échap le ferme, Entrée
/// lance Notes, la frappe arrive dans son champ, la flèche choisit
/// « À propos ».
fn keyboard(machine: &mut Machine, dir: &Path, rig: &Rig) -> io::Result<()> {
    let base = desktop_shown(machine, rig)?;
    save(dir, "1-bureau", &base)?;
    let total = u64::from(base.width) * u64::from(base.height);
    let changed = |a: &Picture, b: &Picture| a.changed(b).unwrap_or(u64::MAX);

    let launcher = after_keys(machine, dir, &["meta_l"], "2-lanceur")?;
    let n = changed(&launcher, &base);
    check(n > total / 4, || {
        format!("la touche Silex n'a changé que {n} points : pas de lanceur plein écran")
    })?;

    let closed = after_keys(machine, dir, &["esc"], "3-lanceur-ferme")?;
    let n = changed(&closed, &base);
    check(n == 0, || format!("Échap laisse {n} points du lanceur"))?;

    let notes = after_keys(machine, dir, &["meta_l", "ret"], "4-notes")?;
    let n = changed(&notes, &base);
    check(n > 10_000 && n < total / 2, || {
        format!("Entrée dans le lanceur a changé {n} points : pas une fenêtre")
    })?;

    let typed = after_keys(
        machine,
        dir,
        &["b", "o", "n", "j", "o", "u", "r"],
        "5-frappe",
    )?;
    let n = changed(&typed, &notes);
    check(n > 100 && n < 20_000, || {
        format!("la frappe a changé {n} points : pas un mot dans un champ")
    })?;

    let about = after_keys(machine, dir, &["meta_l", "right", "ret"], "6-a-propos")?;
    let n = changed(&about, &typed);
    check(n > 10_000 && n < total / 2, || {
        format!("la seconde application a changé {n} points : pas une fenêtre de plus")
    })?;
    let log = machine.log();
    check(!log.contains("FAILED") && !log.contains("panic"), || {
        format!("échec annoncé dans le journal :\n{log}")
    })
}

/// Glisser de la fenêtre, en points, et nombre de déplacements qui le font.
const DRAG: (i32, i32) = (200, 160);
const DRAG_STEPS: i32 = 4;
/// Intérieur de la fenêtre de Notes à son ouverture, hors du curseur
/// avant comme après le glisser : `(x0, y0, x1, y1)`.
const WINDOW_INSIDE: (u32, u32, u32, u32) = (100, 100, 480, 400);

/// Premier déplacement de la souris, en points (droite, bas).
const NUDGE: (i32, i32) = (50, 30);
/// Largeur et hauteur du dessin du pointeur.
const CURSOR: (u32, u32) = (12, 19);
/// Un point de la barre de titre de la fenêtre de Notes à son ouverture
/// (la fenêtre s'ouvre au même endroit dans tous les modes éprouvés).
const TITLE_BAR: (i32, i32) = (300, 50);

/// Capture l'écran au repos et la garde sous `name`.
fn still(machine: &mut Machine, dir: &Path, name: &str) -> io::Result<Picture> {
    let picture = machine.settled()?;
    save(dir, name, &picture)?;
    Ok(picture)
}

/// Palier c : le curseur suit la souris, un glisser de la barre de titre
/// déplace la fenêtre, un clic sur son bouton la ferme.
fn mouse(machine: &mut Machine, dir: &Path, rig: &Rig) -> io::Result<()> {
    let base = desktop_shown(machine, rig)?;
    let changed = |a: &Picture, b: &Picture| a.changed(b).unwrap_or(u64::MAX);
    let window = after_keys(machine, dir, &["meta_l", "ret"], "1-fenetre")?;

    // Le pointeur part du milieu de l'écran.
    let (cx, cy) = (rig.width / 2, rig.height / 2);
    machine.mouse_move(NUDGE.0, NUDGE.1)?;
    let moved = still(machine, dir, "2-curseur")?;
    let n = changed(&moved, &window);
    check(n > 0 && n < 2_000, || {
        format!("le déplacement de la souris a changé {n} points : pas un curseur")
    })?;
    let expected = (
        cx,
        cy,
        cx + NUDGE.0.unsigned_abs() + CURSOR.0,
        cy + NUDGE.1.unsigned_abs() + CURSOR.1,
    );
    check(moved.changed_box(&window) == Some(expected), || {
        format!(
            "curseur ailleurs qu'attendu (du milieu, {NUDGE:?} plus loin, soit {expected:?}) : {:?}",
            moved.changed_box(&window)
        )
    })?;

    // De là à la barre de titre de la fenêtre, puis glisser.
    let here = (cx.cast_signed() + NUDGE.0, cy.cast_signed() + NUDGE.1);
    machine.mouse_move(TITLE_BAR.0 - here.0, TITLE_BAR.1 - here.1)?;
    let before = still(machine, dir, "3-sur-la-barre")?;
    machine.mouse_left(true)?;
    for _ in 0..DRAG_STEPS {
        machine.mouse_move(DRAG.0 / DRAG_STEPS, DRAG.1 / DRAG_STEPS)?;
    }
    machine.mouse_left(false)?;
    let dragged = still(machine, dir, "4-fenetre-deplacee")?;
    let (x0, y0, x1, y1) = WINDOW_INSIDE;
    let mut wrong = 0u32;
    for y in y0..y1 {
        for x in x0..x1 {
            let there = dragged.pixel(x + DRAG.0.unsigned_abs(), y + DRAG.1.unsigned_abs());
            wrong += u32::from(there != before.pixel(x, y));
        }
    }
    check(wrong == 0, || {
        format!("{wrong} points de la fenêtre ne sont pas {DRAG:?} plus loin après le glisser")
    })?;
    let left = dragged.changed_in(&base, (x0, y0, x0 + 100, y0 + 100));
    check(left == Some(0), || {
        format!("l'ancienne place de la fenêtre n'est pas rendue au fond : {left:?} points")
    })?;

    // Clic sur le bouton de fermeture, 190 points à droite sur la barre.
    machine.mouse_move(190, 0)?;
    machine.mouse_left(true)?;
    machine.mouse_left(false)?;
    let closed = still(machine, dir, "5-fenetre-fermee")?;
    let n = changed(&closed, &base);
    check(n < 2_000, || {
        format!("après le clic de fermeture, {n} points diffèrent du bureau vide")
    })?;
    let log = machine.log();
    check(!log.contains("FAILED") && !log.contains("panic"), || {
        format!("échec annoncé dans le journal :\n{log}")
    })
}

/// Joue sur chaque machine de `rigs` les scénarios nommés (tous si
/// `names` est vide), une machine neuve pour chacun ; s'arrête au premier
/// échec.
pub fn run(esp: &Path, rigs: &[Rig], names: &[String]) -> io::Result<()> {
    for name in names {
        check(SCENARIOS.iter().any(|s| s.name == name), || {
            format!("scénario inconnu : {name}")
        })?;
    }
    for (i, rig) in rigs.iter().enumerate() {
        for scenario in &SCENARIOS {
            let name = scenario.name;
            if !names.is_empty() && !names.iter().any(|n| n == name) {
                continue;
            }
            // Chaque scénario dit s'il veut un contrôleur PS/2 ; celui
            // qui impose son mode n'est joué qu'une fois.
            let (width, height) = match scenario.mode {
                Some(_) if i > 0 => continue,
                Some(mode) => mode,
                None => (rig.width, rig.height),
            };
            let rig = &Rig {
                i8042: scenario.i8042,
                width,
                height,
                ..*rig
            };
            let title = format!("{name} ({})", rig.label());
            let dir = build::work_dir()
                .join("scenarios")
                .join(format!("{name}-{}", rig.label()));
            fs::create_dir_all(&dir)?;
            let mut machine = Machine::start(esp, &dir, rig)?;
            let result = (scenario.play)(&mut machine, &dir, rig);
            drop(machine);
            match result {
                Ok(()) => println!("{title} : ok"),
                Err(e) => return Err(refuse(format!("{title} : ÉCHEC — {e}"))),
            }
        }
    }
    Ok(())
}
