use super::{at, day, event, many};
use crate::domain::journey::badges::{badge, BADGES};
use crate::domain::journey::quests::{QuestBook, QuestRecord, QuestStatus};
use crate::domain::journey::quests::LineId;
use crate::domain::journey::*;
use std::collections::HashSet;

fn state_of(events: &[JourneyEvent]) -> JourneyState {
    JourneyState::fold(events, day(0))
}

#[test]
fn there_are_about_forty_badges_with_unique_ids_and_rising_goals() {
    assert_eq!(BADGES.len(), 42);
    let ids: HashSet<String> = BADGES.iter().map(|badge| badge.id()).collect();
    assert_eq!(ids.len(), BADGES.len());
    for family in Family::ALL {
        let goals: Vec<u32> = BADGES.iter().filter(|badge| badge.family == *family).map(|badge| badge.goal).collect();
        assert!(goals.len() >= 2 && goals.windows(2).all(|pair| pair[0] < pair[1]), "{}: {goals:?}", family.key());
    }
    assert!(BADGES.iter().all(|b| badge(&b.id()) == Some(*b) && Award::from_id(&b.id()) == Some(Award::Badge(*b))));
}

#[test]
fn badges_are_earned_at_their_count() {
    let bronze = badge("wordsmith_bronze").expect("a badge");
    let nine = state_of(&many(EventKind::Post, 9, 0));
    assert!(!bronze.is_earned(&nine.tally));
    assert_eq!(bronze.progress(&nine.tally), 9);
    let ten = state_of(&many(EventKind::Post, 10, 0));
    assert!(bronze.is_earned(&ten.tally));
    assert_eq!(bronze.progress(&state_of(&many(EventKind::Post, 40, 0)).tally), 10, "progress stops at the goal");
    let hours = state_of(&[event(EventKind::Focus, "f", 0).amount(299)]);
    assert!(!badge("deep_work_bronze").expect("a badge").is_earned(&hours.tally), "4 h 59 min is not five hours");
}

#[test]
fn every_family_can_be_earned_from_its_own_events() {
    for family in Family::ALL {
        let events: Vec<JourneyEvent> = EventKind::ALL.iter().flat_map(|kind| many(*kind, 3, 0)).map(|e| e.amount(90)).collect();
        assert!(family.measure(&state_of(&events).tally) > 0, "{} counts nothing", family.key());
    }
}

#[test]
fn awards_are_new_once_and_kept_for_good() {
    let state = state_of(&many(EventKind::Import, 1, 0));
    let mut book = AwardBook::default();
    let earned = book.newly_earned(&state, &QuestBook::default());
    assert_eq!(earned, [Award::Badge(badge("librarian_bronze").expect("a badge"))]);
    earned.iter().for_each(|award| book.keep(*award, at(0, 0)));
    assert!(book.newly_earned(&state, &QuestBook::default()).is_empty());
    book.keep(earned[0], at(3, 0));
    assert_eq!(book.earned_at(earned[0]), Some(at(0, 0)), "the first time counts");
    assert!(book.has(earned[0]) && book.len() == 1 && !book.is_empty());
}

#[test]
fn there_are_fifteen_trophies_and_none_comes_for_free() {
    assert_eq!(Trophy::ALL.len(), 15);
    let empty = JourneyState::default();
    for trophy in Trophy::ALL {
        assert!(!trophy.is_earned(&empty, &QuestBook::default()), "{}", trophy.key());
        assert_eq!(Award::from_id(&trophy.id()), Some(Award::Trophy(*trophy)));
    }
    assert_eq!(Award::from_id("trophy_of_a_newer_version"), None);
}

#[test]
fn trophies_read_the_whole_journey() {
    let books = QuestBook(vec![
        QuestRecord { status: QuestStatus::Done, completed_at: Some(at(0, 0)), ..QuestRecord::started(LineId::Atlas, "open_atlas", at(0, 0)) },
    ]);
    let empty = JourneyState::default();
    assert!(Trophy::Cartographer.is_earned(&empty, &books));
    let variety: Vec<JourneyEvent> = EventKind::ALL.iter().flat_map(|kind| many(*kind, 1, 0)).collect();
    assert!(Trophy::FullCircle.is_earned(&state_of(&variety), &QuestBook::default()));
    let year: Vec<JourneyEvent> = (0..12).map(|month| event(EventKind::Post, &format!("m{month}"), month * 31)).collect();
    assert!(Trophy::FourSeasons.is_earned(&JourneyState::fold(&year, day(400)), &QuestBook::default()));
}
