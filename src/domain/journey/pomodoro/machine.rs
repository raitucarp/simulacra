//! The Pomodoro state machine, pure over wall-clock milliseconds. The period's clock is a
//! [`FocusTimer`], so drift, a clock set back and the computer sleeping (a pause at the last
//! tick) are handled exactly as in a focus session. Only a work period run to its end counts;
//! voiding one is a choice without a penalty.

use super::PomodoroPlan;
use crate::domain::journal::focus::FocusTimer;

/// A period of the cycle.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Stage {
    Work,
    ShortBreak,
    LongBreak,
}

impl Stage {
    pub const ALL: [Self; 3] = [Self::Work, Self::ShortBreak, Self::LongBreak];

    /// Stable key (locale keys and the scene art).
    pub const fn key(self) -> &'static str {
        match self {
            Self::Work => "work",
            Self::ShortBreak => "short_break",
            Self::LongBreak => "long_break",
        }
    }

    pub const fn is_break(self) -> bool {
        !matches!(self, Self::Work)
    }
}

/// A period that ran to its end.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ended {
    pub stage: Stage,
    /// When the period began and ended, in milliseconds.
    pub started_at: i64,
    pub ended_at: i64,
    pub minutes: u32,
}

/// The cycle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pomodoro {
    pub plan: PomodoroPlan,
    /// The period running, or up next while no timer runs.
    pub stage: Stage,
    /// Work periods completed in this set.
    pub done: u32,
    pub timer: Option<FocusTimer>,
}

impl Pomodoro {
    /// A cycle ready to start its first work period.
    pub fn new(plan: PomodoroPlan) -> Self {
        Self { plan, stage: Stage::Work, done: 0, timer: None }
    }

    /// The cycle with `plan` (a running period keeps its length).
    pub fn with_plan(self, plan: PomodoroPlan) -> Self {
        Self { plan, ..self }
    }

    /// Whether a period is under way (running or paused).
    pub fn is_under_way(&self) -> bool {
        self.timer.is_some()
    }

    pub fn is_running(&self) -> bool {
        self.timer.is_some_and(|timer| timer.is_running())
    }

    /// Milliseconds left of the period (its whole length before it starts).
    pub fn remaining(&self, now: i64) -> i64 {
        let whole = FocusTimer::start(self.plan.minutes(self.stage), now);
        self.timer.unwrap_or(whole).remaining(now)
    }

    /// Share of the period done, 0..1.
    pub fn progress(&self, now: i64) -> f32 {
        self.timer.map_or(0.0, |timer| timer.progress(now))
    }

    /// Starts the period up next, or resumes a paused one.
    pub fn start(self, now: i64) -> Self {
        let timer = match self.timer {
            Some(timer) => timer.resume(now),
            None => FocusTimer::start(self.plan.minutes(self.stage), now),
        };
        Self { timer: Some(timer), ..self }
    }

    pub fn pause(self, now: i64) -> Self {
        Self { timer: self.timer.map(|timer| timer.pause(now)), ..self }
    }

    /// Starts, pauses or resumes, whichever fits.
    pub fn toggle(self, now: i64) -> Self {
        if self.is_running() { self.pause(now) } else { self.start(now) }
    }

    /// Drops the period under way: a work period is ready again, uncounted.
    pub fn void(self) -> Self {
        Self { timer: None, ..self }
    }

    /// Leaves a break for the next work period.
    pub fn skip_break(self) -> Self {
        if self.stage.is_break() { self.up_next(Stage::Work) } else { self }
    }

    /// Back to the start of a fresh set.
    pub fn reset(self) -> Self {
        Self::new(self.plan)
    }

    fn up_next(self, stage: Stage) -> Self {
        let done = if self.stage == Stage::LongBreak { 0 } else { self.done };
        Self { stage, done, timer: None, ..self }
    }

    /// The period after the one that just ended.
    fn after_end(self) -> Self {
        if self.stage.is_break() {
            return self.up_next(Stage::Work);
        }
        let done = self.done + 1;
        let stage = if done >= self.plan.rounds { Stage::LongBreak } else { Stage::ShortBreak };
        Self { stage, done, timer: None, ..self }
    }

    /// A clock reading: the cycle now, and the period that ended with it, if one did.
    pub fn tick(self, now: i64) -> (Self, Option<Ended>) {
        let Some(timer) = self.timer.map(|timer| timer.tick(now)) else { return (self, None) };
        if !timer.is_finished() {
            return (Self { timer: Some(timer), ..self }, None);
        }
        let ended = Ended { stage: self.stage, started_at: timer.started_at, ended_at: now, minutes: self.plan_minutes(&timer) };
        let next = self.after_end();
        (if self.plan.auto_start { next.start(now) } else { next }, Some(ended))
    }

    /// The length the ended period ran (its own, even if the plan changed meanwhile).
    fn plan_minutes(&self, timer: &FocusTimer) -> u32 {
        crate::domain::journal::focus::timer::whole_minutes(timer.planned_ms)
    }
}
