//! La garde du moteur de rendu, contre un noyau simulé.

use std::cell::Cell;
use std::collections::BTreeSet;

use silex_pilotes::rendu::{
    ASK_CARD, ASK_END, ASK_ENGINE, CARD_NO, CARD_UNKNOWN, CARD_YES, END_DEAD, END_DYING,
    ENGINE_LATER, ENGINE_NEVER, ENGINE_READY, REFUSED, ended_bit,
};
use silex_rendu::{CARD_WAIT_MS, Engine, Keeper, Kernel, LAUNCHES, WINDOW_MS};

#[derive(Default)]
struct Fake {
    now: Cell<u64>,
    card: Option<bool>,
    next: u64,
    launched: usize,
    refuse: bool,
    /// Processus morts et démontés.
    dead: BTreeSet<u64>,
    /// Un processus tué ne meurt pas tout de suite.
    stubborn: bool,
    kills: usize,
    /// Poignées ouvertes ici.
    open: BTreeSet<u64>,
    notified: Vec<(u64, u64)>,
}

impl Fake {
    fn with_card() -> Self {
        Self {
            card: Some(true),
            ..Self::default()
        }
    }
    fn handle(&mut self) -> u64 {
        self.next += 1;
        self.open.insert(self.next);
        self.next
    }
}

impl Kernel for Fake {
    fn now(&self) -> u64 {
        self.now.get()
    }
    fn card(&mut self) -> Option<bool> {
        self.card
    }
    fn launch(&mut self) -> Option<Engine> {
        if self.refuse {
            return None;
        }
        self.launched += 1;
        Some(Engine {
            process: self.handle(),
            endpoint: self.handle(),
        })
    }
    fn gone(&mut self, process: u64) -> bool {
        self.dead.contains(&process)
    }
    fn kill(&mut self, process: u64) -> bool {
        self.kills += 1;
        if !self.stubborn {
            self.dead.insert(process);
        }
        self.gone(process)
    }
    fn double(&mut self, endpoint: u64) -> Option<u64> {
        assert!(self.open.contains(&endpoint));
        Some(self.handle())
    }
    fn notify(&mut self, note: u64, bits: u64) {
        self.notified.push((note, bits));
    }
    fn close(&mut self, handle: u64) {
        assert!(
            self.open.remove(&handle),
            "poignée {handle} fermée deux fois"
        );
    }
}

fn ask(keeper: &mut Keeper, kernel: &mut Fake) -> (u64, u64, Option<u64>) {
    let note = kernel.handle();
    let (words, handle) = keeper.serve(kernel, [ASK_ENGINE, 0, 0, 0], Some(note));
    // Partie avec la réponse.
    if let Some(handle) = handle {
        kernel.open.remove(&handle);
    }
    (words[0], words[1], handle)
}

fn card(keeper: &mut Keeper, kernel: &mut Fake) -> u64 {
    keeper.serve(kernel, [ASK_CARD, 0, 0, 0], None).0[0]
}

fn end(keeper: &mut Keeper, kernel: &mut Fake) -> u64 {
    keeper.serve(kernel, [ASK_END, 0, 0, 0], None).0[0]
}

#[test]
fn the_card_is_looked_for_until_it_answers_or_time_runs_out() {
    let mut kernel = Fake::default();
    let mut keeper = Keeper::new(0, true);
    assert_eq!(card(&mut keeper, &mut kernel), CARD_UNKNOWN);
    assert!(keeper.deadline(0).is_some());
    assert_eq!(ask(&mut keeper, &mut kernel).0, ENGINE_LATER);
    kernel.now.set(CARD_WAIT_MS);
    assert_eq!(card(&mut keeper, &mut kernel), CARD_NO);
    assert_eq!(keeper.deadline(0), None);
    // Trop tard : la réponse ne change plus.
    kernel.card = Some(true);
    assert_eq!(card(&mut keeper, &mut kernel), CARD_NO);
    assert_eq!(ask(&mut keeper, &mut kernel).0, ENGINE_NEVER);
    assert_eq!((kernel.launched, kernel.open.len()), (0, 0));
}

#[test]
fn an_image_without_the_engine_has_no_card() {
    let mut kernel = Fake::with_card();
    let mut keeper = Keeper::new(0, false);
    assert_eq!(card(&mut keeper, &mut kernel), CARD_NO);
    assert_eq!(keeper.deadline(0), None);
}

#[test]
fn nothing_is_launched_before_it_is_asked_and_one_engine_serves_every_ask() {
    let mut kernel = Fake::with_card();
    let mut keeper = Keeper::new(0, true);
    assert_eq!(card(&mut keeper, &mut kernel), CARD_YES);
    assert_eq!(kernel.launched, 0);
    let (status, generation, handle) = ask(&mut keeper, &mut kernel);
    assert_eq!((status, generation), (ENGINE_READY, 1));
    assert!(handle.is_some());
    // Une réponse perdue se redemande : le même moteur, une autre poignée.
    let again = ask(&mut keeper, &mut kernel);
    assert_eq!((again.0, again.1), (ENGINE_READY, 1));
    assert_ne!(again.2, handle);
    assert_eq!(kernel.launched, 1);
    // Processus, point d'appel, et la seule dernière notification.
    assert_eq!(kernel.open.len(), 3);
}

#[test]
fn its_death_is_told_and_only_a_new_ask_brings_another() {
    let mut kernel = Fake::with_card();
    let mut keeper = Keeper::new(0, true);
    ask(&mut keeper, &mut kernel);
    kernel.dead.insert(2);
    keeper.tick(&mut kernel);
    assert_eq!(kernel.notified, [(1, ended_bit(1))]);
    assert!(kernel.open.is_empty(), "{:?}", kernel.open);
    keeper.tick(&mut kernel);
    assert_eq!(kernel.launched, 1);
    assert_eq!(ask(&mut keeper, &mut kernel).1, 2);
    assert_eq!(kernel.launched, 2);
}

#[test]
fn a_killed_engine_is_never_joined_by_another_before_it_is_dead() {
    let mut kernel = Fake::with_card();
    kernel.stubborn = true;
    let mut keeper = Keeper::new(0, true);
    ask(&mut keeper, &mut kernel);
    assert_eq!(end(&mut keeper, &mut kernel), END_DYING);
    assert!(keeper.deadline(0).is_some());
    assert_eq!(ask(&mut keeper, &mut kernel).0, ENGINE_LATER);
    assert_eq!(kernel.launched, 1);
    assert!(kernel.notified.is_empty());
    // Redemandé au noyau à chaque réveil, sans que le bureau le refasse.
    kernel.stubborn = false;
    keeper.tick(&mut kernel);
    assert_eq!(kernel.notified.len(), 1);
    assert_eq!(end(&mut keeper, &mut kernel), END_DEAD);
    assert_eq!(keeper.deadline(0), None);
    assert!(kernel.open.is_empty());
}

#[test]
fn no_engine_to_kill_is_a_dead_engine() {
    let mut kernel = Fake::with_card();
    let mut keeper = Keeper::new(0, true);
    assert_eq!(end(&mut keeper, &mut kernel), END_DEAD);
    assert_eq!(kernel.kills, 0);
}

#[test]
fn too_many_launches_are_refused_until_the_window_has_passed() {
    let mut kernel = Fake::with_card();
    let mut keeper = Keeper::new(0, true);
    for n in 0..LAUNCHES as u64 {
        kernel.now.set(n * 1000);
        assert_eq!(ask(&mut keeper, &mut kernel).0, ENGINE_READY);
        assert_eq!(end(&mut keeper, &mut kernel), END_DEAD);
    }
    assert_eq!(ask(&mut keeper, &mut kernel).0, ENGINE_NEVER);
    kernel.now.set(WINDOW_MS - 1);
    assert_eq!(ask(&mut keeper, &mut kernel).0, ENGINE_NEVER);
    kernel.now.set(WINDOW_MS);
    assert_eq!(ask(&mut keeper, &mut kernel).0, ENGINE_READY);
    end(&mut keeper, &mut kernel);
    // Une seule place s'est libérée.
    assert_eq!(ask(&mut keeper, &mut kernel).0, ENGINE_NEVER);
    assert!(kernel.open.is_empty());
}

#[test]
fn a_launch_the_kernel_refuses_leaves_nothing_and_counts() {
    let mut kernel = Fake::with_card();
    kernel.refuse = true;
    let mut keeper = Keeper::new(0, true);
    for _ in 0..LAUNCHES {
        assert_eq!(ask(&mut keeper, &mut kernel).0, ENGINE_NEVER);
    }
    kernel.refuse = false;
    assert_eq!(ask(&mut keeper, &mut kernel).0, ENGINE_NEVER);
    assert!(kernel.open.is_empty());
}

#[test]
fn a_malformed_request_is_refused_and_its_handle_closed() {
    let mut kernel = Fake::with_card();
    let mut keeper = Keeper::new(0, true);
    let note = kernel.handle();
    for (words, note) in [
        ([ASK_CARD, 0, 0, 0], Some(note)),
        ([ASK_ENGINE, 0, 0, 0], None),
        ([ASK_END, 1, 0, 0], None),
        ([9, 0, 0, 0], None),
    ] {
        let (words, handle) = keeper.serve(&mut kernel, words, note);
        assert_eq!((words, handle), ([REFUSED, 0, 0, 0], None));
    }
    assert!(kernel.open.is_empty());
    assert_eq!((kernel.launched, kernel.kills), (0, 0));
}
