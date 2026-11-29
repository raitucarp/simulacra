use super::{at, day, event, many};
use crate::domain::journey::quests::daily::WEEKLY_COUNT;
use crate::domain::journey::quests::{daily_quests, weekly_quests, Period};
use crate::domain::journey::{EventKind, Metric};
use std::collections::HashSet;

#[test]
fn the_draw_has_the_asked_size_without_repeats() {
    for count in 1..=5 {
        let quests = daily_quests(&[], day(0), count);
        let metrics: HashSet<Metric> = quests.iter().map(|quest| quest.objective.metric).collect();
        assert_eq!((quests.len(), metrics.len()), (count, count));
    }
    assert_eq!(weekly_quests(&[], day(0)).len(), WEEKLY_COUNT);
}

#[test]
fn the_draw_stays_the_same_all_day_and_changes_with_the_day() {
    let morning = daily_quests(&[], day(3), 3);
    let busy: Vec<_> = many(EventKind::Post, 5, 3);
    assert_eq!(daily_quests(&busy, day(3), 3), morning, "what is done today does not redraw");
    assert!((1..8).any(|offset| daily_quests(&[], day(3 + offset), 3).iter().map(|q| q.objective).ne(morning.iter().map(|q| q.objective))));
    assert_eq!(weekly_quests(&[], day(2)), weekly_quests(&[], day(3)), "one draw a week");
}

#[test]
fn most_quests_suit_what_the_user_did_lately_and_one_stretches() {
    let mut lately = many(EventKind::Post, 3, -2);
    lately.extend(many(EventKind::Review, 2, -1));
    for offset in 0..10 {
        let quests = daily_quests(&lately, day(offset), 3);
        let familiar = quests.iter().filter(|quest| matches!(quest.objective.metric, Metric::Posts | Metric::Writing | Metric::Reviews)).count();
        assert_eq!(familiar, 2, "day {offset}: {quests:?}");
    }
}

#[test]
fn a_quest_counts_its_own_days_and_is_recognised_once() {
    let quest = daily_quests(&many(EventKind::Task, 3, -1), day(0), 1)[0];
    assert_eq!((quest.period, quest.objective.metric, quest.from, quest.to()), (Period::Day, Metric::Tasks, day(0), day(0)));
    let yesterday = many(EventKind::Task, 5, -1);
    assert_eq!(quest.progress(&yesterday), 0);
    assert!(quest.completed(&yesterday, at(0, 0)).is_none());
    let today = many(EventKind::Task, 2, 0);
    let done = quest.completed(&today, at(0, 0)).expect("done");
    assert_eq!((done.kind, done.source.as_str(), done.amount), (EventKind::Quest, "daily:2026-11-01:tasks", quest.reward()));
}

#[test]
fn a_week_runs_from_monday_to_sunday() {
    let quest = weekly_quests(&[], day(4))[0];
    assert_eq!((quest.from.weekday().to_monday_zero_offset(), quest.to()), (0, quest.from + crate::time::days(6)));
    assert!((quest.from..=quest.to()).contains(&day(4)));
    assert!(quest.source().starts_with("weekly:"));
    let sunday = event(EventKind::Post, "p", 1);
    assert!(quest.progress(&[sunday]) <= quest.objective.count);
}
