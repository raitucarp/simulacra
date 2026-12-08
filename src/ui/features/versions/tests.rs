//! The Versions place's pieces that need no window: each entry's picture, its version step,
//! its fold key, the diff mode keys and one side of a side-by-side diff.

use super::diff::DiffMode;
use super::entry::{entry_art, entry_key, step_text};
use crate::domain::data::history::stream::{VersionAuthor, VersionEvent};
use crate::domain::data::history::{Bump, DiffOp, SemVer, VersionMark};
use crate::domain::{PostId, ProfileId};
use crate::ui::illustration::VersionArt;
use gpui_kit::HighlightStyle;

fn event(bump: Bump, mark: Option<VersionMark>, first: bool) -> VersionEvent {
    let author = VersionAuthor { id: ProfileId::new("me"), agent: false };
    let at = crate::time::utc(2026, 11, 2, 9, 0, 0);
    VersionEvent { post: PostId::new("p1"), kind: crate::domain::post::KindKey::Standard, author, title: String::new(), version: None, parent: None, from: Some(SemVer::ORIGINAL), to: SemVer::ORIGINAL.bumped(bump), bump, note: String::new(), at, before: String::new(), after: String::new(), mark, current: true, first }
}

#[test]
fn a_retraction_shows_its_mark_before_anything_else() {
    assert_eq!(entry_art(&event(Bump::Major, Some(VersionMark::Retracted), true)), VersionArt::Retracted);
}

#[test]
fn the_first_revision_has_its_own_picture() {
    assert_eq!(entry_art(&event(Bump::Patch, None, true)), VersionArt::FirstRevision);
    assert_eq!(entry_art(&event(Bump::Patch, Some(VersionMark::Restored), true)), VersionArt::FirstRevision);
}

#[test]
fn later_versions_show_their_bump() {
    assert_eq!(entry_art(&event(Bump::Major, None, false)), VersionArt::BumpMajor);
    assert_eq!(entry_art(&event(Bump::Minor, Some(VersionMark::Revised), false)), VersionArt::BumpMinor);
    assert_eq!(entry_art(&event(Bump::Patch, Some(VersionMark::Unretracted), false)), VersionArt::BumpPatch);
}

#[test]
fn the_step_names_both_numbers_or_only_the_new_one() {
    let step = step_text(&event(Bump::Minor, None, false));
    assert!(step.contains("1.0.0") && step.contains("1.1.0"), "{step}");
    let unknown = VersionEvent { from: None, ..event(Bump::Minor, None, false) };
    let only = step_text(&unknown);
    assert!(only.contains("1.1.0") && !only.contains("1.0.0"), "{only}");
}

#[test]
fn every_version_of_a_post_folds_on_its_own() {
    let minor = event(Bump::Minor, None, false);
    let major = event(Bump::Major, None, false);
    assert_ne!(entry_key(&minor), entry_key(&major));
    assert!(entry_key(&minor).starts_with("p1@"));
}

#[test]
fn diff_modes_have_distinct_keys() {
    assert_eq!(DiffMode::ALL.len(), 2);
    assert_ne!(DiffMode::ALL[0].key(), DiffMode::ALL[1].key());
    assert_eq!(DiffMode::default(), DiffMode::Inline);
}

#[test]
fn each_side_keeps_its_own_words_and_marks_the_changed_ones() {
    let ops = [DiffOp::Same("Care is ".into()), DiffOp::Removed("effort".into()), DiffOp::Added("attention".into()), DiffOp::Same(".".into())];
    let (before, marked) = super::diff::side_text(&ops, true, HighlightStyle::default());
    assert_eq!(before, "Care is effort.");
    assert_eq!(marked.iter().map(|(range, _)| &before[range.clone()]).collect::<Vec<_>>(), vec!["effort"]);
    let (after, marked) = super::diff::side_text(&ops, false, HighlightStyle::default());
    assert_eq!(after, "Care is attention.");
    assert_eq!(marked.len(), 1);
}

#[test]
fn rules_publications_and_boards_say_what_they_are() {
    use crate::domain::post::KindKey;
    use super::entry::kind_badge;
    let keys: Vec<&str> = [KindKey::Rule, KindKey::Publication, KindKey::Frame].into_iter().filter_map(kind_badge).map(|(_, key)| key).collect();
    assert_eq!(keys, vec!["versions.kind.rule", "versions.kind.publication", "versions.kind.frame"]);
    assert!(kind_badge(KindKey::Standard).is_none() && kind_badge(KindKey::Question).is_none(), "a post needs no badge");
}
