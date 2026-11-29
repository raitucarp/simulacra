//! Badges and trophies as they are earned: one record each, kept for good even if a later
//! version of the app changes what they take.

use super::badges::{badge, Badge, BADGES};
use super::quests::QuestBook;
use super::state::JourneyState;
use super::trophies::Trophy;
use jiff::Timestamp;
use std::collections::BTreeMap;

/// Something earned.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Award {
    Badge(Badge),
    Trophy(Trophy),
}

impl Award {
    /// Stable id in `journey_badges`.
    pub fn id(self) -> String {
        match self {
            Self::Badge(badge) => badge.id(),
            Self::Trophy(trophy) => trophy.id(),
        }
    }

    /// The award with `id` (`None`: one a newer version knows).
    pub fn from_id(id: &str) -> Option<Self> {
        Trophy::from_id(id).map(Self::Trophy).or_else(|| badge(id).map(Self::Badge))
    }
}

/// Everything earned so far, by id.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct AwardBook(BTreeMap<String, Timestamp>);

impl AwardBook {
    pub fn new(rows: impl IntoIterator<Item = (String, Timestamp)>) -> Self {
        Self(rows.into_iter().collect())
    }

    /// When `award` was earned.
    pub fn earned_at(&self, award: Award) -> Option<Timestamp> {
        self.0.get(&award.id()).copied()
    }

    pub fn has(&self, award: Award) -> bool {
        self.0.contains_key(&award.id())
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Keeps `award`, earned at `at` (the first time counts).
    pub fn keep(&mut self, award: Award, at: Timestamp) {
        self.0.entry(award.id()).or_insert(at);
    }

    /// What `state` earns that is not kept yet, badges first.
    pub fn newly_earned(&self, state: &JourneyState, quests: &QuestBook) -> Vec<Award> {
        let badges = BADGES.iter().filter(|badge| badge.is_earned(&state.tally)).map(|badge| Award::Badge(*badge));
        let trophies = Trophy::ALL.iter().filter(|trophy| trophy.is_earned(state, quests)).map(|trophy| Award::Trophy(*trophy));
        badges.chain(trophies).filter(|award| !self.has(*award)).collect()
    }
}
