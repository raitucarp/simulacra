use crate::domain::journal::RecordId;
use crate::domain::journey::pomodoro::{PomodoroCycle, PomodoroLink};
use crate::domain::journey::quests::{LineId, QuestRecord, QuestStatus};
use crate::domain::journey::{EventKind, JourneyEvent, JourneyProfile};
use crate::storage::db::journey_schema::JOURNEY_VERSION;
use crate::storage::db::versions::LATEST_VERSION;
use crate::storage::db::{Database, JourneyRows};
use jiff::Timestamp;

fn now() -> Timestamp {
    crate::time::utc(2026, 11, 29, 9, 30, 0)
}

fn event(kind: EventKind, source: &str) -> JourneyEvent {
    JourneyEvent::new(kind, source, now())
}

fn cycle() -> PomodoroCycle {
    let link = Some(PomodoroLink::Goal { id: "g".into(), title: "Spinoza".into() });
    PomodoroCycle { id: RecordId::new("c"), day: jiff::civil::date(2026, 11, 29), started_at: now(), ended_at: now() + jiff::SignedDuration::from_mins(25), minutes: 25, link }
}

#[test]
fn events_are_appended_once_per_kind_and_source() {
    let db = Database::in_memory().expect("db");
    let events = [event(EventKind::Post, "a").amount(1), event(EventKind::Focus, "a").amount(25)];
    db.append_journey_events(&events).expect("append");
    db.append_journey_events(&[event(EventKind::Post, "a").amount(99), event(EventKind::Reply, "b")]).expect("append again");
    let stored = db.load_journey().expect("load").events;
    assert_eq!(stored.len(), 3);
    assert!(stored.contains(&events[0]) && stored.contains(&events[1]), "the first row stays as it was: {stored:?}");
}

#[test]
fn awards_quests_profile_and_cycles_round_trip() {
    let db = Database::in_memory().expect("db");
    assert_eq!(db.load_journey().expect("empty"), JourneyRows::default());
    db.save_journey_award("wordsmith_bronze", now()).expect("award");
    db.save_journey_award("wordsmith_bronze", now() + jiff::SignedDuration::from_hours(5)).expect("award again");
    let started = QuestRecord::started(LineId::Atlas, "blank_page", now());
    db.save_journey_quest(&started).expect("quest");
    let done = QuestRecord { status: QuestStatus::Done, completed_at: Some(now()), choice: Some("river".into()), ..started };
    db.save_journey_quest(&done).expect("quest again");
    let profile = JourneyProfile { backfilled_at: Some(now()), celebrated_level: 4, ..JourneyProfile::default() };
    db.save_journey_profile(&profile).expect("profile");
    db.save_pomodoro_cycle(&cycle()).expect("cycle");
    db.save_pomodoro_cycle(&cycle()).expect("cycle again");
    let rows = db.load_journey().expect("load");
    assert_eq!(rows, JourneyRows { events: Vec::new(), awards: vec![("wordsmith_bronze".into(), now())], quests: vec![done], profile, cycles: vec![cycle()] });
}

#[test]
fn a_reset_clears_the_progress_and_remembers_itself() {
    let db = Database::in_memory().expect("db");
    db.append_journey_events(&[event(EventKind::Post, "a")]).expect("append");
    db.save_journey_award("steady_gold", now()).expect("award");
    db.save_pomodoro_cycle(&cycle()).expect("cycle");
    let profile = JourneyProfile::reset(now());
    db.reset_journey(&profile).expect("reset");
    assert_eq!(db.load_journey().expect("load"), JourneyRows { profile, ..JourneyRows::default() });
}

#[test]
fn rows_of_a_newer_version_are_skipped_not_fatal() {
    let db = Database::in_memory().expect("db");
    db.append_journey_events(&[event(EventKind::Post, "a")]).expect("append");
    db.conn
        .execute_batch(
            "INSERT INTO journey_events (kind, source_id, at, day, amount) VALUES ('teleport', 'x', '2026-11-29T09:30:00+00:00', '2026-11-29', 1);
             INSERT INTO journey_quests (line, node, record_json) VALUES ('moon', 'm1', '{\"line\":\"moon\"}');",
        )
        .expect("newer rows");
    let rows = db.load_journey().expect("load");
    assert_eq!((rows.events.len(), rows.quests.len()), (1, 0));
}

#[test]
fn an_older_vault_gains_the_tables() {
    let db = Database::in_memory().expect("db");
    db.conn.execute_batch("DROP TABLE journey_events; DROP TABLE journey_badges; DROP TABLE journey_quests; DROP TABLE journey_profile; DROP TABLE pomodoro_cycles; PRAGMA user_version = 10;").expect("an old vault");
    db.init_schema().expect("migrates");
    assert_eq!(db.schema_version().expect("version"), LATEST_VERSION);
    assert_eq!(LATEST_VERSION, JOURNEY_VERSION);
    assert_eq!(db.load_journey().expect("load"), JourneyRows::default());
}
