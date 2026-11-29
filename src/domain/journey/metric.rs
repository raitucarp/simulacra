//! What a quest objective counts: a small closed set over the event kinds, so story quests,
//! class quests and the day's quests share one wording (`journey.metric.<key>`).

use super::event::EventKind;
use super::tally::Tally;
use crate::domain::document::keyed::keyed_enum;

keyed_enum! {
    /// A countable aim.
    Metric {
        Posts => "posts",
        Replies => "replies",
        /// Posts or replies.
        Writing => "writing",
        Journal => "journal",
        Reviews => "reviews",
        Cards => "cards",
        FocusMinutes => "focus_minutes",
        Pomodoros => "pomodoros",
        Imports => "imports",
        /// Beliefs revised and predictions resolved.
        Minds => "minds",
        /// Debates and thought experiments.
        Debates => "debates",
        Goals => "goals",
        Garden => "garden",
        Answers => "answers",
        Tasks => "tasks",
        ActiveDays => "active_days",
        /// Anything at all.
        Anything => "anything",
    }
}

impl Metric {
    /// The event kinds it counts (empty: every activity).
    pub const fn kinds(self) -> &'static [EventKind] {
        match self {
            Self::Posts => &[EventKind::Post],
            Self::Replies => &[EventKind::Reply],
            Self::Writing => &[EventKind::Post, EventKind::Reply],
            Self::Journal => &[EventKind::Journal],
            Self::Reviews => &[EventKind::Review],
            Self::Cards => &[EventKind::Card],
            Self::FocusMinutes => &[EventKind::Focus, EventKind::Pomodoro],
            Self::Pomodoros => &[EventKind::Pomodoro],
            Self::Imports => &[EventKind::Import],
            Self::Minds => &[EventKind::Belief, EventKind::Credence],
            Self::Debates => &[EventKind::Debate, EventKind::Experiment],
            Self::Goals => &[EventKind::Goal],
            Self::Garden => &[EventKind::Garden],
            Self::Answers => &[EventKind::Answer],
            Self::Tasks => &[EventKind::Task],
            Self::ActiveDays | Self::Anything => &[],
        }
    }

    /// Its value over `tally`.
    pub fn value(self, tally: &Tally) -> u32 {
        match self {
            Self::FocusMinutes => tally.focus_minutes,
            Self::ActiveDays => tally.active_days(),
            Self::Anything => tally.activities(),
            _ => tally.sum(self.kinds()),
        }
    }

    /// Whether it shows private activity, so it is listed on the Journey screen only.
    pub fn is_private(self) -> bool {
        self.kinds().iter().any(|kind| kind.is_private())
    }
}
