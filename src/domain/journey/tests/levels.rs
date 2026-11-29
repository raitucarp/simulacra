use crate::domain::journey::class::TITLE_LEVELS;
use crate::domain::journey::*;

#[test]
fn the_curve_is_smooth_and_its_inverse_is_exact() {
    assert_eq!([1, 2, 3, 10].map(xp_for_level), [0, 60, 160, 1_980]);
    let steps: Vec<u64> = (1..60).map(|level| xp_for_level(level + 1) - xp_for_level(level)).collect();
    assert!(steps.windows(2).all(|pair| pair[1] - pair[0] == 40), "each level takes 40 XP more than the last");
    for level in 1..300 {
        assert_eq!(level_of(xp_for_level(level)), level);
        assert_eq!(level_of(xp_for_level(level + 1) - 1), level, "one XP short of the next");
    }
}

#[test]
fn progress_between_levels_adds_up() {
    let progress = LevelProgress::of(100);
    assert_eq!((progress.level, progress.into, progress.span), (2, 40, 100));
    assert!((progress.share() - 0.4).abs() < f32::EPSILON);
    assert_eq!(LevelProgress::default(), LevelProgress { level: 1, into: 0, span: 60 });
}

#[test]
fn titles_come_with_levels() {
    assert_eq!([1, 4, 5, 11, 12, 25, 39, 40, 99].map(title_rank), [0, 0, 1, 1, 2, 3, 3, 4, 4]);
    assert_eq!(TITLE_LEVELS[0], 1, "everyone has a title from the start");
}

#[test]
fn the_suggested_class_follows_the_strongest_attributes() {
    let mut scores = AttributeScores::default();
    assert_eq!(suggested_class(&scores), JourneyClass::Scholar, "nothing yet: the first class");
    (0..10).for_each(|_| scores.feed(EventKind::Debate, 25));
    assert_eq!(suggested_class(&scores), JourneyClass::Orator);
    (0..60).for_each(|_| scores.feed(EventKind::Pomodoro, 20));
    (0..20).for_each(|_| scores.feed(EventKind::Garden, 30));
    assert_eq!(suggested_class(&scores), JourneyClass::Artisan);
}

#[test]
fn every_class_has_two_attributes_and_a_line() {
    for class in JourneyClass::ALL {
        let [a, b] = class.favours();
        assert_ne!(a, b);
        assert!(!quests::LineId::of_class(*class).nodes().is_empty());
    }
}
