//! Journey events: what the user did, once per kind and source. Events are never changed or
//! taken away (nothing is ever lost), and adding one that is already there changes nothing.

use crate::domain::document::keyed::keyed_enum;
use jiff::civil::Date;
use jiff::Timestamp;
use serde::{Deserialize, Serialize};

keyed_enum! {
    /// What earns experience. The keys are stored (`journey_events.kind`): never rename one.
    EventKind {
        /// A thought of the user's own (not a reply, an import or a feeling).
        Post => "post",
        Reply => "reply",
        /// A written journal entry (private: only that it was written is kept).
        Journal => "journal",
        /// A review session.
        Review => "review",
        /// A card recalled on a later day for the first time.
        Card => "card",
        /// A finished focus session; the amount is its minutes (private).
        Focus => "focus",
        /// A completed Pomodoro; the amount is its minutes (private).
        Pomodoro => "pomodoro",
        /// A file brought into the vault.
        Import => "import",
        /// A belief revised, or a post marked "Changed my mind".
        Belief => "belief",
        /// A prediction resolved.
        Credence => "credence",
        /// A debate held to its end.
        Debate => "debate",
        /// A thought experiment run.
        Experiment => "experiment",
        /// A task of a learning goal done, or the goal reached.
        Goal => "goal",
        /// A garden note that reached a new stage; the amount is the stage (1 or 2).
        Garden => "garden",
        /// A question marked answered.
        Answer => "answer",
        /// A to-do ticked (counted from the day Journey first saw it).
        Task => "task",
        /// A quest completed; the amount is its XP.
        Quest => "quest",
    }
}

impl EventKind {
    /// Whether the kind is private: it never leaves the Journey screen.
    pub const fn is_private(self) -> bool {
        matches!(self, Self::Journal | Self::Focus | Self::Pomodoro)
    }

    /// Whether the kind is something the user did (a quest is only its recognition).
    pub const fn is_activity(self) -> bool {
        !matches!(self, Self::Quest)
    }
}

/// What makes an event unique: its kind and the id of what caused it.
pub type EventKey = (EventKind, String);

/// One thing that happened.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JourneyEvent {
    pub kind: EventKind,
    /// The id of what caused it (a post, an entry, a session). Never any of its text.
    pub source: String,
    pub at: Timestamp,
    /// The journal day of `at` (a late night belongs to the evening before).
    pub day: Date,
    /// Minutes, a stage or a quest's XP, by kind; 1 otherwise.
    pub amount: u32,
}

impl JourneyEvent {
    /// An event of amount 1 at `at`, on its journal day.
    pub fn new(kind: EventKind, source: impl Into<String>, at: Timestamp) -> Self {
        let day = crate::domain::journal::journal_day(&crate::time::local(at));
        Self { kind, source: source.into(), at, day, amount: 1 }
    }

    pub fn amount(self, amount: u32) -> Self {
        Self { amount, ..self }
    }

    pub fn on(self, day: Date) -> Self {
        Self { day, ..self }
    }

    pub fn key(&self) -> EventKey {
        (self.kind, self.source.clone())
    }
}
