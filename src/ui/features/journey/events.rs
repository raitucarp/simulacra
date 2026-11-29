//! What the Journey screen asks the shell to do (the shell owns and stores the journey).

use crate::domain::journey::pomodoro::PomodoroLink;
use crate::domain::journey::quests::LineId;
use crate::domain::journey::JourneyClass;

/// A request from the Journey screen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum JourneyAction {
    ChooseClass(JourneyClass),
    /// Take the road `choice` after `node`.
    TakeRoad { line: LineId, node: String, choice: String },
    /// Open what a Pomodoro worked on.
    OpenLink(PomodoroLink),
    /// Open Settings › Journey.
    OpenSettings,
}
