use crate::domain::journal::focus::timer::{MS_PER_MINUTE, SUSPEND_GAP_MS};
use crate::domain::journal::focus::Phase;
use crate::domain::journey::pomodoro::{Pomodoro, PomodoroPlan, Stage};
use crate::domain::preferences::JourneyPrefs;

const MIN: i64 = MS_PER_MINUTE;

fn plan() -> PomodoroPlan {
    PomodoroPlan::of(&JourneyPrefs::default())
}

/// Ticks once a minute from `now` until a period ends; the cycle, when it ended and the period.
fn run_to_end(mut cycle: Pomodoro, mut now: i64) -> (Pomodoro, i64, Stage) {
    for _ in 0..500 {
        now += MIN;
        let (next, ended) = cycle.tick(now);
        cycle = next;
        if let Some(ended) = ended {
            return (cycle, now, ended.stage);
        }
    }
    panic!("the period never ended")
}

#[test]
fn the_default_plan_is_the_classic_one() {
    assert_eq!(plan(), PomodoroPlan { work: 25, short_break: 5, long_break: 15, rounds: 4, auto_start: false });
    assert_eq!(Stage::ALL.map(|stage| plan().minutes(stage)), [25, 5, 15]);
}

#[test]
fn a_set_is_four_work_periods_with_a_long_break_after() {
    let mut cycle = Pomodoro::new(PomodoroPlan { auto_start: true, ..plan() }).start(0);
    let mut now = 0;
    let mut stages = Vec::new();
    for _ in 0..9 {
        let (next, at, stage) = run_to_end(cycle, now);
        (cycle, now) = (next, at);
        stages.push(stage);
    }
    use Stage::{LongBreak as L, ShortBreak as S, Work as W};
    assert_eq!(stages, [W, S, W, S, W, S, W, L, W]);
    assert_eq!(cycle.done, 1, "a new set began after the long break");
}

#[test]
fn without_auto_start_the_next_period_waits() {
    let (cycle, _, stage) = run_to_end(Pomodoro::new(plan()).start(0), 0);
    assert_eq!((stage, cycle.stage, cycle.done, cycle.is_under_way()), (Stage::Work, Stage::ShortBreak, 1, false));
    assert_eq!(cycle.remaining(0), 5 * MIN);
    assert_eq!(cycle.skip_break().stage, Stage::Work);
    assert_eq!(cycle.skip_break().done, 1, "skipping a break keeps the work");
    assert_eq!(Pomodoro::new(plan()).skip_break().stage, Stage::Work, "only a break can be skipped");
}

#[test]
fn the_end_tells_how_long_it_ran_even_after_a_change_of_plan() {
    let cycle = Pomodoro::new(plan()).start(1_000).with_plan(PomodoroPlan { work: 50, ..plan() });
    let (_, ended) = cycle.tick(1_000 + MIN).0.tick(1_000 + 2 * MIN);
    assert!(ended.is_none());
    let mut cycle = cycle;
    let mut found = None;
    for minute in 1..=30 {
        let (next, ended) = cycle.tick(1_000 + minute * MIN);
        cycle = next;
        found = found.or(ended);
    }
    let ended = found.expect("ended");
    assert_eq!((ended.minutes, ended.started_at), (25, 1_000));
}

#[test]
fn pausing_resuming_and_voiding() {
    let running = Pomodoro::new(plan()).start(0);
    assert!(running.is_running());
    let paused = running.tick(MIN).0.toggle(10 * MIN);
    assert!(paused.is_under_way() && !paused.is_running());
    assert_eq!(paused.remaining(200 * MIN), 15 * MIN, "a pause stops the clock");
    let resumed = paused.toggle(60 * MIN);
    assert!(resumed.is_running() && resumed.remaining(60 * MIN) == 15 * MIN);
    let voided = resumed.void();
    assert_eq!((voided.stage, voided.done, voided.is_under_way()), (Stage::Work, 0, false));
    assert_eq!(voided.remaining(0), 25 * MIN, "ready again, with nothing taken away");
    assert_eq!(Pomodoro { done: 3, ..voided }.reset().done, 0);
}

#[test]
fn a_sleeping_computer_pauses_the_period() {
    let cycle = Pomodoro::new(plan()).start(0).tick(5 * MIN).0;
    let cycle = cycle.tick(5 * MIN + 1).0;
    let (slept, ended) = cycle.tick(5 * MIN + SUSPEND_GAP_MS + MIN);
    assert!(ended.is_none() && !slept.is_running());
    assert_eq!(slept.timer.map(|timer| timer.phase), Some(Phase::Paused { suspended: true }));
}

#[test]
fn progress_runs_from_nothing_to_the_whole() {
    let ready = Pomodoro::new(plan());
    assert_eq!((ready.progress(9 * MIN), ready.tick(0).1), (0.0, None));
    let running = ready.start(0);
    assert!((running.progress(5 * MIN) - 0.2).abs() < 0.01);
}
