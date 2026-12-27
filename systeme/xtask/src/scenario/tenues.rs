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
/// Une touche tenue : combien de temps, relâchement compris, et combien de fois
/// un clavier PS/2 l'a répétée (ou l'aurait fait, en USB).
struct Held {
    lasted: Duration,
    repeats: u32,
}

impl Held {
    /// Lettres écrites, au moins et au plus. Le bureau en répète une toutes les
    /// 40 ms après 500, comptées ici sur la durée vraie : un hôte lent à relâcher
    /// n'en fait pas trop. Celles du PS/2 en plus dépasseraient le plus ; celles
    /// du PS/2 seul n'atteindraient pas le moins. Sans KVM, le bureau en saute
    /// et le moins (huit) dit seulement que la touche se répète.
    fn letters(&self, rig: &Rig) -> std::ops::RangeInclusive<u32> {
        let ms = self.lasted.as_millis().saturating_sub(500);
        let most = 4 + u32::try_from(ms / 40).unwrap_or(u32::MAX - 4);
        let fewest = if rig.accelerated() {
            self.repeats + 4
        } else {
            8
        };
        fewest..=most
    }
}

/// Écrans à voir au moins pendant qu'une touche est tenue.
const WATCHED: usize = 5;
/// Répétitions d'un PS/2 à envoyer au moins pendant ce temps (onze attendues).
const FEWEST_REPEATS: u32 = 5;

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
/// le fait (un PS/2 répète l'appui). `look` regarde l'écran entre-temps, s'il le
/// faut : une capture retarde ce que l'on envoie.
fn keep(
    rig: &Rig,
    keyboard: &mut Keyboard,
    key: &str,
    mut look: impl FnMut() -> io::Result<()>,
) -> io::Result<u32> {
    let mut typematic = Typematic::new();
    let mut repeats = 0;
    let start = Instant::now();
    while start.elapsed() < HELD {
        if typematic.due(start.elapsed()) {
            repeats += 1;
            if !rig.usb {
                keyboard.down(key)?;
            }
        }
        look()?;
    }
    check(repeats >= FEWEST_REPEATS, || {
        format!("{key} tenue : {repeats} répétitions, trop peu pour juger")
    })?;
    Ok(repeats)
}

/// Presse `key`, la tient et la relâche ; puis l'écran au repos, changé depuis
/// l'appui. Avec `watch`, chaque écran vu pendant ce temps est jugé.
fn hold(
    machine: &mut Machine,
    dir: &Path,
    rig: &Rig,
    key: &str,
    name: &str,
    watch: Option<&mut Watch<'_>>,
) -> io::Result<(Held, Picture)> {
    let before = machine.settled()?;
    let mut keyboard = machine.keyboard()?;
    let start = Instant::now();
    keyboard.down(key)?;
    let repeats = match watch {
        Some(watch) => keep(rig, &mut keyboard, key, || {
            watch.look(machine.screenshot()?);
            Ok(())
        })?,
        None => keep(rig, &mut keyboard, key, || {
            sleep(Duration::from_millis(5));
            Ok(())
        })?,
    };
    keyboard.up(key)?;
    let lasted = start.elapsed();
    let picture = changed_from(machine, &before)?;
    save(dir, name, &picture)?;
    Ok((Held { lasted, repeats }, picture))
}

/// Les écrans vus pendant qu'une touche est tenue, jugés au fil de l'eau : une
/// fois `expected` paru, aucun ne doit en différer. Juger le dernier seul
/// laisserait passer une question ouverte et fermée un nombre pair de fois.
struct Watch<'a> {
    expected: &'a Picture,
    /// Vus depuis que `expected` a paru, lui compris.
    seen: usize,
    moved: usize,
    /// Le premier qui en diffère, pour comprendre.
    odd: Option<Picture>,
}

impl<'a> Watch<'a> {
    const fn new(expected: &'a Picture) -> Self {
        Self {
            expected,
            seen: 0,
            moved: 0,
            odd: None,
        }
    }

    fn look(&mut self, picture: Picture) {
        let same = picture == *self.expected;
        if self.seen == 0 && !same {
            return;
        }
        self.seen += 1;
        if !same {
            self.moved += 1;
            self.odd.get_or_insert(picture);
        }
    }

    fn judge(&self, dir: &Path, why: &str) -> io::Result<()> {
        if let Some(odd) = &self.odd {
            save(dir, "ecran-qui-a-change", odd)?;
        }
        let Self { seen, moved, .. } = self;
        check(*seen >= WATCHED, || {
            format!("{why} : {seen} écrans vus depuis celui attendu, trop peu pour juger")
        })?;
        check(*moved == 0, || {
            format!("{why} : {moved} écrans sur {seen} ont changé")
        })
    }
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
    let (held, _) = hold(machine, dir, rig, "x", "1-lettre-tenue", None)?;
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
    let expected = held.letters(rig);
    check(high <= h && expected.contains(&letters), || {
        format!(
            "tenue {:?}, la touche a écrit {letters} lettres ({expected:?} attendues) sur {high} points de haut",
            held.lasted
        )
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
    keep(rig, &mut keyboard, "x", || {
        sleep(Duration::from_millis(5));
        Ok(())
    })?;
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
    let mut watch = Watch::new(&first);
    keep(rig, &mut keyboard, "tab", || {
        watch.look(machine.screenshot()?);
        Ok(())
    })?;
    watch.judge(dir, "Tab tenu dans le sélecteur")?;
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
    let mut watch = Watch::new(&asked);
    let (_, held) = hold(
        machine,
        dir,
        rig,
        "delete",
        "4-suppr-tenu",
        Some(&mut watch),
    )?;
    watch.judge(dir, "Suppr tenu devant sa question")?;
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
    let mut watch = Watch::new(&asked);
    let (_, held) = hold(machine, dir, rig, "ret", "5-entree-tenue", Some(&mut watch))?;
    watch.judge(dir, "Entrée tenue devant « Remplacer »")?;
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
    hold(machine, dir, rig, "delete", "6-suppr-tenu", None)?;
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

#[cfg(test)]
mod tests {
    use super::{Duration, Held, Rig, Watch};
    use crate::picture::Picture;

    /// Le compte sépare le bureau seul du PS/2 seul et des deux, que l'hôte
    /// relâche à l'heure ou tard.
    #[test]
    fn letters_tell_who_repeats() {
        let rig = Rig {
            kvm: false,
            ..Rig::DEFAULT
        };
        for ms in [1500, 1850, 2500] {
            let held = Held {
                lasted: Duration::from_millis(ms),
                repeats: u32::try_from((ms - 500) / 92 + 1).unwrap(),
            };
            let desktop = u32::try_from((ms - 500) / 40 + 2).unwrap();
            let expected = held.letters(&rig);
            assert!(expected.contains(&desktop), "{ms} ms");
            assert!(!expected.contains(&(desktop + held.repeats)), "{ms} ms");
            assert!(desktop > held.repeats + 4, "{ms} ms");
        }
    }

    /// Seuls comptent les écrans vus depuis celui qu'on attend.
    #[test]
    fn a_screen_that_moves_is_told() {
        let plain = |v: u8| Picture {
            width: 1,
            height: 1,
            rgb: vec![v; 3],
        };
        let expected = plain(1);
        let mut watch = Watch::new(&expected);
        for v in [0, 1, 1, 2, 1] {
            watch.look(plain(v));
        }
        assert_eq!((watch.seen, watch.moved), (4, 1));
        assert_eq!(watch.odd, Some(plain(2)));
    }
}
