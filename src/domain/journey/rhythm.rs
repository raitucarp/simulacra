//! The rhythm: how often the user returns, told gently. Active days earn rest days; a day
//! away spends one and the run goes on. Without any left a run simply rests and the next
//! active day begins a new one: nothing is taken away, and coming back is always welcome.

use jiff::civil::Date;
use std::collections::BTreeSet;

/// Active days that earn one rest day, and the most kept.
pub const DAYS_PER_REST: u32 = 5;
pub const MAX_RESTS: u32 = 3;
/// Days away after which a return is a homecoming.
pub const HOMECOMING_DAYS: i64 = 30;
const HOURS_PER_DAY: i64 = 24;

/// The rhythm as of a day.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Rhythm {
    /// Days with activity, ever.
    pub active_days: u32,
    /// Active days in the current run (rest days hold it, without counting).
    pub run: u32,
    pub longest: u32,
    /// Rest days ready to use, and used so far.
    pub rests: u32,
    pub rests_used: u32,
    /// Returns after more than [`HOMECOMING_DAYS`] days.
    pub homecomings: u32,
}

impl Rhythm {
    /// The rhythm of `days` as seen on `today` (days after today are ignored; today itself
    /// may still be open).
    pub fn of(days: &BTreeSet<Date>, today: Date) -> Self {
        let mut rhythm = Self::default();
        let mut previous: Option<Date> = None;
        for &day in days.range(..=today) {
            if let Some(last) = previous {
                rhythm.rest(days_between(last, day) - 1);
                rhythm.homecomings += u32::from(days_between(last, day) > HOMECOMING_DAYS);
            }
            rhythm.active();
            previous = Some(day);
        }
        if let Some(last) = previous {
            rhythm.rest(days_between(last, today) - 1);
        }
        rhythm
    }

    fn active(&mut self) {
        self.active_days += 1;
        self.run += 1;
        self.longest = self.longest.max(self.run);
        if self.active_days.is_multiple_of(DAYS_PER_REST) {
            self.rests = (self.rests + 1).min(MAX_RESTS);
        }
    }

    /// `away` days without activity: rest days hold the run while they last.
    fn rest(&mut self, away: i64) {
        let away = u32::try_from(away.max(0)).unwrap_or(u32::MAX);
        let held = away.min(self.rests);
        if away > held {
            self.run = 0;
        } else {
            self.rests -= held;
            self.rests_used += held;
        }
    }

    /// Active days until the next rest day is earned.
    pub fn days_to_rest(&self) -> u32 {
        DAYS_PER_REST - self.active_days % DAYS_PER_REST
    }
}

fn days_between(from: Date, to: Date) -> i64 {
    to.duration_since(from).as_hours() / HOURS_PER_DAY
}
