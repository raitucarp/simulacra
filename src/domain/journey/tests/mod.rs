//! Unit tests of the Journey domain.

mod awards;
mod daily;
mod engine;
mod forest;
mod history;
mod levels;
mod pomodoro;
mod quests;
mod rhythm;
mod xp;

use super::{EventKind, JourneyEvent};
use jiff::civil::Date;
use jiff::Timestamp;

/// Sunday, 1 November 2026, `offset` days on.
pub(super) fn day(offset: i64) -> Date {
    jiff::civil::date(2026, 11, 1) + crate::time::days(offset)
}

/// Noon (UTC) of [`day`], `minutes` later.
pub(super) fn at(offset: i64, minutes: i64) -> Timestamp {
    crate::time::at_utc(day(offset), 12, 0, 0) + jiff::SignedDuration::from_mins(minutes)
}

/// An event of `kind` from `source` on day `offset`.
pub(super) fn event(kind: EventKind, source: &str, offset: i64) -> JourneyEvent {
    JourneyEvent::new(kind, source, at(offset, 0)).on(day(offset))
}

/// `count` events of `kind` on day `offset`, one minute apart.
pub(super) fn many(kind: EventKind, count: u32, offset: i64) -> Vec<JourneyEvent> {
    (0..count).map(|i| JourneyEvent::new(kind, format!("{}_{offset}_{i}", kind.key()), at(offset, i64::from(i))).on(day(offset))).collect()
}
