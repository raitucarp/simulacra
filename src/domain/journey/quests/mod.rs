//! Quests: a branching story told by what the user does anyway. A line is a graph of nodes;
//! a node asks for a few objectives and then ends, leads on, or offers a choice that picks
//! the branch. The main line is "The Atlas of Thought"; each class has a short line of its
//! own; and a few small quests are drawn every day and week ([`daily`]).
//!
//! - [`story`], [`class_lines`]: the nodes; [`book`]: how far the user is.
//! - [`advance`]: the pure state machine over the events.

pub mod advance;
pub mod book;
pub mod class_lines;
pub mod daily;
mod scene;
pub mod story;

pub use advance::{advance, choose, open_lines, Advance};
pub use book::{NodeState, QuestBook, QuestRecord, QuestStatus};
pub use daily::{daily_quests, weekly_quests, DailyQuest, Period};
pub use scene::Scene;

use super::class::JourneyClass;
use super::metric::Metric;
use super::tally::Tally;
use crate::domain::document::keyed::keyed_enum;

keyed_enum! {
    /// A quest line.
    LineId {
        /// The main storyline, "The Atlas of Thought".
        Atlas => "atlas",
        Scholar => "scholar",
        Sage => "sage",
        Artisan => "artisan",
        Orator => "orator",
        Explorer => "explorer",
        Gardener => "gardener",
    }
}

impl LineId {
    /// The lines of the classes.
    pub const CLASS_LINES: [Self; 6] = [Self::Scholar, Self::Sage, Self::Artisan, Self::Orator, Self::Explorer, Self::Gardener];

    /// The line of `class`.
    pub const fn of_class(class: JourneyClass) -> Self {
        match class {
            JourneyClass::Scholar => Self::Scholar,
            JourneyClass::Sage => Self::Sage,
            JourneyClass::Artisan => Self::Artisan,
            JourneyClass::Orator => Self::Orator,
            JourneyClass::Explorer => Self::Explorer,
            JourneyClass::Gardener => Self::Gardener,
        }
    }

    /// Its nodes, first one first.
    pub const fn nodes(self) -> &'static [QuestNode] {
        match self {
            Self::Atlas => story::ATLAS,
            Self::Scholar => class_lines::SCHOLAR,
            Self::Sage => class_lines::SAGE,
            Self::Artisan => class_lines::ARTISAN,
            Self::Orator => class_lines::ORATOR,
            Self::Explorer => class_lines::EXPLORER,
            Self::Gardener => class_lines::GARDENER,
        }
    }

    /// The line's node `id`.
    pub fn node(self, id: &str) -> Option<&'static QuestNode> {
        self.nodes().iter().find(|node| node.id == id)
    }
}

/// One thing a node asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Objective {
    pub metric: Metric,
    pub count: u32,
}

impl Objective {
    pub const fn new(metric: Metric, count: u32) -> Self {
        Self { metric, count }
    }

    /// Progress over `tally`, at most the count.
    pub fn progress(self, tally: &Tally) -> u32 {
        self.metric.value(tally).min(self.count)
    }

    pub fn is_met(self, tally: &Tally) -> bool {
        self.metric.value(tally) >= self.count
    }
}

/// A road offered after a node.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Choice {
    /// Its wording is `journey.choice.<key>`.
    pub key: &'static str,
    pub leads_to: &'static str,
}

/// What follows a node.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Next {
    /// The line ends here.
    End,
    /// One way on.
    Then(&'static str),
    /// The user picks the branch.
    Choice(&'static [Choice]),
}

impl Next {
    /// Every node it can lead to.
    pub fn targets(self) -> Vec<&'static str> {
        match self {
            Self::End => Vec::new(),
            Self::Then(id) => vec![id],
            Self::Choice(choices) => choices.iter().map(|choice| choice.leads_to).collect(),
        }
    }
}

/// One station of a line. Its texts are `journey.quest.<id>.title` and `.story`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QuestNode {
    pub id: &'static str,
    pub objectives: &'static [Objective],
    pub next: Next,
    /// XP on completion.
    pub reward: u32,
    /// Where the map draws it: column (how far along) and row (which branch), row 1 in the middle.
    pub place: (u8, u8),
    /// Key of its scene illustration.
    pub scene: Scene,
}


impl QuestNode {
    /// Whether every objective is met over `tally`.
    pub fn is_met(&self, tally: &Tally) -> bool {
        self.objectives.iter().all(|objective| objective.is_met(tally))
    }
}
