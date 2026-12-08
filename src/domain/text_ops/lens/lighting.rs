//! Lighting: foregrounding (deviation and parallelism), figure and ground, salience heat.

use super::super::words::{sentences, word_spans};
use super::salience::{sentence_weights, word_weights};
use super::{level, Mark, MarkKind};
use std::collections::HashMap;

/// Letters from which a word used once counts as deviating.
const RARE_LETTERS: usize = 9;
/// Share of the strongest sentence's salience that still counts as figure.
const FIGURE_SHARE: f64 = 0.8;
const STRONG: u8 = 80;
const GROUND_LEVEL: u8 = 30;

/// A light the studio can shine on the text.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Lighting {
    #[default]
    Foregrounding,
    FigureGround,
    Salience,
}

impl Lighting {
    pub const ALL: [Self; 3] = [Self::Foregrounding, Self::FigureGround, Self::Salience];

    /// Stable key (locale keys `studio.lighting.<key>`).
    pub const fn key(self) -> &'static str {
        match self {
            Self::Foregrounding => "foregrounding",
            Self::FigureGround => "figure_ground",
            Self::Salience => "salience",
        }
    }

    /// The marks it casts on `text`.
    pub fn marks(self, text: &str) -> Vec<Mark> {
        match self {
            Self::Foregrounding => foregrounding(text),
            Self::FigureGround => figure_ground(text),
            Self::Salience => salience(text),
        }
    }
}

/// Long words used once, words in capitals, and sentences opening like their neighbour.
fn foregrounding(text: &str) -> Vec<Mark> {
    let spans = word_spans(text);
    let mut counts: HashMap<String, usize> = HashMap::new();
    for (_, word) in &spans {
        *counts.entry(word.to_lowercase()).or_default() += 1;
    }
    let shouted = |word: &str| word.chars().count() > 1 && word.chars().all(|c| !c.is_lowercase()) && word.chars().any(char::is_alphabetic);
    let mut marks: Vec<Mark> = spans
        .iter()
        .filter(|(_, word)| (word.chars().count() >= RARE_LETTERS && counts[&word.to_lowercase()] == 1) || shouted(word))
        .map(|(range, _)| Mark::new(range.clone(), MarkKind::Deviation, STRONG))
        .collect();
    let openings: Vec<_> = sentences(text).iter().filter_map(|sentence| spans.iter().find(|(range, _)| range.start >= sentence.start).cloned()).collect();
    for pair in openings.windows(2) {
        if pair[0].1.to_lowercase() == pair[1].1.to_lowercase() {
            marks.extend(pair.iter().map(|(range, _)| Mark::new(range.clone(), MarkKind::Parallel, STRONG)));
        }
    }
    marks.sort_by_key(|mark| mark.range.start);
    marks.dedup_by(|a, b| a.range == b.range);
    marks
}

/// The most salient sentences as figure, the rest as ground.
fn figure_ground(text: &str) -> Vec<Mark> {
    let weights = sentence_weights(text);
    let max = weights.iter().map(|(_, weight)| *weight).fold(0.0, f64::max);
    weights
        .into_iter()
        .map(|(range, weight)| match max > 0.0 && weight >= max * FIGURE_SHARE {
            true => Mark::new(range, MarkKind::Figure, 100),
            false => Mark::new(range, MarkKind::Ground, GROUND_LEVEL),
        })
        .collect()
}

/// Every content word, as hot as it is salient.
fn salience(text: &str) -> Vec<Mark> {
    let weights = word_weights(text);
    let max = weights.iter().map(|(_, weight)| *weight).fold(0.0, f64::max);
    weights.into_iter().map(|(range, weight)| Mark::new(range, MarkKind::Heat, level(weight, max))).collect()
}
