//! The day's and the week's quests: small aims drawn from a pool. Most suit what the user
//! did in the two weeks before, one stretches towards something new, and the draw depends on
//! the date alone, so it stays the same all day. An unfinished one simply passes.

use super::Objective;
use crate::domain::journey::event::{EventKind, JourneyEvent};
use crate::domain::journey::metric::Metric as M;
use crate::domain::journey::state::tally_between;
use crate::domain::journey::tally::Tally;
use jiff::civil::Date;

/// Days before today that show what the user is into.
const RECENT_DAYS: i64 = 14;
/// XP of a day's and a week's quest.
const DAILY_XP: u32 = 15;
const WEEKLY_XP: u32 = 60;
/// Quests of one week.
pub const WEEKLY_COUNT: usize = 2;
const DAYS_PER_WEEK: i64 = 7;
/// Spreads neighbouring days over the pool.
const STRIDE: u64 = 7;

const fn aim(metric: M, count: u32) -> Objective {
    Objective::new(metric, count)
}

const DAILY_POOL: [Objective; 12] = [
    aim(M::Posts, 1), aim(M::Replies, 2), aim(M::Reviews, 1), aim(M::Journal, 1), aim(M::Pomodoros, 1), aim(M::Tasks, 2),
    aim(M::FocusMinutes, 25), aim(M::Cards, 3), aim(M::Writing, 3), aim(M::Answers, 1), aim(M::Minds, 1), aim(M::Garden, 1),
];
const WEEKLY_POOL: [Objective; 8] = [
    aim(M::Writing, 10), aim(M::Reviews, 3), aim(M::FocusMinutes, 120), aim(M::ActiveDays, 4), aim(M::Journal, 3), aim(M::Pomodoros, 5), aim(M::Garden, 1),
    aim(M::Debates, 1),
];

/// How long a small quest runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Period {
    Day,
    Week,
}

/// One small quest.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DailyQuest {
    pub period: Period,
    /// The day it is for, or the Monday of its week.
    pub from: Date,
    pub objective: Objective,
}

impl DailyQuest {
    /// The last day it runs.
    pub fn to(&self) -> Date {
        match self.period {
            Period::Day => self.from,
            Period::Week => self.from + crate::time::days(DAYS_PER_WEEK - 1),
        }
    }

    pub const fn reward(&self) -> u32 {
        match self.period {
            Period::Day => DAILY_XP,
            Period::Week => WEEKLY_XP,
        }
    }

    /// The source of its quest event (`daily:2026-11-29:posts`).
    pub fn source(&self) -> String {
        let period = match self.period {
            Period::Day => "daily",
            Period::Week => "weekly",
        };
        format!("{period}:{}:{}", self.from, self.objective.metric.key())
    }

    /// Progress among `events`.
    pub fn progress(&self, events: &[JourneyEvent]) -> u32 {
        self.objective.progress(&tally_between(events, self.from, self.to()))
    }

    /// Its quest event once it is met.
    pub fn completed(&self, events: &[JourneyEvent], now: jiff::Timestamp) -> Option<JourneyEvent> {
        (self.progress(events) >= self.objective.count).then(|| JourneyEvent::new(EventKind::Quest, self.source(), now).amount(self.reward()))
    }
}

/// `count` aims of `pool` for `seed`: familiar ones first, then one stretch.
fn draw(pool: &[Objective], recent: &Tally, seed: u64, count: usize) -> Vec<Objective> {
    let start = (seed * STRIDE) as usize % pool.len();
    let turned = || pool.iter().cycle().skip(start).take(pool.len()).copied();
    let familiar: Vec<Objective> = turned().filter(|aim| aim.metric.value(recent) > 0).collect();
    let fresh: Vec<Objective> = turned().filter(|aim| aim.metric.value(recent) == 0).collect();
    let stretch = usize::from(count > 1).min(fresh.len());
    let kept = familiar.len().min(count - stretch);
    let picked = familiar.iter().take(kept).chain(fresh.iter().take(count - kept));
    picked.copied().take(count).collect()
}

fn recent(events: &[JourneyEvent], before: Date) -> Tally {
    tally_between(events, before - crate::time::days(RECENT_DAYS), before - crate::time::days(1))
}

/// The `count` quests of `day`.
pub fn daily_quests(events: &[JourneyEvent], day: Date, count: usize) -> Vec<DailyQuest> {
    let seed = crate::time::days_from_ce(day).unsigned_abs();
    draw(&DAILY_POOL, &recent(events, day), seed, count).into_iter().map(|objective| DailyQuest { period: Period::Day, from: day, objective }).collect()
}

/// The quests of the week of `day` (Monday first).
pub fn weekly_quests(events: &[JourneyEvent], day: Date) -> Vec<DailyQuest> {
    let monday = day - crate::time::days(i64::from(day.weekday().to_monday_zero_offset()));
    let seed = (crate::time::days_from_ce(monday) / DAYS_PER_WEEK).unsigned_abs();
    draw(&WEEKLY_POOL, &recent(events, monday), seed, WEEKLY_COUNT).into_iter().map(|objective| DailyQuest { period: Period::Week, from: monday, objective }).collect()
}
