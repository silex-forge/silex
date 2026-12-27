//! Les touches tenues et la phrase montrée. Une touche tenue écrit, elle ne
//! répond pas : ni aux questions qui détruisent, ni au lanceur ouvert pendant
//! ce temps. Une phrase montrée ne le reste ni sous une autre fenêtre, ni au
//! verrouillage. Joué avec un clavier PS/2, qui répète lui-même ses appuis, et
//! un clavier USB, qui n'en dit rien.

use std::io;
use std::path::Path;
use std::thread::sleep;
use std::time::{Duration, Instant};

use super::{
    KEYS_LOCKED_ON_DEMAND, KEYS_UNLOCKED, OPEN_FILES, OPEN_SECURITY, OPEN_SETTINGS, OPEN_TERMINAL,
    POWER_OFF_TIMEOUT, SETTINGS_REREAD, TERMINAL_CELL, TERMINAL_SHELL, WRONG_PHRASE, after_keys,
    all_said, ask_power_off, ask_question, changed_from, check, desktop_shown, desktop_with_dialog,
    keys_timeout, refuse, said_times, save, scale, secret_not_said, test_phrase, type_text,
};
use crate::disque;
use crate::picture::Picture;
use crate::qemu::{Machine, Rig};
use crate::qmp::{Keyboard, Typematic};

/// Temps d'une touche tenue : de quoi répéter une dizaine de fois.
const HELD: Duration = Duration::from_millis(1500);
/// Lettres qu'une touche tenue [`HELD`] écrit, au plus : le bureau en répète
/// vingt-six (une toutes les 40 ms après 500), quelques-unes de plus si l'hôte
/// relâche tard. Avec celles que répète un PS/2 (toutes les 92 ms), trente-huit.
const MOST: u32 = 34;

/// Et au moins : plus que les treize du PS/2 seul, qui ne doit pas répéter à la
/// place du bureau. Sans KVM, le bureau en saute (quinze vues) : elles ne se
/// distinguent plus, et huit disent seulement que la touche se répète.
fn fewest(rig: &Rig) -> u32 {
    if rig.accelerated() { 16 } else { 8 }
}

/// Écrans à voir au moins pendant qu'une touche est tenue.
const WATCHED: usize = 5;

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

/// Tient `key`, déjà appuyée, encore [`HELD`], comme le clavier de la machine
/// le fait (un PS/2 répète l'appui) ; les écrans vus pendant ce temps.
fn keep(
    machine: &mut Machine,
    rig: &Rig,
    keyboard: &mut Keyboard,
    key: &str,
) -> io::Result<Vec<Picture>> {
    let mut typematic = Typematic::new();
    let mut seen = Vec::new();
    let start = Instant::now();
    while start.elapsed() < HELD {
        if !rig.usb && typematic.due(start.elapsed()) {
            keyboard.down(key)?;
        }
        seen.push(machine.screenshot()?);
    }
    Ok(seen)
}

/// Presse `key`, la tient et la relâche : les écrans vus pendant ce temps, puis
/// l'écran au repos, changé depuis l'appui.
fn hold(
    machine: &mut Machine,
    dir: &Path,
    rig: &Rig,
    key: &str,
    name: &str,
) -> io::Result<(Vec<Picture>, Picture)> {
    let before = machine.settled()?;
    let mut keyboard = machine.keyboard()?;
    keyboard.down(key)?;
    let seen = keep(machine, rig, &mut keyboard, key)?;
    keyboard.up(key)?;
    let picture = changed_from(machine, &before)?;
    save(dir, name, &picture)?;
    Ok((seen, picture))
}

/// Une fois `expected` à l'écran, il n'en a plus bougé tant que la touche était
/// tenue : juger le dernier écran seul laisserait passer une question ouverte et
/// fermée un nombre pair de fois.
fn unmoved(seen: &[Picture], expected: &Picture, why: &str) -> io::Result<()> {
    let first = seen.iter().position(|p| p == expected);
    let first = first.ok_or_else(|| refuse(format!("{why} : l'écran attendu n'est pas paru")))?;
    let after = &seen[first..];
    check(after.len() >= WATCHED, || {
        format!("{why} : {} écrans vus, trop peu pour juger", after.len())
    })?;
    let moved = after.iter().filter(|p| *p != expected).count();
    check(moved == 0, || {
        format!("{why} : {moved} écrans sur {} ont changé", after.len())
    })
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
    hold(machine, dir, rig, "x", "1-lettre-tenue")?;
    // Sans KVM, l'écho des dernières lettres arrive après le relâchement. Une
    // touche qui se répéterait encore en écrirait trop pendant ce repos, et
    // changerait l'écran pendant le suivant.
    sleep(HELD);
    let written = machine.settled()?;
    save(dir, "1-relachee", &written)?;
    let (w, h) = (TERMINAL_CELL.0 * scale(rig), TERMINAL_CELL.1 * scale(rig));
    let area = written
        .changed_box(&prompt)
        .ok_or_else(|| refuse("la touche tenue n'a rien écrit dans Terminal".into()))?;
    let (wide, high) = (area.2 - area.0, area.3 - area.1);
    // Les lettres, et le curseur après elles.
    let letters = (wide / w).saturating_sub(1);
    check(high <= h && (fewest(rig)..=MOST).contains(&letters), || {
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
    keep(machine, rig, &mut keyboard, "x")?;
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
    let first = changed_from(machine, &back)?;
    save(dir, "3-selecteur", &first)?;
    let seen = keep(machine, rig, &mut keyboard, "tab")?;
    unmoved(&seen, &first, "Tab tenu dans le sélecteur")?;
    keyboard.up("tab")?;
    keyboard.up("alt")?;
    let held = changed_from(machine, &back)?;
    save(dir, "3-tab-tenu", &held)?;
    same(&held, &files, "Tab tenu a avancé de plus d'un pas")
}

/// Fichiers, devant : Suppr pose la question ; ni un second Suppr, ni Suppr
/// tenu n'y répondent ; Tab puis Entrée supprime. Le disque le dit, la machine éteinte ([`held_on_disk`]).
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
    machine.key("delete")?;
    sleep(HELD);
    same(
        &machine.settled()?,
        &asked,
        "un second Suppr a répondu à la question de suppression",
    )?;
    // « Annuler » a le clavier.
    after_keys(machine, dir, &["ret"], "4-annule")?;
    let (seen, held) = hold(machine, dir, rig, "delete", "4-suppr-tenu")?;
    unmoved(&seen, &asked, "Suppr tenu devant sa question")?;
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
    let (seen, held) = hold(machine, dir, rig, "ret", "5-entree-tenue")?;
    unmoved(&seen, &asked, "Entrée tenue devant « Remplacer »")?;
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

/// La liste de Notes, où Suppr retire la ligne choisie sans rien demander :
/// tenu, il n'en retire qu'une. Le disque le dit ([`held_on_disk`]).
fn held_delete_takes_one_line(machine: &mut Machine, dir: &Path, rig: &Rig) -> io::Result<()> {
    for line in ["un", "deux", "trois"] {
        type_text(machine, line)?;
        machine.key("ret")?;
    }
    after_keys(machine, dir, &["shift-tab"], "6-liste")?;
    hold(machine, dir, rig, "delete", "6-suppr-tenu")?;
    after_keys(machine, dir, &["ctrl-s"], "6-enregistre")?;
    Ok(())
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
    held_delete_takes_one_line(machine, dir, rig)?;
    all_said(machine, rig, &[])?;
    ask_power_off(machine)?;
    machine.wait_exit(POWER_OFF_TIMEOUT)
}

/// Le fichier devant lequel Suppr a été tenu est là, et porte ce par quoi Notes
/// l'a remplacé, moins la seule ligne que Suppr tenu a retirée ; celui que Tab puis Entrée ont supprimé n'y est plus.
pub(super) fn held_on_disk(_: &[u8], after: &[u8]) -> io::Result<()> {
    check(disque::spare_file(after, "home/finie").is_err(), || {
        "home/finie est encore sur le disque".to_string()
    })?;
    let content = disque::spare_file(after, "home/reste").map_err(refuse)?;
    check(content == b"bonjour\nun\ndeux\n", || {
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
/// l'est encore au retour. Silex + L la remasque aussi, volume fermé, puis
/// volume ouvert ([`locked_with_the_phrase_shown`]).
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

    let (again, _) = revealed(machine, dir, &dots, "4-montree")?;
    same(
        &again,
        &shown,
        "montrée de nouveau, la phrase n'est pas la même",
    )?;
    let locked = after_keys(machine, dir, &["meta_l-l"], "4-verrouille")?;
    masked(&locked, "après Silex + L")?;
    same(
        &locked,
        &dots,
        "après Silex + L, le champ n'est pas celui d'avant",
    )?;
    for _ in WRONG_PHRASE.chars() {
        machine.key("backspace")?;
    }
    let empty = machine.settled()?;
    let phrase = locked_with_the_phrase_shown(machine, dir, rig, &empty)?;
    all_said(machine, rig, &[])?;
    secret_not_said(machine, &phrase)
}

/// Volume ouvert par la vraie phrase (jamais montrée), « Changer la phrase… » :
/// la phrase fausse y est montrée, et Silex + L ferme cette fenêtre. À sa place,
/// la demande de la phrase, telle qu'au démarrage (`empty`), au point près.
fn locked_with_the_phrase_shown(
    machine: &mut Machine,
    dir: &Path,
    rig: &Rig,
    empty: &Picture,
) -> io::Result<String> {
    let phrase = test_phrase()?;
    type_text(machine, &phrase)?;
    machine.key("ret")?;
    machine.wait_for(KEYS_UNLOCKED, keys_timeout(rig))?;
    machine.wait_for(SETTINGS_REREAD, keys_timeout(rig))?;
    let open = changed_from(machine, empty)?;
    let dialog = dialog_box(empty, &open, rig)?;
    after_keys(machine, dir, &OPEN_SETTINGS, "5-reglages")?;
    after_keys(machine, dir, &OPEN_SECURITY, "5-securite")?;
    // Le premier bouton du panneau, « Changer la phrase… ».
    after_keys(machine, dir, &["ret", "ret"], "5-changer")?;
    type_text(machine, WRONG_PHRASE)?;
    let dots = machine.settled()?;
    save(dir, "5-points", &dots)?;
    let (shown, letters) = revealed(machine, dir, &dots, "5-montree")?;
    machine.key("meta_l-l")?;
    machine.wait_for(KEYS_LOCKED_ON_DEMAND, keys_timeout(rig))?;
    changed_from(machine, &shown)?;
    let locked = machine.settled()?;
    save(dir, "5-verrouille", &locked)?;
    check(locked.find(&letters).is_none(), || {
        "la phrase est encore montrée, le volume verrouillé".to_string()
    })?;
    let n = locked.changed_in(empty, dialog).unwrap_or(u64::MAX);
    check(n == 0, || {
        format!("verrouillé, la demande de la phrase diffère de {n} points de celle du démarrage")
    })?;
    Ok(phrase)
}

/// L'intérieur de la fenêtre du milieu de l'écran, qui est dans `with` et plus
/// dans `without`. Mesurée sur la ligne et la colonne du milieu : ailleurs, le
/// panneau et la bordure de la fenêtre qui reprend le clavier ont changé aussi.
fn dialog_box(with: &Picture, without: &Picture, rig: &Rig) -> io::Result<(u32, u32, u32, u32)> {
    let (left, x, y) = (PANEL * scale(rig), with.width / 2, with.height / 2);
    let changed = |area| {
        with.crop(area)
            .changed_box(&without.crop(area))
            .ok_or_else(|| refuse("la phrase juste n'a pas fermé la fenêtre".into()))
    };
    let across = changed((left, y, with.width, y + 1))?;
    let down = changed((x, 0, x + 1, with.height))?;
    let edge = EDGE * scale(rig);
    let area = (
        left + across.0 + edge,
        down.1 + edge,
        left + across.2 - edge,
        down.3 - edge,
    );
    check(area.2 > area.0 + 300 && area.3 > area.1 + 200, || {
        format!("{area:?} : pas la fenêtre de la phrase")
    })?;
    Ok(area)
}

/// Largeur du panneau, et bord d'une fenêtre, en unités de l'interface.
const PANEL: u32 = 56;
const EDGE: u32 = 8;
