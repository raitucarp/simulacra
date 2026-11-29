use super::day;
use crate::domain::journey::rhythm::{DAYS_PER_REST, MAX_RESTS};
use crate::domain::journey::{Rhythm, Trophy};
use std::collections::BTreeSet;

fn rhythm(days: impl IntoIterator<Item = i64>, today: i64) -> Rhythm {
    Rhythm::of(&days.into_iter().map(day).collect::<BTreeSet<_>>(), day(today))
}

#[test]
fn active_days_earn_rest_days_up_to_a_few() {
    assert_eq!(rhythm(0..4, 3).rests, 0);
    assert_eq!(rhythm(0..5, 4).rests, 1);
    assert_eq!(rhythm(0..40, 39).rests, MAX_RESTS);
    assert_eq!(rhythm(0..4, 3).days_to_rest(), DAYS_PER_REST - 4);
}

#[test]
fn a_rest_day_holds_the_run() {
    let resting = rhythm([0, 1, 2, 3, 4, 6, 7], 7);
    assert_eq!((resting.run, resting.longest, resting.rests, resting.rests_used), (7, 7, 0, 1));
}

#[test]
fn without_rest_days_a_run_rests_and_nothing_is_lost() {
    let apart = rhythm([0, 1, 5, 6], 6);
    assert_eq!((apart.active_days, apart.run, apart.longest, apart.rests_used), (4, 2, 2, 0));
    let kept = rhythm([0, 1, 2, 3, 4, 20], 20);
    assert_eq!((kept.run, kept.rests, kept.rests_used), (1, 1, 0), "a gap too long to hold keeps the rest day");
}

#[test]
fn today_may_still_be_open_and_later_days_do_not_count() {
    assert_eq!(rhythm([0, 1, 2], 3).run, 3, "yesterday's run still stands");
    assert_eq!(rhythm([0, 1, 2], 4).run, 0, "a full day away without a rest day");
    assert_eq!(rhythm([0, 9], 0).active_days, 1);
    assert_eq!(rhythm([], 0), Rhythm::default());
}

#[test]
fn coming_back_after_a_month_is_a_homecoming() {
    assert_eq!(rhythm([0, 30], 30).homecomings, 0);
    assert_eq!(rhythm([0, 31, 40, 90], 90).homecomings, 2);
    assert_eq!(Trophy::Homecoming.goal(), 1);
}
