use super::{at, day, event, many};
use crate::domain::journal::{JournalBook, RecordId};
use crate::domain::journey::engine::{Journey, Today};
use crate::domain::journey::history::Sources;
use crate::domain::journey::pomodoro::PomodoroCycle;
use crate::domain::journey::quests::LineId;
use crate::domain::journey::*;
use crate::domain::{Post, Profile};

fn today(offset: i64) -> Today {
    Today { day: day(offset), now: at(offset, 60), class: JourneyClass::Scholar, daily_quests: 3 }
}

fn posts(count: u32, offset: i64) -> Vec<Post> {
    (0..count)
        .map(|i| {
            let mut post = Post::create(format!("p{offset}_{i}"), "net", Profile::new_primary("u", "User", "@user"), "a thought").expect("a post");
            post.created_at = at(offset, i64::from(i));
            post
        })
        .collect()
}

fn sources<'a>(posts: &'a [Post], book: &'a JournalBook, cycles: &'a [PomodoroCycle]) -> Sources<'a> {
    Sources { posts: posts.iter().collect(), documents: vec![], reviews: &[], journal: book, revisions: &[], credences: vec![], debates: &[], experiments: &[], goals: &[], cycles }
}

#[test]
fn the_first_reading_is_the_backfill_and_the_next_finds_nothing() {
    let (history, book) = (posts(30, -20), JournalBook::default());
    let mut journey = Journey::default();
    assert!(!journey.is_backfilled());
    let gains = journey.read(&sources(&history, &book, &[]), &today(0));
    assert!(journey.is_backfilled());
    assert_eq!(gains.events.len(), 30);
    assert!(gains.awards.iter().any(|award| award.id() == "wordsmith_bronze"));
    assert_eq!(gains.level, Some(journey.state.level.level));
    let again = journey.read(&sources(&history, &book, &[]), &today(0));
    assert!(again.is_empty() && again.xp == 0 && again.level.is_none());
}

#[test]
fn a_reload_gives_the_same_journey() {
    let (history, book) = (posts(12, 0), JournalBook::default());
    let mut journey = Journey::default();
    journey.read(&sources(&history, &book, &[]), &today(0));
    let restored = Journey::restored(journey.events.clone(), journey.awards.clone(), journey.quests.clone(), journey.profile.clone(), Vec::new(), day(0));
    assert_eq!(restored, journey);
}

#[test]
fn living_on_moves_the_story_and_pays_for_it() {
    let (mut history, book) = (Vec::new(), JournalBook::default());
    let mut journey = Journey::default();
    journey.read(&sources(&history, &book, &[]), &today(0));
    history.extend(posts(1, 1));
    let gains = journey.read(&sources(&history, &book, &[]), &today(1));
    let quests: Vec<&str> = gains.events.iter().filter(|e| e.kind == EventKind::Quest).map(|e| e.source.as_str()).collect();
    assert!(quests.contains(&"blank_page"), "{quests:?}");
    assert_eq!(gains.completed().count(), 1);
    assert!(gains.xp >= 10 + 30);
    assert_eq!(journey.state.xp, gains.xp);
}

#[test]
fn a_level_is_celebrated_once_even_when_xp_comes_in_steps() {
    let mut journey = Journey::default();
    let first = journey.take_in(many(EventKind::Debate, 4, 0), &today(0));
    assert_eq!(first.level, Some(2));
    assert_eq!(journey.take_in(vec![event(EventKind::Task, "t", 0)], &today(0)).level, None);
}

#[test]
fn the_days_quests_are_recognised_once() {
    let mut journey = Journey::default();
    journey.take_in(many(EventKind::Post, 3, -1), &today(-1));
    let done = journey.take_in(many(EventKind::Post, 4, 0), &today(0));
    let daily = done.events.iter().filter(|e| e.source.starts_with("daily:")).count();
    assert!(daily >= 1, "{:?}", done.events);
    let again = journey.take_in(many(EventKind::Post, 2, 0), &today(0));
    assert!(again.events.is_empty(), "known events and known quests change nothing: {:?}", again.events);
}

#[test]
fn roads_are_taken_through_the_journey() {
    let mut journey = Journey::default();
    assert!(journey.take_road(LineId::Atlas, "blank_page", "river", at(0, 0)).is_empty());
    journey.take_in(Vec::new(), &today(0));
    let mut busy = many(EventKind::Post, 4, 1);
    busy.extend(many(EventKind::Post, 4, 2));
    journey.take_in(busy.clone(), &today(2));
    journey.take_in(many(EventKind::Reply, 3, 3).into_iter().chain(many(EventKind::Reply, 3, 4)).collect(), &today(4));
    assert!(!journey.take_road(LineId::Atlas, "first_bearing", "river", at(5, 0)).is_empty());
    assert_eq!(journey.quests.current(LineId::Atlas).map(|(node, _)| node.id), Some("river_mouth"));
}

#[test]
fn a_planted_pomodoro_is_read_as_an_event() {
    let book = JournalBook::default();
    let mut journey = Journey::default();
    journey.plant(PomodoroCycle { id: RecordId::new("c"), day: day(0), started_at: at(0, 0), ended_at: at(0, 25), minutes: 25, link: None });
    let cycles = journey.cycles.clone();
    let gains = journey.read(&sources(&[], &book, &cycles), &today(0));
    assert_eq!(gains.events.iter().filter(|e| e.kind == EventKind::Pomodoro).map(|e| e.amount).sum::<u32>(), 25);
    assert_eq!(journey.state.tally.focus_minutes, 25);
}

#[test]
fn a_reset_forgets_and_does_not_read_the_past_again() {
    let (history, book) = (posts(20, -5), JournalBook::default());
    let mut journey = Journey::default();
    journey.read(&sources(&history, &book, &[]), &today(0));
    journey.reset(at(0, 60));
    assert_eq!((journey.state.xp, journey.awards.len()), (0, 0));
    let gains = journey.read(&sources(&history, &book, &[]), &today(0));
    assert!(gains.events.is_empty() && journey.state.xp == 0);
}
