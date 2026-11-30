//! Tests of the Journey screen: every text resolves in every locale, nothing private reaches
//! the sidebar, celebrations are bounded, and the quest map holds every node.

mod labels;

use super::celebration::{burst, Celebration, PARTICLES};
use super::data::SmallQuest;
use super::widget::shareable;
use crate::domain::journey::quests::{DailyQuest, Objective, Period};
use crate::domain::journey::Metric;

fn small(metric: Metric, period: Period) -> SmallQuest {
    SmallQuest { quest: DailyQuest { period, from: jiff::civil::date(2026, 11, 29), objective: Objective::new(metric, 2) }, progress: 1 }
}

#[test]
fn the_sidebar_shows_no_private_quest() {
    let quests: Vec<SmallQuest> = Metric::ALL.iter().map(|metric| small(*metric, Period::Day)).chain([small(Metric::Posts, Period::Week)]).collect();
    let (shown, hidden) = shareable(&quests);
    assert!(shown.iter().all(|quest| !quest.quest.objective.metric.is_private() && quest.quest.period == Period::Day));
    let private = Metric::ALL.iter().filter(|metric| metric.is_private()).count();
    assert_eq!((shown.len(), hidden), (Metric::ALL.len() - private, private));
    assert!(private >= 3, "journal, focus minutes and Pomodoros");
}

#[test]
fn a_small_quest_is_done_at_its_count() {
    let half = small(Metric::Posts, Period::Day);
    assert!(!half.is_done() && SmallQuest { progress: 2, ..half }.is_done());
}

#[test]
fn particles_start_together_and_fade_away() {
    let start = burst(3, 0.0);
    assert_eq!(start.len(), PARTICLES);
    assert!(start.iter().all(|p| p.offset == (0.0, 0.0) && p.opacity == 1.0 && p.size > 0.0 && p.size <= 1.0));
    assert!(burst(3, 1.0).iter().all(|p| p.opacity == 0.0));
    assert!(burst(3, 9.0) == burst(3, 1.0), "time never runs past the end");
    assert_eq!(burst(3, 0.4), burst(3, 0.4), "the same moment looks the same");
    assert_ne!(burst(3, 0.4), burst(4, 0.4), "each burst is its own");
}

#[test]
fn celebrations_name_what_they_celebrate() {
    rust_i18n::set_locale("en");
    let (heading, line) = Celebration::Level(5, crate::domain::journey::JourneyClass::Sage).words();
    assert_eq!((heading.as_str(), line.as_str()), ("Level 5", "Weigher of Words"));
    let node = &crate::domain::journey::quests::story::ATLAS[0];
    assert_eq!(Celebration::Quest(node).words().1, "The Blank Page");
}
