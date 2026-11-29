//! The Pomodoro clock: the cycle, its one-second ticker and what it works on. It lives apart
//! from the Journey screen so it runs wherever the user is, and draws itself as the small
//! timer of the title bar. The shell stores what ends ([`ClockEvent`]).

use crate::domain::journal::focus::timer::clock_text;
use crate::domain::journey::pomodoro::{Ended, Pomodoro, PomodoroLink, PomodoroPlan};
use crate::theme::ThemeTokens;
use gpui_kit::{Context, EventEmitter, Task};
use jiff::Timestamp;
use std::time::Duration;

/// How often a running period is read.
const TICK: Duration = Duration::from_millis(1_000);

/// What the clock tells the shell.
#[derive(Debug, Clone, PartialEq)]
pub enum ClockEvent {
    /// A period ran to its end; a work period with what it worked on.
    Ended(Ended, Option<PomodoroLink>),
    /// It was started, paused, voided or skipped.
    Changed,
    /// The title-bar timer was clicked.
    Open,
}

/// The clock.
pub struct PomodoroClock {
    pub cycle: Pomodoro,
    pub link: Option<PomodoroLink>,
    pub(super) theme: ThemeTokens,
    ticker: Option<Task<()>>,
}

impl EventEmitter<ClockEvent> for PomodoroClock {}

/// Wall-clock milliseconds now.
fn now_ms() -> i64 {
    Timestamp::now().as_millisecond()
}

impl PomodoroClock {
    pub fn new(plan: PomodoroPlan, theme: ThemeTokens) -> Self {
        Self { cycle: Pomodoro::new(plan), link: None, theme, ticker: None }
    }

    pub fn set_theme(&mut self, theme: &ThemeTokens, cx: &mut Context<Self>) {
        if &self.theme != theme {
            self.theme = theme.clone();
            cx.notify();
        }
    }

    /// The plan of Settings › Journey (a running period keeps its length).
    pub fn set_plan(&mut self, plan: PomodoroPlan, cx: &mut Context<Self>) {
        if self.cycle.plan != plan {
            self.cycle = self.cycle.with_plan(plan);
            cx.notify();
        }
    }

    /// Whether the title bar shows it: a period is under way, or a break waits to start.
    pub fn is_shown(&self) -> bool {
        self.cycle.is_under_way() || self.cycle.stage.is_break()
    }

    /// "24:59", what is left of the period.
    pub fn time_text(&self) -> String {
        clock_text(self.cycle.remaining(now_ms()))
    }

    pub fn progress(&self) -> f32 {
        self.cycle.progress(now_ms())
    }

    /// Starts, pauses or resumes.
    pub fn toggle(&mut self, cx: &mut Context<Self>) {
        self.change(self.cycle.toggle(now_ms()), cx);
    }

    /// Drops the period under way, uncounted.
    pub fn void(&mut self, cx: &mut Context<Self>) {
        self.change(self.cycle.void(), cx);
    }

    /// Leaves a break for the next work period.
    pub fn skip_break(&mut self, cx: &mut Context<Self>) {
        self.change(self.cycle.skip_break(), cx);
    }

    /// Stops and forgets the set (Journey was switched off).
    pub fn reset(&mut self, cx: &mut Context<Self>) {
        if self.cycle.is_under_way() || self.cycle != Pomodoro::new(self.cycle.plan) {
            self.change(self.cycle.reset(), cx);
        }
    }

    pub fn set_link(&mut self, link: Option<PomodoroLink>, cx: &mut Context<Self>) {
        self.link = link;
        cx.notify();
    }

    fn change(&mut self, cycle: Pomodoro, cx: &mut Context<Self>) {
        self.cycle = cycle;
        self.keep_ticking(cx);
        cx.emit(ClockEvent::Changed);
        cx.notify();
    }

    /// Runs the ticker while a period runs.
    fn keep_ticking(&mut self, cx: &mut Context<Self>) {
        if !self.cycle.is_running() {
            self.ticker = None;
        } else if self.ticker.is_none() {
            self.ticker = Some(cx.spawn(async move |this, cx| loop {
                cx.background_executor().timer(TICK).await;
                if this.update(cx, |clock, cx| clock.tick(cx)).is_err() {
                    break;
                }
            }));
        }
    }

    fn tick(&mut self, cx: &mut Context<Self>) {
        let (cycle, ended) = self.cycle.tick(now_ms());
        self.cycle = cycle;
        if let Some(ended) = ended {
            let link = self.link.clone().filter(|_| !ended.stage.is_break());
            cx.emit(ClockEvent::Ended(ended, link));
        }
        self.keep_ticking(cx);
        cx.notify();
    }
}
