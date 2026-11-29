//! Classes: how the user likes to picture their journey. A class gives titles and a quest
//! line of its own; it changes nothing that is earned and can be changed at any time.

use super::attribute::{Attribute, AttributeScores};
pub use crate::domain::preferences::JourneyClass;

/// Levels at which a class's next title is reached.
pub const TITLE_LEVELS: [u32; 5] = [1, 5, 12, 25, 40];

/// Which of a class's titles `level` carries (an index into [`TITLE_LEVELS`]).
pub fn title_rank(level: u32) -> usize {
    TITLE_LEVELS.iter().rposition(|needed| level >= *needed).unwrap_or_default()
}

impl JourneyClass {
    /// The two attributes the class is drawn to.
    pub const fn favours(self) -> [Attribute; 2] {
        match self {
            Self::Scholar => [Attribute::Memory, Attribute::Wisdom],
            Self::Sage => [Attribute::Wisdom, Attribute::Insight],
            Self::Artisan => [Attribute::Craft, Attribute::Focus],
            Self::Orator => [Attribute::Discourse, Attribute::Insight],
            Self::Explorer => [Attribute::Insight, Attribute::Focus],
            Self::Gardener => [Attribute::Craft, Attribute::Wisdom],
        }
    }
}

/// The class whose attributes are the strongest (the first of equals), offered as a hint.
pub fn suggested_class(scores: &AttributeScores) -> JourneyClass {
    let strength = |class: &JourneyClass| class.favours().iter().map(|a| scores.xp(*a)).sum::<u64>();
    JourneyClass::ALL.iter().rev().copied().max_by_key(strength).unwrap_or_default()
}
