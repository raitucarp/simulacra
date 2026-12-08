//! Read-only readings of a text, for the studio's Lighting, Overlays, Camera, Material and
//! World tabs. Marks are byte ranges with a kind and a level (0–100) the UI tints by.

pub mod camera;
pub mod lighting;
pub mod material;
pub mod overlays;
mod salience;
mod sound;
pub mod world;
mod world_extract;

use std::ops::Range;

/// What a mark shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MarkKind {
    /// Foregrounding: a word that deviates from the norm.
    Deviation,
    /// Foregrounding: a parallel structure.
    Parallel,
    /// Figure/ground: the emphasised sentence, and the rest.
    Figure,
    Ground,
    /// Salience heat.
    Heat,
    /// Readability: the level is the reading ease (higher reads more easily).
    Ease,
    /// Rhythm: the level is the stress a word carries.
    Stress,
    Alliteration,
    Assonance,
    Repetition,
}

/// One tinted span.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mark {
    pub range: Range<usize>,
    pub kind: MarkKind,
    /// 0–100.
    pub level: u8,
}

impl Mark {
    pub fn new(range: Range<usize>, kind: MarkKind, level: u8) -> Self {
        Self { range, kind, level: level.min(100) }
    }
}

/// `value` of `max` as a 0–100 level.
pub(crate) fn level(value: f64, max: f64) -> u8 {
    if max <= 0.0 {
        return 0;
    }
    (value / max * 100.0).round().clamp(0.0, 100.0) as u8
}
