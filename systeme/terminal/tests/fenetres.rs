//! Les fenêtres de Terminal devant un faux noyau : le bureau d'un côté, le
//! shell et ses enfants de l'autre, par leurs protocoles.

use gres_pty::bits;
use gres_pty::wire::{self, FRAME_MAX, Join, PROTOCOL};
use silex_pilotes::shell::{Refusal, Reply, Request, SHELL_LABEL, Size};
use silex_terminal::{GRACE_MS, Kernel, OUTPUT_KEPT, PTY, Terminals, WINDOWS};

/// L'étiquette que pose `init` sur la poignée du bureau (son rang).
const DESK: u64 = 11;
const SIZE: Size = Size { cols: 80, rows: 24 };

#[derive(Default)]
struct Fake {
    /// Étiquette de base de chaque shell lancé ; sa poignée est `100 + i`.
    launched: Vec<u64>,
    refuse: Option<Refusal>,
    finished: Vec<u64>,
    ended: Vec<u64>,
    /// Étiquettes des poignées données ; sa poignée est `1000 + i`.
    given: Vec<u64>,
    refuse_handles: bool,
    notified: Vec<(u64, u64)>,
    closed: Vec<u64>,
    revoked: Vec<(u64, u64)>,
}

impl Kernel for Fake {
    fn launch(&mut self, base: u64) -> Result<u64, Refusal> {
        if let Some(why) = self.refuse {
            return Err(why);
        }
        self.launched.push(base);
        Ok(99 + self.launched.len() as u64)
    }
    fn ended(&mut self, process: u64) -> bool {
        self.finished.contains(&process)
    }
    fn end(&mut self, process: u64) {
        self.ended.push(process);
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
    let out = desk(terminals, kernel, 0, Request::Open(SIZE));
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
    for request in [Request::Open(SIZE), Request::Close(second)] {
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
fn a_closed_window_hangs_up_then_kills_a_shell_that_stays() {
    let (mut terminals, mut kernel) = (Terminals::new(), Fake::default());
    let window = open(&mut terminals, &mut kernel);
    let shell = attach(&mut terminals, &mut kernel, 7);
    desk(&mut terminals, &mut kernel, 10, Request::Close(window));
    assert!(
        kernel
            .notified
            .iter()
            .any(|(n, b)| *n == 7 && b & bits::HUP != 0)
    );
    assert_eq!(terminals.deadline(), Some(10 + GRACE_MS));
    terminals.tick(&mut kernel, 10 + GRACE_MS - 1);
    assert!(kernel.ended.is_empty(), "le shell a son délai");
    terminals.tick(&mut kernel, 10 + GRACE_MS);
    assert_eq!(kernel.ended, [100]);
    assert!(kernel.closed.contains(&7) && kernel.is_revoked(shell));
    assert_eq!(terminals.deadline(), None);
    let out = desk(
        &mut terminals,
        &mut kernel,
        11,
        Request::Exchange { window, keys: b"" },
    );
    assert_eq!(Reply::decode(&out), Some(Reply::Refused(Refusal::Unknown)));
}

/// Le bureau a cessé d'attendre l'ouverture : la fenêtre, dont il ne saura
/// jamais le numéro, ne garde ni shell ni place. Une autre réponse perdue,
/// ou celle d'un programme du terminal, ne ferme rien.
#[test]
fn a_window_whose_opening_was_not_heard_is_undone() {
    let (mut terminals, mut kernel) = (Terminals::numbered_from(41), Fake::default());
    let kept = open(&mut terminals, &mut kernel);
    assert_eq!(kept, 42);
    let out = desk(&mut terminals, &mut kernel, 0, Request::Open(SIZE));
    terminals.undelivered(&mut kernel, PTY | 1, &out, 5);
    let mut done = Vec::new();
    Reply::Done.encode(&mut done);
    terminals.undelivered(&mut kernel, DESK, &done, 5);
    assert_eq!(terminals.deadline(), None);
    terminals.undelivered(&mut kernel, DESK, &out, 5);
    assert_eq!(terminals.deadline(), Some(5 + GRACE_MS));
    terminals.tick(&mut kernel, 5 + GRACE_MS);
    assert_eq!(kernel.ended, [101]);
    screen(&mut terminals, &mut kernel, kept, b"");
    open(&mut terminals, &mut kernel);
}

/// Pas plus de fenêtres que le quota n'en paie ; une fenêtre fermée dont le
/// shell traîne laisse sa place à la suivante, tout de suite.
#[test]
fn windows_are_bounded_and_a_closing_one_gives_its_place() {
    let (mut terminals, mut kernel) = (Terminals::new(), Fake::default());
    let windows: Vec<u32> = (0..WINDOWS)
        .map(|_| open(&mut terminals, &mut kernel))
        .collect();
    let out = desk(&mut terminals, &mut kernel, 0, Request::Open(SIZE));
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
            let out = desk(&mut terminals, &mut kernel, 0, Request::Open(SIZE));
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
