//! Les fenêtres de Terminal devant un faux noyau : le bureau d'un côté, le
//! shell et ses enfants de l'autre, par leurs protocoles.

use gres_pty::bits;
use gres_pty::wire::{self, FRAME_MAX, Join, PROTOCOL};
use silex_pilotes::shell::{Refusal, Reply, Request, SHELL_LABEL, Size, Volume};
use silex_terminal::{Kernel, OUTPUT_KEPT, PTY, RETRY_MS, Terminals, WINDOWS};

/// L'étiquette que pose `init` sur la poignée du bureau (son rang).
const DESK: u64 = 11;
const SIZE: Size = Size { cols: 80, rows: 24 };

#[derive(Default)]
struct Fake {
    /// Étiquette de base de chaque shell lancé ; sa poignée est `100 + i`.
    launched: Vec<u64>,
    /// Les fichiers demandés pour chacun.
    volumes: Vec<Volume>,
    refuse: Option<Refusal>,
    finished: Vec<u64>,
    /// Processus que [`Kernel::end`] a dits morts.
    ended: Vec<u64>,
    /// Tous ceux qu'on lui a demandé d'arrêter.
    asked: Vec<u64>,
    /// Le noyau refuse de tuer, ou la mort tarde.
    immortal: bool,
    /// L'heure, et ce que coûte un essai d'arrêt manqué.
    clock: u64,
    slow: u64,
    /// Un enfant du shell lui survit.
    orphaned: bool,
    /// Étiquettes des poignées données ; sa poignée est `1000 + i`.
    given: Vec<u64>,
    refuse_handles: bool,
    notified: Vec<(u64, u64)>,
    closed: Vec<u64>,
    revoked: Vec<(u64, u64)>,
}

impl Kernel for Fake {
    fn launch(&mut self, base: u64, volume: Volume) -> Result<u64, Refusal> {
        if let Some(why) = self.refuse {
            return Err(why);
        }
        self.launched.push(base);
        self.volumes.push(volume);
        Ok(99 + self.launched.len() as u64)
    }
    fn ended(&mut self, process: u64) -> bool {
        self.finished.contains(&process)
    }
    fn now(&self) -> u64 {
        self.clock
    }
    fn gone(&mut self, process: u64) -> bool {
        !self.orphaned && self.ended(process)
            || (!self.immortal && !self.orphaned && self.asked.contains(&process))
    }
    fn end(&mut self, process: u64) -> bool {
        self.asked.push(process);
        let dead = !self.orphaned && (!self.immortal || self.ended(process));
        if dead {
            self.ended.push(process);
        } else {
            self.clock += self.slow;
        }
        dead
    }
    fn handle(&mut self, tag: u64) -> Option<u64> {
        if self.refuse_handles {
            return None;
        }
        self.given.push(tag);
        Some(999 + self.given.len() as u64)
    }
    fn notify(&mut self, note: u64, bits: u64) {
        self.notified.push((note, bits));
    }
    fn close(&mut self, handle: u64) {
        self.closed.push(handle);
    }
    fn revoke(&mut self, mask: u64, value: u64) {
        self.revoked.push((mask, value));
    }
}

impl Fake {
    /// La poignée d'étiquette `tag` a été révoquée.
    fn is_revoked(&self, tag: u64) -> bool {
        self.revoked
            .iter()
            .any(|(mask, value)| tag & mask == *value)
    }
}

/// La réponse du service à une demande du bureau.
fn desk(terminals: &mut Terminals, kernel: &mut Fake, now: u64, request: Request<'_>) -> Vec<u8> {
    let (mut frame, mut out) = (Vec::new(), Vec::new());
    request.encode(&mut frame);
    let given = terminals.serve(kernel, DESK, SHELL_LABEL, &frame, None, now, &mut out);
    assert!(given.is_none());
    out
}

fn open(terminals: &mut Terminals, kernel: &mut Fake) -> u32 {
    let out = desk(terminals, kernel, 0, Request::Open(SIZE, Volume::Partition));
    match Reply::decode(&out) {
        Some(Reply::Opened(id)) => id,
        other => panic!("{other:?}"),
    }
}

/// Ce que la fenêtre affiche, et si elle a fini.
fn screen(
    terminals: &mut Terminals,
    kernel: &mut Fake,
    window: u32,
    keys: &[u8],
) -> (Vec<u8>, bool) {
    let mut shown = Vec::new();
    let mut keys = keys;
    loop {
        let out = desk(terminals, kernel, 0, Request::Exchange { window, keys });
        keys = b"";
        match Reply::decode(&out) {
            Some(Reply::Output { ended, more, bytes }) => {
                shown.extend_from_slice(bytes);
                if !more {
                    return (shown, ended);
                }
            }
            other => panic!("{other:?}"),
        }
    }
}

/// Une demande du shell par la poignée d'étiquette `tag`.
fn pty(
    terminals: &mut Terminals,
    kernel: &mut Fake,
    tag: u64,
    request: wire::Request<'_>,
    note: Option<u64>,
) -> (Vec<u8>, Option<u64>) {
    let mut frame = [0; FRAME_MAX];
    let len = request.encode(&mut frame).unwrap();
    let mut out = Vec::new();
    let given = terminals.serve(kernel, tag, PROTOCOL, &frame[..len], note, 0, &mut out);
    let handle = given.map(|given| {
        let tag = *kernel.given.last().unwrap();
        terminals.replied(kernel, given, true);
        tag
    });
    (out, handle)
}

/// Inscrit le shell de la dernière fenêtre ouverte, notifié par `note` ;
/// rend son étiquette.
fn attach(terminals: &mut Terminals, kernel: &mut Fake, note: u64) -> u64 {
    let base = *kernel.launched.last().unwrap();
    pty(
        terminals,
        kernel,
        base,
        wire::Request::Attach(Join::Own),
        Some(note),
    )
    .1
    .expect("shell inscrit")
}

#[test]
fn what_is_typed_reaches_the_shell_and_what_it_writes_the_window() {
    let (mut terminals, mut kernel) = (Terminals::new(), Fake::default());
    let window = open(&mut terminals, &mut kernel);
    let shell = attach(&mut terminals, &mut kernel, 7);
    let (out, _) = pty(
        &mut terminals,
        &mut kernel,
        shell,
        wire::Request::Write(b"silex$ "),
        None,
    );
    assert_eq!(wire::Reply::decode(&out), Ok(wire::Reply::Written(7)));
    let (out, _) = pty(
        &mut terminals,
        &mut kernel,
        shell,
        wire::Request::Read(100),
        None,
    );
    assert_eq!(wire::Reply::decode(&out), Ok(wire::Reply::Wait));
    let (shown, ended) = screen(&mut terminals, &mut kernel, window, b"echo\r");
    assert!(shown.starts_with(b"silex$ echo"), "{shown:?}");
    assert!(!ended);
    assert!(kernel.notified.contains(&(7, bits::READY)));
    let (out, _) = pty(
        &mut terminals,
        &mut kernel,
        shell,
        wire::Request::Read(100),
        None,
    );
    assert_eq!(wire::Reply::decode(&out), Ok(wire::Reply::Data(b"echo\n")));
}

#[test]
fn control_c_and_a_new_size_are_signalled_to_the_shell() {
    let (mut terminals, mut kernel) = (Terminals::new(), Fake::default());
    let window = open(&mut terminals, &mut kernel);
    attach(&mut terminals, &mut kernel, 7);
    screen(&mut terminals, &mut kernel, window, b"\x03");
    assert!(
        kernel
            .notified
            .iter()
            .any(|(n, b)| *n == 7 && b & bits::INT != 0)
    );
    let size = Size {
        cols: 120,
        rows: 40,
    };
    let out = desk(
        &mut terminals,
        &mut kernel,
        0,
        Request::Resize { window, size },
    );
    assert_eq!(Reply::decode(&out), Some(Reply::Done));
    assert!(
        kernel
            .notified
            .iter()
            .any(|(n, b)| *n == 7 && b & bits::WINCH != 0)
    );
}

/// Un programme du terminal n'est pas le bureau : il n'ouvre ni ne ferme de
/// fenêtre et n'écrit dans aucune autre que la sienne ; et le bureau n'est
/// pas un client du pseudo-terminal.
#[test]
fn each_side_speaks_only_its_protocol_and_only_in_its_window() {
    let (mut terminals, mut kernel) = (Terminals::new(), Fake::default());
    let first = open(&mut terminals, &mut kernel);
    let shell = attach(&mut terminals, &mut kernel, 7);
    let second = open(&mut terminals, &mut kernel);
    let (mut frame, mut out) = (Vec::new(), Vec::new());
    for request in [
        Request::Open(SIZE, Volume::Partition),
        Request::Close(second),
    ] {
        request.encode(&mut frame);
        assert!(
            terminals
                .serve(&mut kernel, shell, SHELL_LABEL, &frame, None, 0, &mut out)
                .is_none()
        );
        assert_eq!(
            wire::Reply::decode(&out),
            Ok(wire::Reply::Refused(wire::Refusal::BadRequest))
        );
    }
    assert_eq!(kernel.launched.len(), 2);
    pty(
        &mut terminals,
        &mut kernel,
        shell,
        wire::Request::Write(b"un"),
        None,
    );
    assert_eq!(screen(&mut terminals, &mut kernel, second, b"").0, b"");
    assert_eq!(screen(&mut terminals, &mut kernel, first, b"").0, b"un");
    // Le bureau, sous le protocole du pseudo-terminal.
    let mut bytes = [0; FRAME_MAX];
    let len = wire::Request::Write(b"x").encode(&mut bytes).unwrap();
    assert!(
        terminals
            .serve(
                &mut kernel,
                DESK,
                PROTOCOL,
                &bytes[..len],
                Some(55),
                0,
                &mut out
            )
            .is_none()
    );
    assert_eq!(
        Reply::decode(&out),
        Some(Reply::Refused(Refusal::BadRequest))
    );
    assert!(kernel.closed.contains(&55), "poignée inattendue fermée");
    // Une étiquette de pseudo-terminal qui n'est ni la base ni un client.
    let (out, handle) = pty(
        &mut terminals,
        &mut kernel,
        PTY | 5,
        wire::Request::Attach(Join::Own),
        Some(56),
    );
    assert!(out.is_empty() && handle.is_none());
    assert!(kernel.closed.contains(&56));
}

#[test]
fn the_base_handle_attaches_the_shell_once_then_is_revoked() {
    let (mut terminals, mut kernel) = (Terminals::new(), Fake::default());
    open(&mut terminals, &mut kernel);
    let base = kernel.launched[0];
    let shell = attach(&mut terminals, &mut kernel, 7);
    assert!(kernel.is_revoked(base) && !kernel.is_revoked(shell));
    let (_, again) = pty(
        &mut terminals,
        &mut kernel,
        base,
        wire::Request::Attach(Join::Own),
        Some(8),
    );
    assert_eq!(again, None);
    assert!(kernel.closed.contains(&8));
}

#[test]
fn a_shell_that_ends_leaves_its_last_words_then_ends_the_window() {
    let (mut terminals, mut kernel) = (Terminals::new(), Fake::default());
    let window = open(&mut terminals, &mut kernel);
    let shell = attach(&mut terminals, &mut kernel, 7);
    let long = [b'x'; 200];
    for _ in 0..2 {
        pty(
            &mut terminals,
            &mut kernel,
            shell,
            wire::Request::Write(&long),
            None,
        );
    }
    kernel.finished.push(100);
    terminals.tick(&mut kernel, 1);
    assert_eq!(kernel.ended, [100]);
    let first = desk(
        &mut terminals,
        &mut kernel,
        1,
        Request::Exchange { window, keys: b"" },
    );
    assert!(matches!(
        Reply::decode(&first),
        Some(Reply::Output {
            ended: false,
            more: true,
            ..
        })
    ));
    let (rest, ended) = screen(&mut terminals, &mut kernel, window, b"");
    assert!(ended && rest.len() < 400);
    assert!(kernel.is_revoked(shell));
}

#[test]
fn a_closed_window_kills_its_shell_at_once() {
    let (mut terminals, mut kernel) = (Terminals::new(), Fake::default());
    let window = open(&mut terminals, &mut kernel);
    let shell = attach(&mut terminals, &mut kernel, 7);
    let out = desk(&mut terminals, &mut kernel, 10, Request::Close(window));
    assert_eq!(Reply::decode(&out), Some(Reply::Done));
    assert_eq!(kernel.ended, [100]);
    assert!(kernel.closed.contains(&7) && kernel.is_revoked(shell));
    assert_eq!(terminals.deadline(), None);
    for request in [
        Request::Exchange { window, keys: b"" },
        Request::Close(window),
    ] {
        let out = desk(&mut terminals, &mut kernel, 11, request);
        assert_eq!(Reply::decode(&out), Some(Reply::Refused(Refusal::Unknown)));
    }
}

/// Un shell que le noyau n'a pas tué, ou qui tarde à mourir : la fermeture
/// n'est pas dite faite, sa place ne ressert pas, rien de lui n'atteint plus
/// une fenêtre, et l'arrêt est redemandé jusqu'à sa mort.
#[test]
fn a_close_is_done_only_once_the_shell_is_dead() {
    let (mut terminals, mut kernel) = (Terminals::new(), Fake::default());
    let window = open(&mut terminals, &mut kernel);
    let shell = attach(&mut terminals, &mut kernel, 7);
    let other = open(&mut terminals, &mut kernel);
    kernel.immortal = true;
    let alive = Some(Reply::Refused(Refusal::Alive));
    for _ in 0..2 {
        let out = desk(&mut terminals, &mut kernel, 10, Request::Close(window));
        assert_eq!(Reply::decode(&out), alive);
    }
    assert_eq!(kernel.asked, [100], "une fois jusqu'à l'échéance");
    assert!(kernel.is_revoked(shell) && kernel.closed.contains(&7));
    let write = wire::Request::Write(b"secret");
    let (out, _) = pty(&mut terminals, &mut kernel, shell, write, None);
    assert!(out.is_empty(), "plus de pseudo-terminal");
    let read = Request::Exchange { window, keys: b"" };
    let out = desk(&mut terminals, &mut kernel, 10, read);
    assert_eq!(Reply::decode(&out), Some(Reply::Refused(Refusal::Unknown)));
    let out = desk(
        &mut terminals,
        &mut kernel,
        10,
        Request::Open(SIZE, Volume::Partition),
    );
    assert_eq!(Reply::decode(&out), alive);
    assert!(kernel.ended.is_empty() && kernel.launched.len() == 2);

    assert_eq!(terminals.deadline(), Some(10 + RETRY_MS));
    let asked = kernel.asked.len();
    terminals.tick(&mut kernel, 10 + RETRY_MS - 1);
    assert_eq!(kernel.asked.len(), asked);
    terminals.tick(&mut kernel, 10 + RETRY_MS);
    assert_eq!(kernel.asked.len(), asked + 1);
    assert_eq!(terminals.deadline(), Some(10 + 2 * RETRY_MS));
    // Sa mort arrive : récolté sans attendre l'échéance.
    kernel.finished.push(100);
    terminals.tick(&mut kernel, 11 + RETRY_MS);
    assert_eq!(
        (kernel.ended.as_slice(), terminals.deadline()),
        (&[100][..], None)
    );
    let out = desk(&mut terminals, &mut kernel, 12, Request::Close(window));
    assert_eq!(Reply::decode(&out), Some(Reply::Refused(Refusal::Unknown)));
    screen(&mut terminals, &mut kernel, other, b"");
    open(&mut terminals, &mut kernel);
}

/// Le bureau a cessé d'attendre l'ouverture : la fenêtre, dont il ne saura
/// jamais le numéro, ne garde ni shell ni place. Une autre réponse perdue,
/// ou celle d'un programme du terminal, ne ferme rien.
#[test]
fn a_window_whose_opening_was_not_heard_is_undone() {
    let (mut terminals, mut kernel) = (Terminals::numbered_from(41), Fake::default());
    let kept = open(&mut terminals, &mut kernel);
    assert_eq!(kept, 42);
    let out = desk(
        &mut terminals,
        &mut kernel,
        0,
        Request::Open(SIZE, Volume::Partition),
    );
    terminals.undelivered(&mut kernel, PTY | 1, &out, 5);
    let mut done = Vec::new();
    Reply::Done.encode(&mut done);
    terminals.undelivered(&mut kernel, DESK, &done, 5);
    assert_eq!(terminals.deadline(), None);
    terminals.undelivered(&mut kernel, DESK, &out, 5);
    assert_eq!(kernel.ended, [101]);
    screen(&mut terminals, &mut kernel, kept, b"");
    open(&mut terminals, &mut kernel);
}

/// Pas plus de fenêtres que le quota n'en paie ; une fenêtre fermée laisse
/// sa place à la suivante, tout de suite.
#[test]
fn windows_are_bounded_and_a_closing_one_gives_its_place() {
    let (mut terminals, mut kernel) = (Terminals::new(), Fake::default());
    let windows: Vec<u32> = (0..WINDOWS)
        .map(|_| open(&mut terminals, &mut kernel))
        .collect();
    let out = desk(
        &mut terminals,
        &mut kernel,
        0,
        Request::Open(SIZE, Volume::Partition),
    );
    assert_eq!(Reply::decode(&out), Some(Reply::Refused(Refusal::Full)));
    desk(&mut terminals, &mut kernel, 0, Request::Close(windows[0]));
    let again = open(&mut terminals, &mut kernel);
    assert!(!windows.contains(&again));
    assert_eq!(kernel.ended, [100]);
    assert!(kernel.is_revoked(kernel.launched[0]));
}

#[test]
fn a_refused_launch_is_said_and_keeps_no_window() {
    let (mut terminals, mut kernel) = (Terminals::new(), Fake::default());
    for why in [Refusal::NoShell, Refusal::Launch] {
        kernel.refuse = Some(why);
        for _ in 0..=WINDOWS {
            let out = desk(
                &mut terminals,
                &mut kernel,
                0,
                Request::Open(SIZE, Volume::Partition),
            );
            assert_eq!(Reply::decode(&out), Some(Reply::Refused(why)));
        }
    }
}

/// Une poignée qui n'a pas pu être donnée ne laisse pas de client fantôme :
/// un terminal sans shell inscrit est fermé.
#[test]
fn a_handle_that_could_not_be_given_undoes_the_attach() {
    let (mut terminals, mut kernel) = (Terminals::new(), Fake::default());
    open(&mut terminals, &mut kernel);
    kernel.refuse_handles = true;
    let base = kernel.launched[0];
    let (out, handle) = pty(
        &mut terminals,
        &mut kernel,
        base,
        wire::Request::Attach(Join::Own),
        Some(7),
    );
    assert!(out.is_empty() && handle.is_none());
    assert!(kernel.closed.contains(&7));

    kernel.refuse_handles = false;
    open(&mut terminals, &mut kernel);
    let base = kernel.launched[1];
    let mut frame = [0; FRAME_MAX];
    let len = wire::Request::Attach(Join::Own).encode(&mut frame).unwrap();
    let mut out = Vec::new();
    let given = terminals
        .serve(
            &mut kernel,
            base,
            PROTOCOL,
            &frame[..len],
            Some(8),
            0,
            &mut out,
        )
        .unwrap();
    let handle = given.handle;
    terminals.replied(&mut kernel, given, false);
    assert!(kernel.closed.contains(&handle) && kernel.closed.contains(&8));
}

#[test]
fn an_endless_output_is_bounded_and_the_loss_is_said() {
    let (mut terminals, mut kernel) = (Terminals::new(), Fake::default());
    let window = open(&mut terminals, &mut kernel);
    let shell = attach(&mut terminals, &mut kernel, 7);
    for _ in 0..OUTPUT_KEPT / 200 + 10 {
        pty(
            &mut terminals,
            &mut kernel,
            shell,
            wire::Request::Write(&[b'y'; 200]),
            None,
        );
    }
    let (shown, _) = screen(&mut terminals, &mut kernel, window, b"");
    let text = String::from_utf8(shown).unwrap();
    assert_eq!(text.matches("le début est perdu").count(), 1);
    assert!(text.len() <= OUTPUT_KEPT + 100);
}

/// Tout fermer tue aussi les shells dont le bureau ne sait rien ; dit fait
/// une fois le dernier mort seulement. Chaque shell reçoit les fichiers que
/// le bureau a dits.
#[test]
fn closing_all_is_done_once_every_shell_is_dead() {
    let (mut terminals, mut kernel) = (Terminals::new(), Fake::default());
    open(&mut terminals, &mut kernel);
    let memory = Request::Open(SIZE, Volume::Memory);
    desk(&mut terminals, &mut kernel, 0, memory);
    assert_eq!(kernel.volumes, [Volume::Partition, Volume::Memory]);
    kernel.immortal = true;
    kernel.finished.push(100);
    let out = desk(&mut terminals, &mut kernel, 1, Request::CloseAll);
    assert_eq!(Reply::decode(&out), Some(Reply::Refused(Refusal::Alive)));
    assert_eq!(kernel.ended, [100]);
    kernel.immortal = false;
    for _ in 0..2 {
        let out = desk(&mut terminals, &mut kernel, 2, Request::CloseAll);
        assert_eq!(Reply::decode(&out), Some(Reply::Done));
    }
    assert_eq!(kernel.ended, [100, 101]);
}

/// Relecture de Silex 0.50.0 (codex, m3) : fermer un shell qui ne meurt pas
/// coûte au noyau une attente. Tout fermer, redemandé quatre fois par seconde,
/// et chaque tour de service ne la refont qu'à l'échéance ; sa mort est
/// constatée avant, sans attendre.
#[test]
fn a_shell_that_will_not_die_is_asked_again_only_when_due() {
    let (mut terminals, mut kernel) = (Terminals::new(), Fake::default());
    open(&mut terminals, &mut kernel);
    kernel.immortal = true;
    let alive = Some(Reply::Refused(Refusal::Alive));
    for now in [10, 11, 260, 9 + RETRY_MS] {
        let out = desk(&mut terminals, &mut kernel, now, Request::CloseAll);
        assert_eq!(Reply::decode(&out), alive);
        terminals.tick(&mut kernel, now);
    }
    assert_eq!(kernel.asked, [100]);
    let out = desk(
        &mut terminals,
        &mut kernel,
        10 + RETRY_MS,
        Request::CloseAll,
    );
    assert_eq!(Reply::decode(&out), alive);
    assert_eq!(kernel.asked, [100, 100]);
    kernel.immortal = false;
    let out = desk(
        &mut terminals,
        &mut kernel,
        11 + RETRY_MS,
        Request::CloseAll,
    );
    assert_eq!(Reply::decode(&out), Some(Reply::Done));
}

/// Un shell sort de lui-même et laisse un enfant : ses notifications se ferment
/// avant qu'on le récolte, l'enfant est tué, et cela aussi n'est redemandé qu'à
/// l'échéance. La fenêtre se dit finie ensuite.
#[test]
fn a_child_left_behind_is_reaped_when_due() {
    let (mut terminals, mut kernel) = (Terminals::new(), Fake::default());
    let window = open(&mut terminals, &mut kernel);
    attach(&mut terminals, &mut kernel, 7);
    kernel.finished.push(100);
    kernel.orphaned = true;
    for now in [5, 6, 4 + RETRY_MS] {
        terminals.tick(&mut kernel, now);
        assert_eq!(kernel.asked, [100]);
        assert!(kernel.closed.contains(&7));
    }
    assert_eq!(terminals.deadline(), Some(5 + RETRY_MS));
    assert!(!screen(&mut terminals, &mut kernel, window, b"").1);
    kernel.orphaned = false;
    terminals.tick(&mut kernel, 6);
    assert_eq!(
        (kernel.ended.as_slice(), terminals.deadline()),
        (&[100][..], None)
    );
    assert!(screen(&mut terminals, &mut kernel, window, b"").1);
}

/// Relecture de Silex 0.50.0 (codex) : le shell sorti de lui-même laisse un
/// enfant, puis le bureau ferme tout. Une seule échéance, quel que soit le
/// chemin.
#[test]
fn closing_after_a_natural_end_keeps_the_same_deadline() {
    let (mut terminals, mut kernel) = (Terminals::new(), Fake::default());
    open(&mut terminals, &mut kernel);
    kernel.finished.push(100);
    kernel.orphaned = true;
    terminals.tick(&mut kernel, 5);
    assert_eq!(kernel.asked, [100]);
    let alive = Some(Reply::Refused(Refusal::Alive));
    for now in [6, 4 + RETRY_MS] {
        let out = desk(&mut terminals, &mut kernel, now, Request::CloseAll);
        assert_eq!(Reply::decode(&out), alive);
        terminals.tick(&mut kernel, now);
        assert_eq!(kernel.asked, [100], "à {now} ms");
        assert_eq!(terminals.deadline(), Some(5 + RETRY_MS));
    }
    terminals.tick(&mut kernel, 5 + RETRY_MS);
    assert_eq!(kernel.asked, [100, 100]);
}

/// Deux shells qui ne meurent pas, 100 ms par essai : l'échéance du second part
/// de son propre essai, pas du début du tour.
#[test]
fn each_deadline_starts_when_its_own_try_ends() {
    let (mut terminals, mut kernel) = (Terminals::new(), Fake::default());
    open(&mut terminals, &mut kernel);
    open(&mut terminals, &mut kernel);
    (kernel.immortal, kernel.clock, kernel.slow) = (true, 1000, 100);
    desk(&mut terminals, &mut kernel, 1000, Request::CloseAll);
    assert_eq!(kernel.asked, [100, 101]);
    assert_eq!(terminals.deadline(), Some(1100 + RETRY_MS));
    kernel.clock = 1100 + RETRY_MS;
    kernel.slow = 0;
    let now = kernel.clock;
    terminals.tick(&mut kernel, now);
    assert_eq!(kernel.asked, [100, 101, 100]);
    kernel.clock = 1200 + RETRY_MS;
    let now = kernel.clock;
    terminals.tick(&mut kernel, now);
    assert_eq!(kernel.asked, [100, 101, 100, 101]);
}
