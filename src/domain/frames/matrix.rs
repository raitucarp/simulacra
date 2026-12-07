//! The decision matrix's numbers: how much each criterion matters (its weight, 1–5, 1 until
//! set), each option's score on each criterion (1–5) and the weighted totals that pick the
//! winner. A score is the one set on the cell, else the number its first piece starts with
//! ("4 — fits the budget"), so an agent's scored reason counts at once.

use super::place::Place;
use super::spec::FrameSpec;
use super::table::{TableSize, SCORES, WEIGHTS};
use std::collections::BTreeMap;

/// The highest score and weight.
pub const TOP: u8 = 5;
/// The weight of a criterion nobody weighed.
pub const DEFAULT_WEIGHT: u8 = 1;

/// The number `text` starts with, as a score (1–5): "4 — cheap", "4/5", "5. Fast".
pub fn leading_score(text: &str) -> Option<u8> {
    let digits: String = text.trim_start().chars().take_while(char::is_ascii_digit).collect();
    let score: u8 = digits.parse().ok()?;
    (1..=TOP).contains(&score).then_some(score)
}

/// A decision matrix's weights and scores.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Matrix {
    pub size: TableSize,
    weights: BTreeMap<u8, u8>,
    scores: BTreeMap<(u8, u8), u8>,
    /// The scores set on cells (the others come from their pieces).
    set: BTreeMap<(u8, u8), u8>,
}

impl Matrix {
    /// The matrix of `spec` whose pieces are `pieces` (place and text, in board order).
    pub fn read<'a>(spec: &FrameSpec, pieces: impl IntoIterator<Item = (&'a Place, &'a str)>) -> Self {
        let pieces: Vec<(&Place, &str)> = pieces.into_iter().collect();
        let mut scores = BTreeMap::new();
        for (place, text) in &pieces {
            if let (Place::Cell { row, col }, Some(score)) = (place, leading_score(text)) {
                if *row > 0 && *col > 0 {
                    scores.entry((*row, *col)).or_insert(score);
                }
            }
        }
        let set: BTreeMap<(u8, u8), u8> = spec.setting::<BTreeMap<String, u8>>(SCORES).unwrap_or_default().into_iter().filter_map(|(key, score)| Some((parse_key(&key)?, score.clamp(1, TOP)))).collect();
        scores.extend(set.iter().map(|(cell, score)| (*cell, *score)));
        let weights = spec.setting(WEIGHTS).unwrap_or_default();
        Self { size: TableSize::of(pieces.iter().map(|(place, _)| *place)), weights, scores, set }
    }

    /// How much criterion `col` matters.
    pub fn weight(&self, col: u8) -> u8 {
        self.weights.get(&col).copied().unwrap_or(DEFAULT_WEIGHT).clamp(1, TOP)
    }

    /// The score of option `row` on criterion `col`, if it has one.
    pub fn score(&self, row: u8, col: u8) -> Option<u8> {
        self.scores.get(&(row, col)).copied()
    }

    /// Whether the score of the cell was set on it (not read from a piece).
    pub fn is_set(&self, row: u8, col: u8) -> bool {
        self.set.contains_key(&(row, col))
    }

    /// The weighted total of option `row`: each score times its criterion's weight.
    pub fn total(&self, row: u8) -> u32 {
        (1..=self.size.cols).filter_map(|col| Some(u32::from(self.score(row, col)?) * u32::from(self.weight(col)))).sum()
    }

    /// The best total any option reaches, if one has scores.
    pub fn best(&self) -> Option<u32> {
        (1..=self.size.rows).map(|row| self.total(row)).max().filter(|best| *best > 0)
    }

    /// Whether option `row` has the best total (ties all win).
    pub fn wins(&self, row: u8) -> bool {
        self.best().is_some_and(|best| self.total(row) == best)
    }
}

/// The cell of a scores key (`"row,col"`).
pub fn parse_key(key: &str) -> Option<(u8, u8)> {
    let (row, col) = key.split_once(',')?;
    Some((row.trim().parse().ok()?, col.trim().parse().ok()?))
}
