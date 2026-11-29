//! Vault operations of the Journey (WS4): one startup read, queued writes.

use super::Vault;
use crate::domain::journey::pomodoro::PomodoroCycle;
use crate::domain::journey::quests::QuestRecord;
use crate::domain::journey::{JourneyEvent, JourneyProfile};
use crate::error::Result;
use crate::storage::db::JourneyRows;
use jiff::Timestamp;

impl Vault {
    /// Reads everything Journey keeps (after every queued write).
    pub fn load_journey(&self) -> Result<JourneyRows> {
        self.read(|db| db.load_journey())
    }

    /// Queues adding `events` (known ones change nothing).
    pub fn append_journey_events(&self, events: Vec<JourneyEvent>) -> Result<()> {
        self.write(move |db| db.append_journey_events(&events))
    }

    /// Queues keeping the awards `ids`, earned at `at`.
    pub fn save_journey_awards(&self, ids: Vec<String>, at: Timestamp) -> Result<()> {
        self.write(move |db| ids.iter().try_for_each(|id| db.save_journey_award(id, at)))
    }

    /// Queues saving `records`.
    pub fn save_journey_quests(&self, records: Vec<QuestRecord>) -> Result<()> {
        self.write(move |db| records.iter().try_for_each(|record| db.save_journey_quest(record)))
    }

    pub fn save_journey_profile(&self, profile: JourneyProfile) -> Result<()> {
        self.write(move |db| db.save_journey_profile(&profile))
    }

    /// Queues adding a completed Pomodoro.
    pub fn save_pomodoro_cycle(&self, cycle: PomodoroCycle) -> Result<()> {
        self.write(move |db| db.save_pomodoro_cycle(&cycle))
    }

    /// Queues deleting all progress, keeping `profile`.
    pub fn reset_journey(&self, profile: JourneyProfile) -> Result<()> {
        self.write(move |db| db.reset_journey(&profile))
    }
}
