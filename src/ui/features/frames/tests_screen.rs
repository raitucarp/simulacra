//! The Frames screen: its picture for no frames yet, its words in every language, and the
//! "Changed …" line of a listed frame.

use super::screen::{changed_line, EMPTY_ART};
use crate::domain::frames::ToolKey;
use crate::domain::PostId;
use crate::i18n::Language;
use crate::state::store::FrameListing;
use crate::ui::illustration::EmptyKey;
use std::path::Path;

const WORDS: [&str; 7] = ["nav.frames", "frames.screen.title", "frames.screen.new", "frames.screen.empty.title", "frames.screen.empty.hint", "frames.screen.changed", "frames.screen.count_other"];

#[test]
fn no_frames_shows_its_own_picture() {
    assert_eq!(EMPTY_ART, EmptyKey::FramesEmpty);
    assert!(EmptyKey::ALL.contains(&EMPTY_ART));
    assert!(Path::new("assets").join(EMPTY_ART.path()).is_file(), "{} is drawn", EMPTY_ART.path());
}

#[test]
fn the_screen_speaks_every_language() {
    for language in Language::ALL {
        for key in WORDS {
            assert!(crate::_rust_i18n_try_translate(language.code(), key).is_some(), "{key} missing in {}", language.code());
        }
    }
}

#[test]
fn a_listed_frame_says_when_it_changed() {
    let listing = FrameListing { id: PostId::new("f1"), tool: ToolKey::Eisenhower, question: "What first?".into(), pieces: 2, changed: crate::time::utc(2026, 11, 3, 9, 0, 0) };
    let line = changed_line(&listing);
    assert!(!line.is_empty() && !line.contains("frames.screen") && !line.contains("%{when}"), "{line}");
}
