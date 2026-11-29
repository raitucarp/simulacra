//! The Pomodoro cycle on top of the focus timer: work, short break, work, … and a long break
//! after a set of work periods. [`machine`] is the pure state machine; a completed work
//! period becomes a [`PomodoroCycle`], earns XP and plants a tree.

pub mod machine;

pub use machine::{Ended, Pomodoro, Stage};

use crate::domain::journal::RecordId;
use crate::domain::preferences::JourneyPrefs;
use jiff::civil::Date;
use jiff::Timestamp;
use serde::{Deserialize, Serialize};

/// How long the periods are.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PomodoroPlan {
    pub work: u32,
    pub short_break: u32,
    pub long_break: u32,
    /// Work periods before the long break.
    pub rounds: u32,
    /// Start the next period without asking.
    pub auto_start: bool,
}

impl PomodoroPlan {
    /// The plan of Settings › Journey.
    pub fn of(prefs: &JourneyPrefs) -> Self {
        Self {
            work: prefs.work_minutes,
            short_break: prefs.short_break_minutes,
            long_break: prefs.long_break_minutes,
            rounds: prefs.rounds,
            auto_start: prefs.auto_start,
        }
    }

    /// Minutes of `stage`.
    pub const fn minutes(&self, stage: Stage) -> u32 {
        match stage {
            Stage::Work => self.work,
            Stage::ShortBreak => self.short_break,
            Stage::LongBreak => self.long_break,
        }
    }
}

/// What a Pomodoro works on.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum PomodoroLink {
    Post { id: String },
    /// A to-do of a post, by its place and its text.
    Task { post: String, index: usize, text: String },
    /// A learning goal.
    Goal { id: String, title: String },
}

/// A completed work period.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PomodoroCycle {
    pub id: RecordId,
    pub day: Date,
    pub started_at: Timestamp,
    pub ended_at: Timestamp,
    pub minutes: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub link: Option<PomodoroLink>,
}
