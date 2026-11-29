//! The whole journey in memory: everything kept in the vault, the fold of it, and the one
//! step that takes new events in. Each step returns what changed ([`Gains`]), so the caller
//! saves exactly that and says it gently. Pure: no clock, no vault, no screen.

use super::awards::{Award, AwardBook};
use super::event::JourneyEvent;
use super::history::{new_events, Known, Sources};
use super::pomodoro::PomodoroCycle;
use super::profile::JourneyProfile;
use super::quests::{advance, choose, daily_quests, weekly_quests, Advance, DailyQuest, LineId, QuestBook, QuestRecord, QuestStatus};
use super::state::JourneyState;
use super::JourneyClass;
use jiff::civil::Date;
use jiff::Timestamp;

/// What depends on the user's settings and the day.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Today {
    pub day: Date,
    pub now: Timestamp,
    pub class: JourneyClass,
    pub daily_quests: usize,
}

/// What one step added.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Gains {
    pub events: Vec<JourneyEvent>,
    pub records: Vec<QuestRecord>,
    pub awards: Vec<Award>,
    pub xp: u64,
    /// Set when a level higher than ever before was reached.
    pub level: Option<u32>,
}

impl Gains {
    /// Whether nothing needs saving.
    pub fn is_empty(&self) -> bool {
        self.events.is_empty() && self.records.is_empty() && self.awards.is_empty()
    }

    /// The story nodes completed.
    pub fn completed(&self) -> impl Iterator<Item = &QuestRecord> {
        self.records.iter().filter(|record| record.status == QuestStatus::Done && record.choice.is_none())
    }
}

/// The journey.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Journey {
    pub events: Vec<JourneyEvent>,
    pub awards: AwardBook,
    pub quests: QuestBook,
    pub profile: JourneyProfile,
    pub cycles: Vec<PomodoroCycle>,
    pub state: JourneyState,
    known: Known,
}

impl Journey {
    /// The journey kept in the vault, seen on `day`.
    pub fn restored(events: Vec<JourneyEvent>, awards: AwardBook, quests: QuestBook, profile: JourneyProfile, cycles: Vec<PomodoroCycle>, day: Date) -> Self {
        let (known, state) = (Known::of(&events), JourneyState::fold(&events, day));
        Self { events, awards, quests, profile, cycles, state, known }
    }

    /// The small quests of `today`: the day's, then the week's.
    pub fn small_quests(&self, today: &Today) -> Vec<DailyQuest> {
        let mut quests = daily_quests(&self.events, today.day, today.daily_quests);
        quests.extend(weekly_quests(&self.events, today.day));
        quests
    }

    /// Reads what is new in `sources` and takes it in. The first reading is the backfill: the
    /// whole history counts at once and is marked as read.
    pub fn read(&mut self, sources: &Sources<'_>, today: &Today) -> Gains {
        let events = new_events(sources, &self.known, &self.profile, today.now);
        let gains = self.take_in(events, today);
        self.profile.backfilled_at.get_or_insert(today.now);
        gains
    }

    /// Whether the history has been read before (what comes now is news).
    pub fn is_backfilled(&self) -> bool {
        self.profile.backfilled_at.is_some()
    }

    /// Takes `events` in: quests move on, small quests are recognised, awards are kept.
    pub fn take_in(&mut self, events: Vec<JourneyEvent>, today: &Today) -> Gains {
        let before = self.state.xp;
        let mut gains = Gains { events: self.append(events), ..Gains::default() };
        let (quests, step) = advance(std::mem::take(&mut self.quests), &self.events, today.class, today.now);
        self.quests = quests;
        gains.events.extend(self.append(step.events));
        gains.records = step.records;
        let done: Vec<JourneyEvent> = self.small_quests(today).iter().filter_map(|quest| quest.completed(&self.events, today.now)).collect();
        gains.events.extend(self.append(done));
        self.state = JourneyState::fold(&self.events, today.day);
        gains.awards = self.awards.newly_earned(&self.state, &self.quests);
        gains.awards.iter().for_each(|award| self.awards.keep(*award, today.now));
        gains.xp = self.state.xp - before;
        let level = self.state.level.level;
        gains.level = (level > self.profile.celebrated_level.max(super::level::FIRST_LEVEL)).then_some(level);
        self.profile.celebrated_level = self.profile.celebrated_level.max(level);
        gains
    }

    /// Appends the events that are not known yet; those.
    fn append(&mut self, events: Vec<JourneyEvent>) -> Vec<JourneyEvent> {
        let fresh: Vec<JourneyEvent> = events.into_iter().filter(|event| self.known.insert(event)).collect();
        self.events.extend(fresh.iter().cloned());
        fresh
    }

    /// Takes a road of the story; what changed (nothing for a road that is not offered).
    pub fn take_road(&mut self, line: LineId, node: &str, choice: &str, now: Timestamp) -> Advance {
        match choose(self.quests.clone(), line, node, choice, now) {
            Some((quests, step)) => {
                self.quests = quests;
                step
            }
            None => Advance::default(),
        }
    }

    /// Adds a completed Pomodoro (its event is read like any other).
    pub fn plant(&mut self, cycle: PomodoroCycle) {
        self.cycles.push(cycle);
    }

    /// Everything forgotten, with nothing to read in from before `now`.
    pub fn reset(&mut self, now: Timestamp) {
        *self = Self { profile: JourneyProfile::reset(now), ..Self::default() };
    }
}
