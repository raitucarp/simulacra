//! Trophies: fifteen rare feats, each a predicate over the whole journey. None asks for a
//! long day or an unbroken chain; two of them reward resting and coming back.

use super::event::EventKind as E;
use super::quests::{LineId, QuestBook};
use super::state::JourneyState;
use crate::domain::document::keyed::keyed_enum;

keyed_enum! {
    /// A rare feat.
    Trophy {
        /// Every kind of activity at least once.
        FullCircle => "full_circle",
        /// Every attribute at rank 10.
        Renaissance => "renaissance",
        /// The Atlas of Thought finished.
        Cartographer => "cartographer",
        /// Five story choices made.
        Crossroads => "crossroads",
        /// Three class lines finished.
        ManyMasks => "many_masks",
        /// A thousand thoughts and replies.
        ThousandThoughts => "thousand_thoughts",
        /// Five hundred cards recalled on a later day.
        MemoryPalace => "memory_palace",
        /// Twenty-five beliefs revised.
        ChangedMind => "changed_mind",
        /// Fifty predictions resolved.
        Oracle => "oracle",
        /// Ten garden notes grown evergreen.
        EvergreenKeeper => "evergreen_keeper",
        /// Two hundred Pomodoro trees.
        OldGrowth => "old_growth",
        /// Active in every month of the year.
        FourSeasons => "four_seasons",
        /// Ten rest days taken.
        Unhurried => "unhurried",
        /// Back after a month or more away.
        Homecoming => "homecoming",
        /// Level 50.
        Summit => "summit",
    }
}

impl Trophy {
    /// The count it takes.
    pub const fn goal(self) -> u32 {
        match self {
            Self::FullCircle => 14,
            Self::Renaissance | Self::EvergreenKeeper | Self::Unhurried => 10,
            Self::Cartographer | Self::Homecoming => 1,
            Self::Crossroads => 5,
            Self::ManyMasks => 3,
            Self::ThousandThoughts => 1_000,
            Self::MemoryPalace => 500,
            Self::ChangedMind => 25,
            Self::Oracle | Self::Summit => 50,
            Self::OldGrowth => 200,
            Self::FourSeasons => 12,
        }
    }

    /// The count reached so far.
    pub fn measure(self, state: &JourneyState, quests: &QuestBook) -> u32 {
        let tally = &state.tally;
        match self {
            Self::FullCircle => tally.kinds_met(),
            Self::Renaissance => state.attributes.lowest_rank(),
            Self::Cartographer => u32::from(quests.is_finished(LineId::Atlas)),
            Self::Crossroads => quests.choices_made(),
            Self::ManyMasks => LineId::CLASS_LINES.iter().filter(|line| quests.is_finished(**line)).count() as u32,
            Self::ThousandThoughts => tally.sum(&[E::Post, E::Reply]),
            Self::MemoryPalace => tally.count(E::Card),
            Self::ChangedMind => tally.count(E::Belief),
            Self::Oracle => tally.count(E::Credence),
            Self::EvergreenKeeper => tally.evergreens,
            Self::OldGrowth => tally.count(E::Pomodoro),
            Self::FourSeasons => tally.months_met(),
            Self::Unhurried => state.rhythm.rests_used,
            Self::Homecoming => state.rhythm.homecomings,
            Self::Summit => state.level.level,
        }
    }

    /// Stable id in `journey_badges` (`trophy_full_circle`).
    pub fn id(self) -> String {
        format!("{ID_PREFIX}{}", self.key())
    }

    /// The trophy with `id`.
    pub fn from_id(id: &str) -> Option<Self> {
        id.strip_prefix(ID_PREFIX).and_then(Self::from_key)
    }

    /// The criterion: whether its count is reached.
    pub fn is_earned(self, state: &JourneyState, quests: &QuestBook) -> bool {
        self.measure(state, quests) >= self.goal()
    }
}

/// Keeps trophy ids apart from badge ids in one table.
const ID_PREFIX: &str = "trophy_";
