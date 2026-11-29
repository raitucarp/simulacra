use super::easing::{breath, settle, settle_after};
use super::{stagger_delay, Speed, Spring, MAX_COMMON, MAX_STAGGERED};
use gpui_kit::SpringState;
use std::time::Duration;

/// Points sampled along a curve.
const SAMPLES: usize = 50;

fn samples() -> impl Iterator<Item = f32> {
    (0..=SAMPLES).map(|step| step as f32 / SAMPLES as f32)
}

#[test]
fn common_transitions_stay_under_the_limit() {
    for speed in Speed::ALL.into_iter().filter(|speed| *speed != Speed::Celebrate) {
        assert!(speed.duration() <= MAX_COMMON, "{speed:?}");
    }
    let mut sorted = Speed::ALL;
    sorted.sort();
    assert!(sorted.windows(2).all(|pair| pair[0].duration() < pair[1].duration()), "slower names take longer");
    let last = stagger_delay(usize::MAX) + Speed::Fast.duration();
    assert!(last <= MAX_COMMON, "the last item of a list has arrived after {last:?}");
}

#[test]
fn a_long_list_stops_staggering() {
    assert_eq!(stagger_delay(0), Duration::ZERO);
    assert!(stagger_delay(1) > Duration::ZERO);
    assert_eq!(stagger_delay(MAX_STAGGERED), stagger_delay(500));
}

#[test]
fn entrances_start_hidden_end_whole_and_never_go_back() {
    let late = settle_after(Duration::from_millis(60), Duration::from_millis(200));
    for curve in [&settle as &dyn Fn(f32) -> f32, &late] {
        assert_eq!((curve(0.0), curve(1.0)), (0.0, 1.0), "reduced motion shows the end: the whole element");
        assert!(samples().zip(samples().skip(1)).all(|(a, b)| curve(a) <= curve(b)), "monotonic");
    }
    assert_eq!(late(0.2), 0.0, "waits its turn");
    assert_eq!(settle_after(Duration::ZERO, Duration::ZERO)(1.0), 1.0);
}

#[test]
fn loops_rest_where_reduced_motion_shows_them() {
    assert!(breath(0.0).abs() < 0.001, "a pulse at rest is fully opaque");
    assert!((breath(0.5) - 1.0).abs() < 0.001);
    assert!(samples().all(|t| (0.0..=1.0).contains(&breath(t))));
}

#[test]
fn springs_settle_quickly() {
    let start = SpringState { position: 0.0, velocity: 0.0 };
    for spring in Spring::ALL {
        let time = spring.config().settle_time(start, 1.0, 0.01);
        assert!(time <= Duration::from_millis(700), "{spring:?} settles in {time:?}");
        let (_, damping) = spring.config().canonical();
        assert_eq!(spring == Spring::Bouncy, damping < 0.9, "only the bouncy spring overshoots visibly");
    }
}
