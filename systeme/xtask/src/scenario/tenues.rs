//! Les touches tenues et la phrase montrée. Une touche tenue écrit, elle ne
//! répond pas : ni aux questions qui détruisent, ni au lanceur ouvert pendant
//! ce temps. Une phrase montrée ne le reste ni sous une autre fenêtre, ni au
//! verrouillage. Joué avec un clavier PS/2, qui répète lui-même ses appuis, et
//! un clavier USB, qui n'en dit rien.

use std::io;
use std::path::Path;
use std::thread::sleep;
use std::time::Duration;

use super::{
    OPEN_FILES, OPEN_TERMINAL, POWER_OFF_TIMEOUT, TERMINAL_CELL, TERMINAL_SHELL, WRONG_PHRASE,
    after_keys, all_said, ask_power_off, ask_question, changed_from, check, desktop_shown,
    desktop_with_dialog, refuse, said_times, save, scale, secret_not_said, type_text,
};
use crate::disque;
use crate::picture::Picture;
use crate::qemu::{Machine, Rig};

/// Temps d'une touche tenue : de quoi répéter une dizaine de fois.
const HELD: Duration = Duration::from_millis(1500);
/// Lettres qu'une touche tenue [`HELD`] écrit, au moins et au plus : la plus
/// lente des deux répétitions (92 ms) en donne douze, la plus rapide (40 ms)
/// vingt-six ; l'hôte chargé en décale quelques-unes.
const REPEATED: std::ops::RangeInclusive<u32> = 8..=40;

/// Le fichier qui reste, « reste ».
const KEPT: [&str; 5] = ["r", "e", "s", "t", "e"];
/// Fond du bouton d'une réponse qui détruit (`jaspe_theme::Token::Danger`).
const DANGER: u32 = 0x00F5_827B;

/// Points de l'écran qui ont la couleur d'une réponse qui détruit.
fn dangers(picture: &Picture) -> usize {
    let line = |y| (0..picture.width).map(move |x| picture.pixel(x, y) & 0x00FF_FFFF);
    (0..picture.height)
        .flat_map(line)
        .filter(|p| *p == DANGER)
        .count()
}

/// La question est posée : le bouton de sa réponse qui détruit est à l'écran.
fn question_shown(picture: &Picture, what: &str) -> io::Result<()> {
    let n = dangers(picture);
    check(n > 500, || {
        format!("{what} n'a pas posé la question ({n} points de son bouton)")
    })
}

/// Tient `key` [`HELD`], comme le clavier de la machine le fait.
fn hold(machine: &Machine, rig: &Rig, key: &str) -> io::Result<()> {
    let mut keyboard = machine.keyboard()?;
    keyboard.down(key)?;
    keyboard.hold(key, HELD, !rig.usb)?;
    keyboard.up(key)
}

/// Tient `key` : l'écran, une fois changé et de nouveau au repos.
fn after_hold(
    machine: &mut Machine,
    dir: &Path,
    rig: &Rig,
    key: &str,
    name: &str,
) -> io::Result<Picture> {
    let before = machine.settled()?;
    hold(machine, rig, key)?;
    let picture = changed_from(machine, &before)?;
    save(dir, name, &picture)?;
    Ok(picture)
}

fn same(a: &Picture, b: &Picture, why: &str) -> io::Result<()> {
    let n = a.changed(b).unwrap_or(u64::MAX);
    check(n == 0, || format!("{why} ({n} points)"))
}

/// Terminal : une touche tenue écrit sa lettre plusieurs fois, sur une ligne,
/// et s'arrête une fois relâchée.
fn repeats_in_terminal(machine: &mut Machine, dir: &Path, rig: &Rig) -> io::Result<()> {
    after_keys(machine, dir, &OPEN_TERMINAL, "1-terminal")?;
    said_times(machine, TERMINAL_SHELL, 1)?;
    let prompt = after_keys(machine, dir, &["x"], "1-une-lettre")?;
    let written = after_hold(machine, dir, rig, "x", "1-lettre-tenue")?;
    let (w, h) = (TERMINAL_CELL.0 * scale(rig), TERMINAL_CELL.1 * scale(rig));
    let area = written
        .changed_box(&prompt)
        .ok_or_else(|| refuse("la touche tenue n'a rien écrit dans Terminal".into()))?;
    let (wide, high) = (area.2 - area.0, area.3 - area.1);
    // Les lettres, et le curseur après elles.
    let letters = (wide / w).saturating_sub(1);
    check(high <= h && REPEATED.contains(&letters), || {
        format!("tenue {HELD:?}, la touche a écrit {letters} lettres sur {high} points de haut")
    })?;
    sleep(HELD);
    same(
        &machine.settled()?,
        &written,
        "la touche relâchée écrit encore",
    )
}

/// Le lanceur ouvert pendant qu'une lettre est tenue : elle n'entre pas dans sa
/// recherche ; la même, pressée de nouveau, y entre.
fn stays_out_of_the_launcher(machine: &mut Machine, dir: &Path, rig: &Rig) -> io::Result<()> {
    let before = machine.settled()?;
    let mut keyboard = machine.keyboard()?;
    keyboard.down("x")?;
    keyboard.down("meta_l")?;
    keyboard.up("meta_l")?;
    keyboard.hold("x", HELD, !rig.usb)?;
    let opened = changed_from(machine, &before)?;
    save(dir, "2-lanceur-lettre-tenue", &opened)?;
    keyboard.up("x")?;
    after_keys(machine, dir, &["esc"], "2-lanceur-ferme")?;
    let empty = after_keys(machine, dir, &["meta_l"], "2-lanceur")?;
    same(
        &opened,
        &empty,
        "une lettre tenue est entrée dans la recherche du lanceur",
    )?;
    let searched = after_keys(machine, dir, &["x"], "2-recherche")?;
    check(searched != empty, || {
        "une lettre pressée n'entre plus dans la recherche du lanceur".to_string()
    })?;
    after_keys(machine, dir, &["esc", "esc"], "2-ferme")?;
    Ok(())
}

/// Trois fenêtres, Notes devant, Fichiers derrière elle : Alt + Tab va à
/// Fichiers et en revient ; Tab tenu n'avance que d'un pas.
fn steps_once(machine: &mut Machine, dir: &Path, rig: &Rig) -> io::Result<()> {
    after_keys(machine, dir, &OPEN_FILES, "3-fichiers")?;
    let notes = after_keys(machine, dir, &["meta_l", "ret"], "3-notes")?;
    let files = after_keys(machine, dir, &["alt-tab"], "3-alt-tab")?;
    check(files != notes, || {
        "Alt + Tab n'a pas changé de fenêtre".to_string()
    })?;
    let back = after_keys(machine, dir, &["alt-tab"], "3-alt-tab-retour")?;
    same(&back, &notes, "Alt + Tab n'est pas revenu à Notes")?;
    let mut keyboard = machine.keyboard()?;
    keyboard.down("alt")?;
    keyboard.down("tab")?;
    keyboard.hold("tab", HELD, !rig.usb)?;
    keyboard.up("tab")?;
    keyboard.up("alt")?;
    let held = changed_from(machine, &back)?;
    save(dir, "3-tab-tenu", &held)?;
    same(&held, &files, "Tab tenu a avancé de plus d'un pas")
}

/// Fichiers, devant : Suppr tenu pose la question et n'y répond pas ; Tab puis
/// Entrée supprime. Le disque le dit, la machine éteinte ([`held_on_disk`]).
fn held_delete_only_asks(machine: &mut Machine, dir: &Path, rig: &Rig) -> io::Result<()> {
    let create = |name: [&'static str; 5]| {
        let mut keys = vec!["ctrl-n"];
        keys.extend(name);
        keys.push("ret");
        keys
    };
    after_keys(machine, dir, &create(KEPT), "4-reste")?;
    let asked = after_keys(machine, dir, &["delete"], "4-question")?;
    question_shown(&asked, "Suppr")?;
    // « Annuler » a le clavier.
    after_keys(machine, dir, &["ret"], "4-annule")?;
    let held = after_hold(machine, dir, rig, "delete", "4-suppr-tenu")?;
    same(
        &held,
        &asked,
        "Suppr tenu a répondu à la question de suppression",
    )?;
    after_keys(machine, dir, &["ret"], "4-annule-encore")?;
    let there = after_keys(machine, dir, &create(["f", "i", "n", "i", "e"]), "4-finie")?;
    let gone = after_keys(machine, dir, &["delete", "tab", "ret"], "4-supprimee")?;
    check(gone != there && dangers(&gone) == 0, || {
        "Tab puis Entrée n'ont rien supprimé".to_string()
    })
}

/// Notes : Entrée tenue sur le nom d'un fichier qui existe (celui que Fichiers
/// a gardé) pose la question du remplacement et n'y répond pas ; Tab puis
/// Entrée remplace.
fn held_enter_only_asks(machine: &mut Machine, dir: &Path, rig: &Rig) -> io::Result<()> {
    after_keys(machine, dir, &["alt-tab"], "5-notes")?;
    type_text(machine, "bonjour")?;
    machine.key("ret")?;
    let mut name = vec!["ctrl-shift-s"];
    name.extend(KEPT);
    after_keys(machine, dir, &name, "5-nom")?;
    let asked = after_keys(machine, dir, &["ret"], "5-question")?;
    question_shown(&asked, "Entrée sur un nom déjà pris")?;
    // Échap rend le nom à corriger, puis le texte.
    let cancelled = after_keys(machine, dir, &["esc", "esc"], "5-annule")?;
    check(dangers(&cancelled) == 0, || {
        "Échap a laissé la question du remplacement".to_string()
    })?;
    after_keys(machine, dir, &name, "5-nom-encore")?;
    let held = after_hold(machine, dir, rig, "ret", "5-entree-tenue")?;
    same(
        &held,
        &asked,
        "Entrée tenue a répondu à la question du remplacement",
    )?;
    let replaced = after_keys(machine, dir, &["tab", "ret"], "5-remplace")?;
    check(dangers(&replaced) == 0, || {
        "Tab puis Entrée n'ont pas répondu « Remplacer »".to_string()
    })
}

/// Les touches tenues, de Terminal à l'arrêt.
pub(super) fn held_keys(machine: &mut Machine, dir: &Path, rig: &Rig) -> io::Result<()> {
    let base = desktop_shown(machine, rig)?;
    save(dir, "0-bureau", &base)?;
    repeats_in_terminal(machine, dir, rig)?;
    stays_out_of_the_launcher(machine, dir, rig)?;
    steps_once(machine, dir, rig)?;
    held_delete_only_asks(machine, dir, rig)?;
    held_enter_only_asks(machine, dir, rig)?;
    all_said(machine, rig, &[])?;
    ask_power_off(machine)?;
    machine.wait_exit(POWER_OFF_TIMEOUT)
}

/// Le fichier devant lequel Suppr a été tenu est là, et porte ce par quoi Notes
/// l'a remplacé ; celui que Tab puis Entrée ont supprimé n'y est plus.
pub(super) fn held_on_disk(_: &[u8], after: &[u8]) -> io::Result<()> {
    check(disque::spare_file(after, "home/finie").is_err(), || {
        "home/finie est encore sur le disque".to_string()
    })?;
    let content = disque::spare_file(after, "home/reste").map_err(refuse)?;
    check(content == b"bonjour\n", || {
        format!("home/reste porte {:?}", String::from_utf8_lossy(&content))
    })
}

/// Montre la phrase tapée : « Afficher » suit le champ, qui reprend le clavier.
fn revealed(
    machine: &mut Machine,
    dir: &Path,
    dots: &Picture,
    name: &str,
) -> io::Result<(Picture, Picture)> {
    let shown = after_keys(machine, dir, &["tab", "ret"], name)?;
    let area = shown
        .changed_box(dots)
        .ok_or_else(|| refuse("« Afficher » n'a rien montré".into()))?;
    // Le début de la phrase seulement : « Masquer » a changé aussi.
    let end = area.2.min(area.0 + PHRASE_START);
    let letters = shown.crop((area.0, area.1, end, area.3));
    check(dots.find(&letters).is_none(), || {
        "rien ne distingue la phrase montrée de ses points".to_string()
    })?;
    Ok((shown, letters))
}

/// Points du début de la phrase, cherchés à l'écran.
const PHRASE_START: u32 = 40;

/// Une phrase montrée dans la fenêtre de déverrouillage (la phrase fausse, qui
/// est publique). Alt + Tab ne quitte pas cette fenêtre, une surface du
/// système ; la question d'arrêt lui prend le clavier et la remasque, elle
/// l'est encore au retour. Silex + L la remasque aussi.
pub(super) fn shown_phrase(machine: &mut Machine, dir: &Path, rig: &Rig) -> io::Result<()> {
    desktop_with_dialog(machine, rig)?;
    type_text(machine, WRONG_PHRASE)?;
    let dots = machine.settled()?;
    save(dir, "1-points", &dots)?;
    let (shown, letters) = revealed(machine, dir, &dots, "2-montree")?;
    let masked = |picture: &Picture, when: &str| {
        check(picture.find(&letters).is_none(), || {
            format!("la phrase est encore montrée {when}")
        })
    };
    machine.key("alt-tab")?;
    sleep(Duration::from_millis(500));
    let kept = machine.settled()?;
    same(&kept, &shown, "Alt + Tab a quitté la demande de la phrase")?;
    let away = ask_question(machine)?;
    save(dir, "3-question-d-arret", &away)?;
    masked(&away, "sous la question d'arrêt")?;
    let back = after_keys(machine, dir, &["esc"], "3-retour")?;
    masked(&back, "au retour")?;
    same(&back, &dots, "au retour, le champ n'est pas celui d'avant")?;

    revealed(machine, dir, &dots, "4-montree")?;
    let locked = after_keys(machine, dir, &["meta_l-l"], "4-verrouille")?;
    masked(&locked, "après Silex + L")?;
    all_said(machine, rig, &[])?;
    secret_not_said(machine, WRONG_PHRASE)
}
