use super::{step_after, TOUR};
use crate::i18n::Language;
use std::path::Path;

/// Longest body: one line of plain language.
const MAX_CHARS: usize = 160;

#[test]
fn the_tour_has_seven_illustrated_steps_in_every_language() {
    assert_eq!(TOUR.len(), 7);
    assert!(TOUR.iter().any(|step| step.key == super::CONNECT_STEP), "U-21: the tour connects a model");
    for step in TOUR {
        assert!(Path::new("assets").join(step.art.path()).is_file(), "{}: missing {}", step.key, step.art.path());
        for language in Language::ALL {
            for part in ["title", "body"] {
                let key = step.text_key(part);
                let text = crate::_rust_i18n_try_translate(language.code(), &key).unwrap_or_else(|| panic!("{key} is missing in {}", language.code()));
                assert!(!text.trim().is_empty() && text.chars().count() <= MAX_CHARS, "{key} in {}: {text}", language.code());
            }
        }
    }
}

#[test]
fn stepping_stays_within_the_tour() {
    assert_eq!(step_after(0, -1), 0);
    assert_eq!(step_after(0, 1), 1);
    assert_eq!(step_after(TOUR.len() - 1, 1), TOUR.len() - 1);
    assert_eq!(step_after(3, -1), 2);
}
