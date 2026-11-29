//! Rows of the Journey tables (WS4). Events are only ever added: inserting one whose kind
//! and source are there already changes nothing. Rows a newer version wrote (an unknown kind
//! or line) are skipped, never fatal and never deleted.

use super::{collect_rows, db_err, parse_timestamp, Database};
use crate::domain::journey::pomodoro::PomodoroCycle;
use crate::domain::journey::quests::QuestRecord;
use crate::domain::journey::{EventKind, JourneyEvent, JourneyProfile};
use crate::error::Result;
use crate::time::rfc3339;
use jiff::Timestamp;
use rusqlite::{params, Row};
use serde::de::DeserializeOwned;

const INSERT_EVENT: &str = "INSERT OR IGNORE INTO journey_events (kind, source_id, at, day, amount) VALUES (?1, ?2, ?3, ?4, ?5)";
const SELECT_EVENTS: &str = "SELECT kind, source_id, at, day, amount FROM journey_events ORDER BY at, kind, source_id";
const INSERT_AWARD: &str = "INSERT OR IGNORE INTO journey_badges (id, earned_at) VALUES (?1, ?2)";
const UPSERT_QUEST: &str = "INSERT INTO journey_quests (line, node, record_json) VALUES (?1, ?2, ?3) ON CONFLICT(line, node) DO UPDATE SET record_json = excluded.record_json";
const UPSERT_PROFILE: &str = "INSERT INTO journey_profile (id, profile_json) VALUES (1, ?1) ON CONFLICT(id) DO UPDATE SET profile_json = excluded.profile_json";
const INSERT_CYCLE: &str = "INSERT OR IGNORE INTO pomodoro_cycles (id, day, ended_at, record_json) VALUES (?1, ?2, ?3, ?4)";
/// "Reset progress": everything earned goes; the trees go too.
const CLEAR: &str = "DELETE FROM journey_events; DELETE FROM journey_badges; DELETE FROM journey_quests; DELETE FROM pomodoro_cycles;";

/// Everything Journey keeps, as loaded at startup.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct JourneyRows {
    pub events: Vec<JourneyEvent>,
    pub awards: Vec<(String, Timestamp)>,
    pub quests: Vec<QuestRecord>,
    pub profile: JourneyProfile,
    pub cycles: Vec<PomodoroCycle>,
}

fn event_from_row(row: &Row<'_>) -> rusqlite::Result<Option<JourneyEvent>> {
    let (kind, source, at, day, amount): (String, String, String, String, u32) = (row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?, row.get(4)?);
    let parsed = EventKind::from_key(&kind).zip(day.parse().ok());
    Ok(parsed.map(|(kind, day)| JourneyEvent { kind, source, at: parse_timestamp(&at), day, amount }))
}

impl Database {
    /// Adds the events that are not there yet, in one transaction.
    pub fn append_journey_events(&self, events: &[JourneyEvent]) -> Result<()> {
        let tx = self.conn.unchecked_transaction().map_err(db_err)?;
        for event in events {
            tx.execute(INSERT_EVENT, params![event.kind.key(), event.source, rfc3339(event.at), event.day.to_string(), event.amount]).map_err(db_err)?;
        }
        tx.commit().map_err(db_err)
    }

    /// Keeps the badge or trophy `id`, earned at `at` (the first time counts).
    pub fn save_journey_award(&self, id: &str, at: Timestamp) -> Result<()> {
        self.conn.execute(INSERT_AWARD, params![id, rfc3339(at)]).map_err(db_err).map(|_| ())
    }

    /// Inserts or replaces the record of a quest node.
    pub fn save_journey_quest(&self, record: &QuestRecord) -> Result<()> {
        let json = serde_json::to_string(record).map_err(db_err)?;
        self.conn.execute(UPSERT_QUEST, params![record.line.key(), record.node, json]).map_err(db_err).map(|_| ())
    }

    pub fn save_journey_profile(&self, profile: &JourneyProfile) -> Result<()> {
        let json = serde_json::to_string(profile).map_err(db_err)?;
        self.conn.execute(UPSERT_PROFILE, params![json]).map_err(db_err).map(|_| ())
    }

    /// Adds a completed Pomodoro.
    pub fn save_pomodoro_cycle(&self, cycle: &PomodoroCycle) -> Result<()> {
        let json = serde_json::to_string(cycle).map_err(db_err)?;
        self.conn.execute(INSERT_CYCLE, params![cycle.id.as_str(), cycle.day.to_string(), rfc3339(cycle.ended_at), json]).map_err(db_err).map(|_| ())
    }

    /// Deletes all progress and keeps `profile`, which remembers the reset.
    pub fn reset_journey(&self, profile: &JourneyProfile) -> Result<()> {
        let tx = self.conn.unchecked_transaction().map_err(db_err)?;
        tx.execute_batch(CLEAR).map_err(db_err)?;
        self.save_journey_profile(profile)?;
        tx.commit().map_err(db_err)
    }

    /// Every row of one JSON column, unreadable ones left out.
    fn json_rows<T: DeserializeOwned>(&self, sql: &str) -> Result<Vec<T>> {
        let mut stmt = self.conn.prepare(sql).map_err(db_err)?;
        let rows = stmt.query_map([], |row| row.get::<_, String>(0)).map_err(db_err)?;
        Ok(collect_rows(rows)?.into_iter().filter_map(|raw| serde_json::from_str(&raw).ok()).collect())
    }

    /// Everything Journey keeps.
    pub fn load_journey(&self) -> Result<JourneyRows> {
        let mut stmt = self.conn.prepare(SELECT_EVENTS).map_err(db_err)?;
        let events = collect_rows(stmt.query_map([], event_from_row).map_err(db_err)?)?.into_iter().flatten().collect();
        let mut stmt = self.conn.prepare("SELECT id, earned_at FROM journey_badges ORDER BY earned_at, id").map_err(db_err)?;
        let awards = stmt.query_map([], |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))).map_err(db_err)?;
        let awards = collect_rows(awards)?.into_iter().map(|(id, at)| (id, parse_timestamp(&at))).collect();
        Ok(JourneyRows {
            events,
            awards,
            quests: self.json_rows("SELECT record_json FROM journey_quests ORDER BY line, node")?,
            profile: self.json_rows("SELECT profile_json FROM journey_profile")?.into_iter().next().unwrap_or_default(),
            cycles: self.json_rows("SELECT record_json FROM pomodoro_cycles ORDER BY ended_at, id")?,
        })
    }
}
