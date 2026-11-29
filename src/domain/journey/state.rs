//! [`JourneyState`]: every event folded into what the Journey screen shows. Pure and
//! independent of the order events are handed over in, so a backfill, a reload and a live
//! append all give the same state.

use super::attribute::AttributeScores;
use super::event::JourneyEvent;
use super::level::LevelProgress;
use super::rhythm::Rhythm;
use super::tally::Tally;
use super::xp::Taper;
use jiff::civil::Date;
use jiff::Timestamp;
use std::collections::BTreeMap;

/// What one day brought.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct DayTotals {
    pub xp: u32,
    pub events: u32,
}

/// The whole journey.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct JourneyState {
    pub xp: u64,
    pub level: LevelProgress,
    pub attributes: AttributeScores,
    pub tally: Tally,
    pub rhythm: Rhythm,
    pub days: BTreeMap<Date, DayTotals>,
}

/// `events` in the order they count: by time, then kind and source.
pub fn in_order(events: &[JourneyEvent]) -> Vec<&JourneyEvent> {
    let mut sorted: Vec<&JourneyEvent> = events.iter().collect();
    sorted.sort_by(|a, b| (a.at, a.kind, &a.source).cmp(&(b.at, b.kind, &b.source)));
    sorted
}

impl JourneyState {
    /// The fold of `events`, seen on `today`.
    pub fn fold(events: &[JourneyEvent], today: Date) -> Self {
        let mut state = Self::default();
        let mut taper = Taper::default();
        for event in in_order(events) {
            let xp = taper.xp(event);
            state.xp += u64::from(xp);
            state.attributes.feed(event.kind, xp);
            state.tally.add(event);
            let day = state.days.entry(event.day).or_default();
            day.xp += xp;
            day.events += 1;
        }
        state.level = LevelProgress::of(state.xp);
        state.rhythm = Rhythm::of(&state.tally.days, today);
        state
    }

    /// XP earned on `day`.
    pub fn xp_on(&self, day: Date) -> u32 {
        self.days.get(&day).map_or(0, |totals| totals.xp)
    }
}

/// The tally of the events from `since` on (a quest counts from the moment it began).
pub fn tally_since(events: &[JourneyEvent], since: Timestamp) -> Tally {
    Tally::of(events.iter().filter(|event| event.at >= since))
}

/// The tally of the events on the days `from..=to`.
pub fn tally_between(events: &[JourneyEvent], from: Date, to: Date) -> Tally {
    Tally::of(events.iter().filter(|event| (from..=to).contains(&event.day)))
}
