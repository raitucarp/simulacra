use super::{coach_mark, guides_visible, set_guides_visible, CoachMark, GuideScreen, GuideState};
use crate::i18n::Language;
use crate::state::NavigationTab;
use crate::theme::ThemeTokens;
use std::collections::BTreeSet;
use std::path::Path;

/// Longest guide text: plain sentences people read at a glance.
const MAX_CHARS: usize = 190;
/// Fewest coach marks the app promises.
const MIN_MARKS: usize = 15;

fn translated(key: &str, language: Language) -> String {
    let text = crate::_rust_i18n_try_translate(language.code(), key);
    text.unwrap_or_else(|| panic!("{key} is missing in {}", language.code())).to_string()
}

fn check_text(key: &str) {
    for language in Language::ALL {
        let text = translated(key, language);
        assert!(!text.trim().is_empty() && text.chars().count() <= MAX_CHARS, "{key} in {}: {text:?}", language.code());
    }
}

#[test]
fn every_screen_guide_has_two_to_four_points_in_every_language() {
    for screen in GuideScreen::ALL {
        let points = screen.icons().len();
        assert!((2..=4).contains(&points), "{screen:?} has {points} points");
        check_text(&screen.text_key("title"));
        (1..=points).for_each(|n| check_text(&screen.text_key(&format!("p{n}"))));
        assert!(crate::_rust_i18n_try_translate("en", &screen.text_key(&format!("p{}", points + 1))).is_none(), "{screen:?}: a point without an icon");
    }
}

#[test]
fn every_coach_mark_says_what_and_how_in_every_language() {
    assert!(CoachMark::ALL.len() >= MIN_MARKS);
    for mark in CoachMark::ALL {
        ["title", "what", "how"].into_iter().for_each(|part| check_text(&mark.text_key(part)));
    }
}

#[test]
fn every_guide_has_its_art_and_a_unique_key() {
    let arts = GuideScreen::ALL.iter().map(|s| s.art()).chain(CoachMark::ALL.iter().map(|m| m.art()));
    for art in arts {
        assert!(Path::new("assets").join(art.path()).is_file(), "missing {}", art.path());
    }
    let keys: BTreeSet<&str> = GuideScreen::ALL.iter().map(|s| s.key()).collect();
    assert_eq!(keys.len(), GuideScreen::ALL.len());
    let marks: BTreeSet<&str> = CoachMark::ALL.iter().map(|m| m.key()).collect();
    assert_eq!(marks.len(), CoachMark::ALL.len());
}

#[test]
fn places_lead_to_their_guides() {
    for (tab, screen) in [(NavigationTab::Timeline, GuideScreen::Timeline), (NavigationTab::Knowledge, GuideScreen::Vault), (NavigationTab::Journal, GuideScreen::Journal), (NavigationTab::Search, GuideScreen::Search)] {
        assert_eq!(GuideScreen::of_tab(tab), Some(screen));
    }
    assert_eq!(GuideScreen::of_tab(NavigationTab::Appearance), None, "it opens the settings");
    assert!(GuideScreen::ALL.iter().all(|s| GuideScreen::from_key(s.key()) == Some(*s)));
}

#[test]
fn a_dismissed_card_stays_away_until_asked_for() {
    let mut state = GuideState::default();
    assert!(state.shows(GuideScreen::Tasks, true) && !state.shows(GuideScreen::Tasks, false), "off in the settings");
    assert!(state.dismiss(GuideScreen::Tasks).contains("tasks"));
    assert!(!state.shows(GuideScreen::Tasks, true) && state.shows(GuideScreen::Review, true), "only that screen");
    state.ask(GuideScreen::Tasks);
    assert!(state.shows(GuideScreen::Tasks, true) && state.shows(GuideScreen::Tasks, false), "Help shows it whatever the settings say");
    state.dismiss(GuideScreen::Tasks);
    assert!(!state.shows(GuideScreen::Tasks, true));
    assert!(state.reset().is_empty() && state.shows(GuideScreen::Tasks, true));
}

#[test]
fn remembered_keys_come_back() {
    let keys = BTreeSet::from(["vault".to_string(), "a_screen_of_a_later_version".to_string()]);
    let mut state = GuideState::new(keys);
    assert!(!state.shows(GuideScreen::Vault, true) && state.shows(GuideScreen::Arena, true));
    assert!(state.dismiss(GuideScreen::Arena).contains("a_screen_of_a_later_version"), "kept");
}

#[test]
fn switching_guides_off_hides_the_marks() {
    let theme = ThemeTokens::default();
    assert!(guides_visible() && coach_mark(CoachMark::Grades, &theme).is_some());
    set_guides_visible(false);
    assert!(coach_mark(CoachMark::Grades, &theme).is_none());
    set_guides_visible(true);
}
