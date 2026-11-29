//! Running counts of the events: how many of each kind, how long the focus, which days. The
//! badges, trophies and quests are predicates over a tally.

use super::event::{EventKind, JourneyEvent};
use jiff::civil::Date;
use std::collections::{BTreeMap, BTreeSet};

/// Stage of a garden note that is evergreen.
pub const EVERGREEN_STAGE: u32 = 2;

/// Counts over a set of events.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Tally {
    counts: BTreeMap<EventKind, u32>,
    /// Focus and Pomodoro minutes.
    pub focus_minutes: u32,
    /// Garden notes that reached evergreen.
    pub evergreens: u32,
    /// Days with at least one activity.
    pub days: BTreeSet<Date>,
}

impl Tally {
    /// The tally of `events`.
    pub fn of<'a>(events: impl IntoIterator<Item = &'a JourneyEvent>) -> Self {
        events.into_iter().fold(Self::default(), |mut tally, event| {
            tally.add(event);
            tally
        })
    }

    /// Counts `event`.
    pub fn add(&mut self, event: &JourneyEvent) {
        *self.counts.entry(event.kind).or_default() += 1;
        match event.kind {
            EventKind::Focus | EventKind::Pomodoro => self.focus_minutes += event.amount,
            EventKind::Garden if event.amount >= EVERGREEN_STAGE => self.evergreens += 1,
            _ => {}
        }
        if event.kind.is_activity() {
            self.days.insert(event.day);
        }
    }

    /// How many events of `kind`.
    pub fn count(&self, kind: EventKind) -> u32 {
        self.counts.get(&kind).copied().unwrap_or_default()
    }

    /// How many events of any of `kinds`.
    pub fn sum(&self, kinds: &[EventKind]) -> u32 {
        kinds.iter().map(|kind| self.count(*kind)).sum()
    }

    /// Every activity (quests left out).
    pub fn activities(&self) -> u32 {
        self.counts.iter().filter(|(kind, _)| kind.is_activity()).map(|(_, count)| count).sum()
    }

    /// Kinds of activity met at least once.
    pub fn kinds_met(&self) -> u32 {
        self.counts.keys().filter(|kind| kind.is_activity()).count() as u32
    }

    /// Days with activity.
    pub fn active_days(&self) -> u32 {
        self.days.len() as u32
    }

    /// Calendar months (of any year) with activity.
    pub fn months_met(&self) -> u32 {
        self.days.iter().map(|day| day.month()).collect::<BTreeSet<_>>().len() as u32
    }
}
