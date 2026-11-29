//! The events of what the vault holds. The same reading serves the one-time backfill and the
//! store hooks: whenever something the sources show changes, what is not known yet is added.
//! An event is known by its kind and source, so reading twice adds nothing, and deleting a
//! source never takes an event away.
//!
//! Only ids, times and amounts are read: never a post's or an entry's text. To-dos carry no
//! completion time, so a ticked one is recorded when it is ticked and never read back.

mod posts;
mod practice;
mod thinking;

use super::event::{EventKind, JourneyEvent};
use super::pomodoro::PomodoroCycle;
use super::profile::JourneyProfile;
use crate::domain::arena::debate::Debate;
use crate::domain::arena::lab::Experiment;
use crate::domain::beliefs::model::Revision;
use crate::domain::journal::JournalBook;
use crate::domain::learning::goals::Goal;
use crate::domain::review::ReviewEntry;
use crate::domain::thinking::credence::Credence;
use crate::domain::{GroundingDocument, Post};
use jiff::civil::Date;
use jiff::Timestamp;
use std::collections::{HashMap, HashSet};

/// Where events come from.
pub struct Sources<'a> {
    /// The user's own posts (every persona's), without the shipped demo posts.
    pub posts: Vec<&'a Post>,
    pub documents: Vec<&'a GroundingDocument>,
    pub reviews: &'a [ReviewEntry],
    pub journal: &'a JournalBook,
    pub revisions: &'a [Revision],
    pub credences: Vec<&'a Credence>,
    pub debates: &'a [Debate],
    pub experiments: &'a [Experiment],
    pub goals: &'a [Goal],
    pub cycles: &'a [PomodoroCycle],
}

/// The events already recorded, by kind and source.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Known(HashMap<EventKind, HashSet<String>>);

impl Known {
    pub fn of<'a>(events: impl IntoIterator<Item = &'a JourneyEvent>) -> Self {
        events.into_iter().fold(Self::default(), |mut known, event| {
            known.insert(event);
            known
        })
    }

    pub fn contains(&self, kind: EventKind, source: &str) -> bool {
        self.0.get(&kind).is_some_and(|sources| sources.contains(source))
    }

    /// Remembers `event`; `false` when it was known already.
    pub fn insert(&mut self, event: &JourneyEvent) -> bool {
        self.0.entry(event.kind).or_default().insert(event.source.clone())
    }
}

/// Gathers the events that are not known yet.
struct Gatherer<'a> {
    known: &'a Known,
    profile: &'a JourneyProfile,
    now: Timestamp,
    out: Vec<JourneyEvent>,
    seen: Known,
}

impl Gatherer<'_> {
    /// Adds an event of amount 1 on the journal day of `at`.
    fn add(&mut self, kind: EventKind, source: &str, at: Timestamp) {
        self.add_with(kind, source, at, 1, None);
    }

    /// Adds an event unless it is known or older than the last reset (a time still to come
    /// counts as now).
    fn add_with(&mut self, kind: EventKind, source: &str, at: Timestamp, amount: u32, day: Option<Date>) {
        if self.known.contains(kind, source) || !self.profile.counts(at) {
            return;
        }
        let event = JourneyEvent::new(kind, source, at.min(self.now)).amount(amount);
        let event = match day {
            Some(day) => event.on(day),
            None => event,
        };
        if self.seen.insert(&event) {
            self.out.push(event);
        }
    }
}

/// Every event of `sources` that is not in `known` and happened since the last reset,
/// oldest first.
pub fn new_events(sources: &Sources<'_>, known: &Known, profile: &JourneyProfile, now: Timestamp) -> Vec<JourneyEvent> {
    let mut gatherer = Gatherer { known, profile, now, out: Vec::new(), seen: Known::default() };
    posts::gather(&sources.posts, &mut gatherer);
    thinking::gather(sources, &mut gatherer);
    practice::gather(sources, &mut gatherer);
    let mut events = gatherer.out;
    events.sort_by_key(|event| event.at);
    events
}
