//! The six attributes. Every event feeds one or two of them with its XP, so they show what
//! kind of thinker the user is becoming. They are ranks to look at, never requirements.

use super::event::EventKind;
use super::level::level_of;
use crate::domain::document::keyed::keyed_enum;

keyed_enum! {
    /// An attribute of the character sheet (its radar order).
    Attribute {
        /// Beliefs weighed, notes settled, reading done.
        Wisdom => "wisdom",
        /// Journalling, predictions, questions answered.
        Insight => "insight",
        /// Focus sessions and Pomodoros.
        Focus => "focus",
        /// Writing and tending notes.
        Craft => "craft",
        /// Replies and debates.
        Discourse => "discourse",
        /// Reviews and cards.
        Memory => "memory",
    }
}

/// Number of attributes.
pub const ATTRIBUTES: usize = 6;
/// Whole share in percent, and how much faster a rank climbs than a level.
const WHOLE: u64 = 100;
const RANK_SPEED: u64 = 3;

use Attribute as A;

/// The attributes `kind` feeds, with their share in percent (quests feed none).
pub const fn feeds(kind: EventKind) -> &'static [(Attribute, u64)] {
    match kind {
        EventKind::Post => &[(A::Craft, 60), (A::Discourse, 40)],
        EventKind::Reply => &[(A::Discourse, 70), (A::Insight, 30)],
        EventKind::Journal => &[(A::Insight, 60), (A::Wisdom, 40)],
        EventKind::Review => &[(A::Memory, 80), (A::Focus, 20)],
        EventKind::Card => &[(A::Memory, 100)],
        EventKind::Focus => &[(A::Focus, 100)],
        EventKind::Pomodoro => &[(A::Focus, 80), (A::Craft, 20)],
        EventKind::Import => &[(A::Wisdom, 70), (A::Craft, 30)],
        EventKind::Belief => &[(A::Wisdom, 60), (A::Insight, 40)],
        EventKind::Credence => &[(A::Insight, 50), (A::Wisdom, 50)],
        EventKind::Debate => &[(A::Discourse, 80), (A::Insight, 20)],
        EventKind::Experiment => &[(A::Insight, 70), (A::Discourse, 30)],
        EventKind::Goal => &[(A::Memory, 50), (A::Wisdom, 50)],
        EventKind::Garden => &[(A::Craft, 70), (A::Wisdom, 30)],
        EventKind::Answer => &[(A::Insight, 60), (A::Discourse, 40)],
        EventKind::Task => &[(A::Focus, 50), (A::Craft, 50)],
        EventKind::Quest => &[],
    }
}

/// XP gathered by each attribute (kept in hundredths, so shares never round away).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct AttributeScores([u64; ATTRIBUTES]);

impl AttributeScores {
    fn index(attribute: Attribute) -> usize {
        Attribute::ALL.iter().position(|a| *a == attribute).unwrap_or_default()
    }

    /// Adds `xp` earned by an event of `kind`.
    pub fn feed(&mut self, kind: EventKind, xp: u32) {
        for (attribute, share) in feeds(kind) {
            self.0[Self::index(*attribute)] += u64::from(xp) * share;
        }
    }

    /// XP of `attribute`.
    pub fn xp(&self, attribute: Attribute) -> u64 {
        self.0[Self::index(attribute)] / WHOLE
    }

    /// Rank of `attribute` (from 1).
    pub fn rank(&self, attribute: Attribute) -> u32 {
        level_of(self.xp(attribute) * RANK_SPEED)
    }

    /// Every attribute with its rank, in radar order.
    pub fn ranks(&self) -> [(Attribute, u32); ATTRIBUTES] {
        std::array::from_fn(|i| (Attribute::ALL[i], self.rank(Attribute::ALL[i])))
    }

    /// The lowest rank of all.
    pub fn lowest_rank(&self) -> u32 {
        self.ranks().iter().map(|(_, rank)| *rank).min().unwrap_or_default()
    }
}
