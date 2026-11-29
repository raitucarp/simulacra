//! Records whose fixture JSON is exactly what is stored: the journal, tutor sessions, goals,
//! palaces, Pomodoro cycles, debates, experiments, beliefs and credences.

use super::{dates, failed};
use crate::domain::arena::debate::Debate;
use crate::domain::arena::lab::Experiment;
use crate::domain::beliefs::book::BeliefChange;
use crate::domain::beliefs::model::{Belief, Revision};
use crate::domain::journal::{FocusSession, JournalEntry, MoodCheckin, TimeCapsule};
use crate::domain::journey::pomodoro::PomodoroCycle;
use crate::domain::learning::{Goal, Palace, TutorSession};
use crate::domain::thinking::credence::Credence;
use crate::error::Result;
use crate::storage::Vault;
use jiff::Timestamp;
use serde::de::DeserializeOwned;
use serde_json::Value;

const JOURNAL: &str = include_str!("../../../assets/fixtures/demo_journal.json");
const LEARNING: &str = include_str!("../../../assets/fixtures/demo_learning.json");
const ARENA: &str = include_str!("../../../assets/fixtures/demo_arena.json");
pub(super) const PRACTICE: &str = include_str!("../../../assets/fixtures/demo_practice.json");

/// A fixture file with its dates as of `now`.
pub(super) struct Sheet(Value);

impl Sheet {
    pub fn read(json: &str, now: Timestamp) -> Result<Self> {
        let value: Value = serde_json::from_str(json).map_err(failed)?;
        Ok(Self(dates::resolve(value, now).map_err(failed)?))
    }

    /// The rows under `key`, as `T`.
    pub fn rows<T: DeserializeOwned>(&self, key: &str) -> Result<Vec<T>> {
        let rows = self.0.get(key).and_then(Value::as_array).ok_or_else(|| failed(format!("no fixture rows `{key}`")))?;
        rows.iter().map(|row| serde_json::from_value(row.clone()).map_err(|err| failed(format!("fixture `{key}`: {err} in {row}")))).collect()
    }
}

/// Adds them all.
pub(super) fn add(vault: &Vault, now: Timestamp) -> Result<()> {
    journal(&Sheet::read(JOURNAL, now)?, vault)?;
    arena(&Sheet::read(ARENA, now)?, vault)?;
    Sheet::read(LEARNING, now)?.rows::<TutorSession>("tutors")?.iter().try_for_each(|tutor| vault.save_tutor_session(tutor))?;
    let practice = Sheet::read(PRACTICE, now)?;
    practice.rows::<Goal>("goals")?.iter().try_for_each(|goal| vault.save_goal(goal))?;
    practice.rows::<Palace>("palaces")?.iter().try_for_each(|palace| vault.save_palace(palace))?;
    practice.rows::<PomodoroCycle>("cycles")?.into_iter().try_for_each(|cycle| vault.save_pomodoro_cycle(cycle))?;
    practice.rows::<Credence>("credences")?.into_iter().try_for_each(|credence| vault.save_credence(credence))
}

fn journal(sheet: &Sheet, vault: &Vault) -> Result<()> {
    sheet.rows::<JournalEntry>("entries")?.into_iter().try_for_each(|entry| vault.save_journal_record(entry))?;
    sheet.rows::<MoodCheckin>("checkins")?.into_iter().try_for_each(|checkin| vault.save_journal_record(checkin))?;
    sheet.rows::<FocusSession>("focus")?.into_iter().try_for_each(|session| vault.save_journal_record(session))?;
    sheet.rows::<TimeCapsule>("capsules")?.into_iter().try_for_each(|capsule| vault.save_journal_record(capsule))
}

fn arena(sheet: &Sheet, vault: &Vault) -> Result<()> {
    sheet.rows::<Debate>("debates")?.into_iter().try_for_each(|debate| vault.save_arena_record(debate))?;
    sheet.rows::<Experiment>("experiments")?.into_iter().try_for_each(|experiment| vault.save_arena_record(experiment))?;
    let change = BeliefChange { upserted: sheet.rows::<Belief>("beliefs")?, removed: Vec::new(), revisions: sheet.rows::<Revision>("revisions")? };
    vault.save_belief_change(change)
}
