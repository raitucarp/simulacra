//! Narrowing the version stream: by who wrote the post (the user, the agents, one agent), by
//! the bump of the version, and by how recent it is; then grouping it by local day.

use super::{Bump, VersionEvent};
use crate::domain::ProfileId;
use jiff::civil::Date;
use jiff::tz::TimeZone;
use jiff::{SignedDuration, Timestamp};

/// Seconds in a day.
const DAY_SECONDS: i64 = 24 * 60 * 60;

/// Whose versions the stream shows.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum WhoFilter {
    #[default]
    Everyone,
    /// The user's personas.
    Mine,
    /// Every agent.
    Agents,
    Agent(ProfileId),
}

impl WhoFilter {
    /// Stable key of the kind of filter (locale keys `versions.who.<key>`).
    pub const fn key(&self) -> &'static str {
        match self {
            Self::Everyone => "everyone",
            Self::Mine => "mine",
            Self::Agents => "agents",
            Self::Agent(_) => "agent",
        }
    }
}

/// How far back the stream goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DateWindow {
    #[default]
    All,
    Today,
    Week,
    Month,
}

impl DateWindow {
    pub const ALL: [Self; 4] = [Self::All, Self::Today, Self::Week, Self::Month];

    /// Stable key (locale keys `versions.window.<key>`).
    pub const fn key(self) -> &'static str {
        match self {
            Self::All => "all",
            Self::Today => "today",
            Self::Week => "week",
            Self::Month => "month",
        }
    }

    /// The earliest moment the window keeps at `now` in `tz` (`None`: everything).
    pub fn since(self, now: Timestamp, tz: &TimeZone) -> Option<Timestamp> {
        let days_back = |days: i64| now.checked_sub(SignedDuration::from_secs(days * DAY_SECONDS)).ok();
        match self {
            Self::All => None,
            Self::Today => now.to_zoned_datetime(tz.clone()).start_of_day().ok().map(|start| start.timestamp()),
            Self::Week => days_back(7),
            Self::Month => days_back(30),
        }
    }
}

/// The stream's filters together.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct StreamFilter {
    pub who: WhoFilter,
    /// Only versions of this bump (`None`: every bump).
    pub bump: Option<Bump>,
    pub window: DateWindow,
}

impl StreamFilter {
    /// Whether `event` passes every filter at `now` in `tz`.
    pub fn matches(&self, event: &VersionEvent, now: Timestamp, tz: &TimeZone) -> bool {
        let who = match &self.who {
            WhoFilter::Everyone => true,
            WhoFilter::Mine => !event.author.agent,
            WhoFilter::Agents => event.author.agent,
            WhoFilter::Agent(id) => &event.author.id == id,
        };
        let recent = self.window.since(now, tz).is_none_or(|since| event.at >= since);
        who && recent && self.bump.is_none_or(|bump| bump == event.bump)
    }

    /// The events of `events` passing every filter, in their order.
    pub fn apply(&self, events: &[VersionEvent], now: Timestamp, tz: &TimeZone) -> Vec<VersionEvent> {
        events.iter().filter(|event| self.matches(event, now, tz)).cloned().collect()
    }
}

/// The events of one local day.
#[derive(Debug, Clone, PartialEq)]
pub struct DayGroup {
    pub day: Date,
    pub events: Vec<VersionEvent>,
}

/// `events` (newest first) grouped by their local day in `tz`, newest day first.
pub fn day_groups(events: Vec<VersionEvent>, tz: &TimeZone) -> Vec<DayGroup> {
    let mut groups: Vec<DayGroup> = Vec::new();
    for event in events {
        let day = event.at.to_zoned_datetime(tz.clone()).date();
        match groups.last_mut() {
            Some(group) if group.day == day => group.events.push(event),
            _ => groups.push(DayGroup { day, events: vec![event] }),
        }
    }
    groups
}
