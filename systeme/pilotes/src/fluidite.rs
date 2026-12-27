//! Image d'essai : ce que dure l'affichage du bureau, d'après les instants
//! où il reçoit une entrée et ceux où il présente une image. Rien ici ne
//! juge : le banc d'essai recopie ces lignes.
//!
//! Une reprise va d'un relevé au suivant. Tous les instants sont en
//! nanosecondes, de l'horloge monotone du noyau.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use crate::rendu::Missed;

/// Écart qui, une fois la dernière entrée reçue, sépare la réponse de ce qui
/// vient sans elle (un curseur qui clignote).
const REST_NS: u64 = 100_000_000;
/// Images et gestes retenus par reprise, réservés d'avance : le relevé ne
/// demande pas de mémoire pendant qu'il mesure.
const KEPT: usize = 4096;
/// Au-delà, un appel sans réponse a rendu la main après son échéance de 5 ms,
/// l'aller-retour au noyau compris.
const OVERDUE_NS: u64 = 5_500_000;

/// Octets d'une ligne de relevé : celles du journal en font 128, l'en-tête
/// « TEST BUILD  » du bureau compris.
pub const LINE_MAX: usize = 117;

/// Ce que le bureau reçoit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Input {
    /// Une touche enfoncée, un modificateur relâché, un bouton : ce qui
    /// appelle une réponse à l'écran.
    Act,
    /// Un déplacement du pointeur.
    Move,
    /// Un cran de molette.
    Notch,
}

/// Comment un appel au moteur ou à son gardien a fini.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ended {
    /// Une réponse.
    Answered,
    /// L'échéance, sans réponse.
    Late,
    /// Un refus du noyau : personne au bout, ou rien n'est parti.
    Refused,
}

impl<T> From<&Result<T, Missed>> for Ended {
    fn from(answer: &Result<T, Missed>) -> Self {
        match answer {
            Ok(_) => Self::Answered,
            Err(Missed::Late) => Self::Late,
            Err(Missed::Gone | Missed::Refused) => Self::Refused,
        }
    }
}

/// Une image : début de sa première présentation, fin de la dernière.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Image {
    start: u64,
    end: u64,
}

/// Une reprise.
#[derive(Debug)]
pub struct Round {
    acts: Vec<u64>,
    moves: u32,
    notches: u32,
    first: Option<u64>,
    last: u64,
    images: Vec<Image>,
    drawing: Option<Image>,
    /// La dernière image est-elle du processeur ; la fin de la première de la
    /// carte qui en suit une après la première entrée.
    processor: bool,
    back: Option<u64>,
    /// Durée de chaque appel au moteur de rendu ou à son gardien, sans réponse
    /// à l'échéance d'une part, avec d'autre part ; les refusés à part.
    late: Vec<u64>,
    answered: Vec<u64>,
    refused: Vec<u64>,
}

impl Default for Round {
    fn default() -> Self {
        Self::new()
    }
}

impl Round {
    /// Rien reçu, rien présenté.
    #[must_use]
    pub fn new() -> Self {
        Self {
            acts: Vec::with_capacity(KEPT),
            moves: 0,
            notches: 0,
            first: None,
            last: 0,
            images: Vec::with_capacity(KEPT),
            drawing: None,
            processor: false,
            back: None,
            late: Vec::with_capacity(KEPT),
            answered: Vec::with_capacity(KEPT),
            refused: Vec::with_capacity(KEPT),
        }
    }

    /// Un appel au moteur a duré `ns` et fini ainsi.
    pub fn called(&mut self, ns: u64, ended: Ended) {
        let calls = match ended {
            Ended::Answered => &mut self.answered,
            Ended::Late => &mut self.late,
            Ended::Refused => &mut self.refused,
        };
        if calls.len() < KEPT {
            calls.push(ns);
        }
    }

    /// `input` est reçue à `at`.
    pub fn received(&mut self, input: Input, at: u64) {
        match input {
            Input::Act if self.acts.len() < KEPT => self.acts.push(at),
            Input::Act => {}
            Input::Move => self.moves = self.moves.saturating_add(1),
            Input::Notch => self.notches = self.notches.saturating_add(1),
        }
        self.first.get_or_insert(at);
        self.last = at;
    }

    /// Une présentation, de `start` à `end` ; celles d'un même tour du
    /// bureau font une seule image. `card` : la carte l'a dessinée.
    pub fn presented(&mut self, start: u64, end: u64, card: bool) {
        if card && self.processor && self.first.is_some() {
            self.back.get_or_insert(end);
        }
        self.processor = !card;
        self.drawing.get_or_insert(Image { start, end }).end = end;
    }

    /// Le tour du bureau est fini.
    pub fn turned(&mut self) {
        if let Some(image) = self.drawing.take()
            && self.images.len() < KEPT
        {
            self.images.push(image);
        }
    }

    /// Les images de la réponse : de la première entrée au premier repos qui
    /// suit la dernière.
    fn answer(&self) -> &[Image] {
        let Some(first) = self.first else {
            return &[];
        };
        let from = self.images.partition_point(|i| i.start < first);
        let images = self.images.get(from..).unwrap_or_default();
        let rest = images.windows(2).position(|pair| match pair {
            [a, b] => b.start > self.last && b.start.saturating_sub(a.end.max(self.last)) > REST_NS,
            _ => false,
        });
        rest.map_or(images, |at| images.get(..=at).unwrap_or_default())
    }

    /// Pour chaque geste suivi d'une image avant le geste d'après, le délai
    /// jusqu'à la fin de cette image.
    fn delays(&self) -> Vec<u64> {
        let mut delays = Vec::new();
        for (rank, act) in self.acts.iter().enumerate() {
            let next = self.acts.get(rank.saturating_add(1)).copied();
            let at = self.images.partition_point(|i| i.start < *act);
            if let Some(image) = self.images.get(at)
                && next.is_none_or(|next| image.start < next)
            {
                delays.push(image.end.saturating_sub(*act));
            }
        }
        delays
    }

    /// Les lignes du relevé `rank`, puis une reprise neuve. Le noyau coupe une
    /// ligne de journal à 128 octets : chacune tient en [`LINE_MAX`].
    pub fn report(&mut self, rank: u32) -> [String; 6] {
        let images = self.answer();
        let ends: Vec<u64> = images.iter().map(|i| i.end).collect();
        let span = match (ends.first(), ends.last()) {
            (Some(first), Some(last)) => last.saturating_sub(*first),
            _ => 0,
        };
        let gaps = sorted(ends.windows(2).map(|pair| match pair {
            [a, b] => b.saturating_sub(*a),
            _ => 0,
        }));
        let costs = sorted(images.iter().map(|i| i.end.saturating_sub(i.start)));
        // En dixièmes d'image par seconde.
        let rate = (gaps.len() as u64)
            .saturating_mul(10_000_000_000)
            .checked_div(span)
            .unwrap_or(0);
        let delays = sorted(self.delays().into_iter());
        let settled = match (self.first, ends.last()) {
            (Some(first), Some(last)) => last.saturating_sub(first),
            _ => 0,
        };
        let (late, answered, refused) = (
            sorted(self.late.iter().copied()),
            sorted(self.answered.iter().copied()),
            sorted(self.refused.iter().copied()),
        );
        let lines = [
            format!(
                "round {rank}: {} acts {} moves {} notches, {} images in {} ms, {}.{}/s",
                self.acts.len(),
                self.moves,
                self.notches,
                images.len(),
                ms(span),
                rate / 10,
                rate % 10
            ),
            format!(
                "round {rank} gaps: p50 {} p95 {} worst {} ms, presenting p50 {} worst {} ms",
                ms(at(&gaps, 50)),
                ms(at(&gaps, 95)),
                ms(at(&gaps, 100)),
                ms(at(&costs, 50)),
                ms(at(&costs, 100))
            ),
            format!(
                "round {rank} calls: {} answered, p50 {} worst {} ms",
                answered.len(),
                ms(at(&answered, 50)),
                ms(at(&answered, 100))
            ),
            format!(
                "round {rank} late: {} calls, p50 {} worst {} ms, {} overdue",
                late.len(),
                ms(at(&late, 50)),
                ms(at(&late, 100)),
                late.iter().filter(|ns| **ns > OVERDUE_NS).count()
            ),
            format!(
                "round {rank} refused: {} calls, worst {} ms",
                refused.len(),
                ms(at(&refused, 100))
            ),
            format!(
                "round {rank} answers: {} of {}, p50 {} worst {} ms, settled {} ms, card back {}",
                delays.len(),
                self.acts.len(),
                ms(at(&delays, 50)),
                ms(at(&delays, 100)),
                ms(settled),
                match (self.first, self.back) {
                    (Some(first), Some(back)) => format!("{} ms", ms(back.saturating_sub(first))),
                    _ => "never".into(),
                }
            ),
        ];
        self.acts.clear();
        self.images.clear();
        self.late.clear();
        self.answered.clear();
        self.refused.clear();
        self.drawing = None;
        self.first = None;
        self.back = None;
        (self.moves, self.notches, self.last) = (0, 0, 0);
        lines
    }
}

fn sorted(values: impl Iterator<Item = u64>) -> Vec<u64> {
    let mut values: Vec<u64> = values.collect();
    values.sort_unstable();
    values
}

/// Le centile `percent` de `sorted` (rang le plus proche) ; 0 s'il est vide.
fn at(sorted: &[u64], percent: usize) -> u64 {
    let rank = sorted.len().saturating_mul(percent).div_ceil(100);
    sorted.get(rank.saturating_sub(1)).copied().unwrap_or(0)
}

/// Des millisecondes, au dixième.
fn ms(ns: u64) -> String {
    format!("{}.{}", ns / 1_000_000, ns / 100_000 % 10)
}

#[cfg(test)]
mod tests {
    use super::*;

    const MS: u64 = 1_000_000;

    fn image(round: &mut Round, start: u64, end: u64) {
        round.presented(start * MS, end * MS, false);
        round.turned();
    }

    #[test]
    fn a_drag_gives_its_rate_and_its_worst_gap() {
        let mut round = Round::new();
        image(&mut round, 1, 2);
        round.received(Input::Act, 10 * MS);
        for at in [10, 20, 30, 40] {
            round.received(Input::Move, at * MS);
        }
        image(&mut round, 11, 13);
        image(&mut round, 21, 23);
        // Deux présentations du même tour : une image.
        round.presented(41 * MS, 42 * MS, false);
        round.presented(42 * MS, 53 * MS, false);
        round.turned();
        // Un clignotement, bien après.
        image(&mut round, 500, 501);
        round.called(MS, Ended::from(&Ok(())));
        round.called(5 * MS, Ended::from(&Err::<(), _>(Missed::Late)));
        round.called(6 * MS, Ended::Late);
        // Ni un moteur parti ni un refus ne répondent.
        round.called(2 * MS, Ended::from(&Err::<(), _>(Missed::Gone)));
        round.called(3 * MS, Ended::from(&Err::<(), _>(Missed::Refused)));
        let [counts, gaps, calls, late, refused, answers] = round.report(1);
        assert_eq!(calls, "round 1 calls: 1 answered, p50 1.0 worst 1.0 ms");
        assert_eq!(
            late,
            "round 1 late: 2 calls, p50 5.0 worst 6.0 ms, 1 overdue"
        );
        assert_eq!(refused, "round 1 refused: 2 calls, worst 3.0 ms");
        assert_eq!(
            counts,
            "round 1: 1 acts 4 moves 0 notches, 3 images in 40.0 ms, 50.0/s"
        );
        assert_eq!(
            gaps,
            "round 1 gaps: p50 10.0 p95 30.0 worst 30.0 ms, presenting p50 2.0 worst 12.0 ms"
        );
        assert_eq!(
            answers,
            "round 1 answers: 1 of 1, p50 3.0 worst 3.0 ms, settled 43.0 ms, card back never"
        );
    }

    /// Une touche sans image avant la suivante n'a pas de délai : elle est
    /// comptée, jamais prêtée à l'image d'une autre.
    #[test]
    fn a_key_without_its_image_is_counted_unanswered() {
        let mut round = Round::new();
        round.received(Input::Act, 10 * MS);
        round.received(Input::Act, 110 * MS);
        image(&mut round, 112, 115);
        round.received(Input::Act, 310 * MS);
        image(&mut round, 312, 317);
        let [.., answers] = round.report(2);
        assert_eq!(
            answers,
            "round 2 answers: 2 of 3, p50 5.0 worst 7.0 ms, settled 307.0 ms, card back never"
        );
    }

    /// Un long arrêt pendant le geste reste un écart ; un relevé vide ne
    /// divise par rien ; chaque relevé repart de zéro.
    #[test]
    fn a_stall_counts_and_each_report_starts_over() {
        let mut round = Round::new();
        round.received(Input::Move, MS);
        image(&mut round, 2, 3);
        image(&mut round, 252, 253);
        round.received(Input::Move, 260 * MS);
        image(&mut round, 262, 263);
        let [_, gaps, ..] = round.report(3);
        assert!(gaps.contains("worst 250.0 ms"), "{gaps}");
        let [counts, _, calls, late, _, answers] = round.report(4);
        assert_eq!(
            counts,
            "round 4: 0 acts 0 moves 0 notches, 0 images in 0.0 ms, 0.0/s"
        );
        assert!(calls.contains("calls: 0 answered") && late.contains("late: 0 calls"));
        assert!(answers.contains("0 of 0"), "{answers}");
        assert!(counts.len() <= 100);
    }

    /// Même longue et pleine, une reprise tient dans les lignes du journal.
    #[test]
    fn no_line_is_cut_by_the_log() {
        const HOUR: u64 = 3_600_000 * MS;
        let mut round = Round::new();
        for n in 0..KEPT as u64 {
            round.received(Input::Act, n * HOUR);
            round.received(Input::Move, n * HOUR);
            round.received(Input::Notch, n * HOUR);
            round.presented(n * HOUR + 1, n * HOUR + HOUR / 2, n % 2 == 1);
            round.turned();
            for ended in [Ended::Answered, Ended::Late, Ended::Refused] {
                round.called(HOUR, ended);
            }
        }
        for line in round.report(9_999) {
            assert!(line.len() <= LINE_MAX, "{} : {line}", line.len());
        }
    }

    /// Le lanceur : le processeur dessine, puis la carte reprend, bien après le
    /// repos.
    #[test]
    fn the_card_coming_back_is_dated() {
        let mut round = Round::new();
        round.presented(MS, 2 * MS, true);
        round.received(Input::Act, 10 * MS);
        image(&mut round, 12, 14);
        round.presented(800 * MS, 810 * MS, true);
        round.turned();
        round.presented(900 * MS, 910 * MS, true);
        let [.., answers] = round.report(6);
        assert!(answers.ends_with("card back 800.0 ms"), "{answers}");
    }

    /// La première image qui tarde plus que le repos est encore la réponse.
    #[test]
    fn a_late_first_image_is_still_the_answer() {
        let mut round = Round::new();
        round.received(Input::Act, MS);
        image(&mut round, 151, 201);
        let [counts, .., answers] = round.report(5);
        assert!(counts.contains(" 1 images"), "{counts}");
        assert!(answers.contains("settled 200.0"), "{answers}");
    }
}
