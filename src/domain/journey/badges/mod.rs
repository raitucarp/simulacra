//! Badges: fourteen families of things people do with a second brain, each in tiers. A badge
//! is a predicate over the [`Tally`]: once its count is reached it is kept for good.

mod catalogue;

pub use catalogue::{badge, BADGES};

use super::event::EventKind as E;
use super::tally::Tally;
use crate::domain::document::keyed::keyed_enum;

keyed_enum! {
    /// How far into a family a badge is.
    Tier {
        Bronze => "bronze",
        Silver => "silver",
        Gold => "gold",
        Platinum => "platinum",
    }
}

keyed_enum! {
    /// What a badge is about.
    Family {
        /// Thoughts written.
        Wordsmith => "wordsmith",
        /// Replies written.
        Conversation => "conversation",
        /// Journal entries.
        Diarist => "diarist",
        /// Review sessions.
        Recall => "recall",
        /// Hours of focus.
        DeepWork => "deep_work",
        /// Pomodoros (trees planted).
        Grove => "grove",
        /// Active days.
        Steady => "steady",
        /// Cards recalled on a later day.
        Rooted => "rooted",
        /// Files imported.
        Librarian => "librarian",
        /// Beliefs revised.
        OpenMind => "open_mind",
        /// Predictions resolved.
        Forecaster => "forecaster",
        /// Debates and experiments.
        Debater => "debater",
        /// Garden notes grown.
        Gardener => "gardener",
        /// Questions answered.
        Questioner => "questioner",
    }
}

const MINUTES_PER_HOUR: u32 = 60;

impl Family {
    /// What it counts.
    pub fn measure(self, tally: &Tally) -> u32 {
        match self {
            Self::Wordsmith => tally.count(E::Post),
            Self::Conversation => tally.count(E::Reply),
            Self::Diarist => tally.count(E::Journal),
            Self::Recall => tally.count(E::Review),
            Self::DeepWork => tally.focus_minutes / MINUTES_PER_HOUR,
            Self::Grove => tally.count(E::Pomodoro),
            Self::Steady => tally.active_days(),
            Self::Rooted => tally.count(E::Card),
            Self::Librarian => tally.count(E::Import),
            Self::OpenMind => tally.count(E::Belief),
            Self::Forecaster => tally.count(E::Credence),
            Self::Debater => tally.sum(&[E::Debate, E::Experiment]),
            Self::Gardener => tally.count(E::Garden),
            Self::Questioner => tally.count(E::Answer),
        }
    }
}

/// One badge.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Badge {
    pub family: Family,
    pub tier: Tier,
    /// The count it is earned at.
    pub goal: u32,
}

impl Badge {
    /// Stable id (`wordsmith_gold`), stored in `journey_badges` and naming its art.
    pub fn id(self) -> String {
        format!("{}_{}", self.family.key(), self.tier.key())
    }

    /// Count reached so far, at most the goal.
    pub fn progress(self, tally: &Tally) -> u32 {
        self.family.measure(tally).min(self.goal)
    }

    /// The criterion: whether the count is reached.
    pub fn is_earned(self, tally: &Tally) -> bool {
        self.family.measure(tally) >= self.goal
    }
}
