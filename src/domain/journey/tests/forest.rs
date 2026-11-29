use super::{at, day};
use crate::domain::journal::RecordId;
use crate::domain::journey::forest::{groves, growth, Season, FULL_STAGE, STAGES};
use crate::domain::journey::pomodoro::{PomodoroCycle, PomodoroLink};

fn cycle(id: &str, offset: i64) -> PomodoroCycle {
    PomodoroCycle { id: RecordId::new(id), day: day(offset), started_at: at(offset, -25), ended_at: at(offset, 0), minutes: 25, link: None }
}

#[test]
fn every_month_has_a_season() {
    let seasons = (1..=12).map(|month| Season::of_month(month).key()).collect::<Vec<_>>();
    assert_eq!(seasons, ["winter", "winter", "spring", "spring", "spring", "summer", "summer", "summer", "autumn", "autumn", "autumn", "winter"]);
}

#[test]
fn trees_grow_while_the_user_rests() {
    assert_eq!([0, 2, 3, 6, 9, 400].map(|days| growth(day(0), 25, day(days))), [1, 1, 2, 3, 4, 4]);
    assert_eq!(growth(day(0), 50, day(0)), 2, "a long work period plants a stronger sapling");
    assert_eq!(growth(day(5), 25, day(0)), 1, "a clock set back harms nothing");
    assert_eq!(FULL_STAGE, STAGES - 1);
}

#[test]
fn each_completed_pomodoro_is_one_tree_in_its_month() {
    let cycles = [cycle("a", 0), cycle("c", 35), cycle("b", 2)];
    let groves = groves(&cycles, day(40));
    assert_eq!(groves.iter().map(|grove| (grove.month, grove.trees.len())).collect::<Vec<_>>(), [(jiff::civil::date(2026, 12, 1), 1), (jiff::civil::date(2026, 11, 1), 2)]);
    assert_eq!(groves[1].trees.iter().map(|tree| tree.cycle.id.as_str()).collect::<Vec<_>>(), ["a", "b"]);
    assert_eq!((groves[0].trees[0].season, groves[1].trees[0].season), (Season::Winter, Season::Autumn));
}

#[test]
fn a_cycle_round_trips_with_its_link() {
    let linked = PomodoroCycle { link: Some(PomodoroLink::Task { post: "p".into(), index: 2, text: "Write".into() }), ..cycle("a", 0) };
    let json = serde_json::to_string(&linked).expect("json");
    assert_eq!(serde_json::from_str::<PomodoroCycle>(&json).expect("cycle"), linked);
}
