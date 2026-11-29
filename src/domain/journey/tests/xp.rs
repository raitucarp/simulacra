use super::{day, event, many};
use crate::domain::journey::attribute::feeds;
use crate::domain::journey::xp::{base_xp, Taper, FULL_PER_DAY};
use crate::domain::journey::*;

#[test]
fn every_activity_earns_and_feeds_whole_shares() {
    for kind in EventKind::ALL {
        let xp = base_xp(&event(*kind, "x", 0));
        assert!(xp > 0, "{} earns nothing", kind.key());
        let shares: u64 = feeds(*kind).iter().map(|(_, share)| share).sum();
        assert_eq!(shares, if kind.is_activity() { 100 } else { 0 }, "{}", kind.key());
    }
}

#[test]
fn focus_earns_by_the_minute_and_a_pomodoro_a_little_more() {
    let focus = |minutes| base_xp(&event(EventKind::Focus, "f", 0).amount(minutes));
    let pomodoro = |minutes| base_xp(&event(EventKind::Pomodoro, "p", 0).amount(minutes));
    assert_eq!([focus(1), focus(25), focus(50), focus(9_000)], [1, 12, 25, 90]);
    assert!(pomodoro(25) > focus(25));
    assert_eq!(base_xp(&event(EventKind::Garden, "g", 0).amount(2)), 30, "evergreen earns twice budding");
    assert_eq!(base_xp(&event(EventKind::Quest, "q", 0).amount(150)), 150);
}

#[test]
fn a_long_day_tapers_but_never_stops_earning() {
    let mut taper = Taper::default();
    let xp: Vec<u32> = many(EventKind::Post, FULL_PER_DAY + 3, 0).iter().map(|e| taper.xp(e)).collect();
    assert!(xp[..FULL_PER_DAY as usize].iter().all(|xp| *xp == 10));
    assert!(xp[FULL_PER_DAY as usize..].iter().all(|xp| *xp == 5));
    assert_eq!(taper.xp(&event(EventKind::Post, "tomorrow", 1)), 10, "a new day starts afresh");
    assert_eq!(taper.xp(&event(EventKind::Reply, "other", 0)), 8, "kinds taper apart");
}

#[test]
fn the_fold_does_not_depend_on_the_order() {
    let mut events = many(EventKind::Post, 15, 0);
    events.extend(many(EventKind::Reply, 4, 1));
    events.push(event(EventKind::Journal, "j", 2));
    let state = JourneyState::fold(&events, day(2));
    events.reverse();
    assert_eq!(JourneyState::fold(&events, day(2)), state);
    assert_eq!(state.xp, 12 * 10 + 3 * 5 + 4 * 8 + 15);
    assert_eq!((state.xp_on(day(1)), state.xp_on(day(5))), (32, 0));
    assert_eq!(state.tally.active_days(), 3);
    assert_eq!(state.level, LevelProgress::of(state.xp));
}

#[test]
fn quests_give_xp_but_no_activity() {
    let state = JourneyState::fold(&[event(EventKind::Quest, "blank_page", 0).amount(30)], day(0));
    assert_eq!((state.xp, state.tally.activities(), state.tally.active_days(), state.rhythm.run), (30, 0, 0, 0));
}

#[test]
fn private_kinds_are_the_journal_and_focus() {
    let private: Vec<&str> = EventKind::ALL.iter().filter(|kind| kind.is_private()).map(|kind| kind.key()).collect();
    assert_eq!(private, ["journal", "focus", "pomodoro"]);
    assert!(Metric::Journal.is_private() && Metric::FocusMinutes.is_private() && Metric::Pomodoros.is_private());
    assert!(!Metric::Writing.is_private() && !Metric::Anything.is_private() && !Metric::ActiveDays.is_private());
}
