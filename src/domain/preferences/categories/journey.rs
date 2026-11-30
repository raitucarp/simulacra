//! Journey (WS4): on by default and gentle; one switch hides all of it. Celebrations, the
//! class, the day's quests, the cadence view and the Pomodoro periods.

use super::super::bounds::Bounds;
use super::super::choices::{CadenceView, JourneyClass};
use serde::{Deserialize, Serialize};

/// Small quests drawn each day.
pub const DAILY_QUESTS: Bounds = Bounds::new(1, 5, 1);
/// Minutes of the Pomodoro periods.
pub const WORK_MINUTES: Bounds = Bounds::new(5, 120, 5);
pub const SHORT_BREAK_MINUTES: Bounds = Bounds::new(1, 30, 1);
pub const LONG_BREAK_MINUTES: Bounds = Bounds::new(5, 60, 5);
/// Work periods before the long break.
pub const POMODORO_ROUNDS: Bounds = Bounds::new(2, 8, 1);
const DEFAULT_DAILY_QUESTS: u32 = 3;
const DEFAULT_WORK_MINUTES: u32 = 25;
const DEFAULT_SHORT_BREAK_MINUTES: u32 = 5;
const DEFAULT_LONG_BREAK_MINUTES: u32 = 15;
const DEFAULT_ROUNDS: u32 = 4;

/// Journey preferences.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct JourneyPrefs {
    /// The master switch: off hides the screen, the widget, the timer and the commands.
    pub enabled: bool,
    /// A small toast with the XP just earned.
    pub xp_toasts: bool,
    /// The card (and particles, unless motion is reduced) of a level or an award.
    pub celebrations: bool,
    pub class: JourneyClass,
    pub daily_quests: u32,
    /// How the cadence card draws the days.
    pub cadence_view: CadenceView,
    /// Days of the cadence card also count review sessions and focus sessions.
    pub count_reviews: bool,
    pub count_focus: bool,
    pub work_minutes: u32,
    pub short_break_minutes: u32,
    pub long_break_minutes: u32,
    pub rounds: u32,
    /// Start the next period without asking.
    pub auto_start: bool,
    /// A chime and a notice when a period ends.
    pub sound: bool,
    pub period_notices: bool,
}

impl Default for JourneyPrefs {
    fn default() -> Self {
        Self {
            enabled: true,
            xp_toasts: true,
            celebrations: true,
            class: JourneyClass::default(),
            daily_quests: DEFAULT_DAILY_QUESTS,
            cadence_view: CadenceView::default(),
            count_reviews: false,
            count_focus: false,
            work_minutes: DEFAULT_WORK_MINUTES,
            short_break_minutes: DEFAULT_SHORT_BREAK_MINUTES,
            long_break_minutes: DEFAULT_LONG_BREAK_MINUTES,
            rounds: DEFAULT_ROUNDS,
            auto_start: false,
            sound: true,
            period_notices: true,
        }
    }
}

impl JourneyPrefs {
    /// Every number clamped into its range.
    pub fn validated(self) -> Self {
        Self {
            daily_quests: DAILY_QUESTS.clamp_u32(self.daily_quests),
            work_minutes: WORK_MINUTES.clamp_u32(self.work_minutes),
            short_break_minutes: SHORT_BREAK_MINUTES.clamp_u32(self.short_break_minutes),
            long_break_minutes: LONG_BREAK_MINUTES.clamp_u32(self.long_break_minutes),
            rounds: POMODORO_ROUNDS.clamp_u32(self.rounds),
            ..self
        }
    }

    /// The cadence view in use: the classic grid while Journey is off.
    pub fn shown_cadence_view(&self) -> CadenceView {
        if self.enabled { self.cadence_view } else { CadenceView::Grid }
    }
}
