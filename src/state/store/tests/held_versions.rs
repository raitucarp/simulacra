//! The Versions link: arranging a publication keeps a version the stream lists, a rule's
//! history is found though it is off the timeline, and a frame board keeps a version per
//! change of its pieces. None of them can be switched back to an older version.

use crate::domain::data::history::SemVer;
use crate::domain::frames::{Place, Quadrant, ToolKey};
use crate::domain::post::KindKey;
use crate::domain::publish::{FormatKey, PublicationSpec, TargetKind};
use crate::domain::rules::{RuleAction, RuleLimits, RuleScope, RuleSpec, Trigger};
use crate::domain::PostId;
use crate::error::AppError;
use crate::state::store::{read_only_history, AppState};
use jiff::Timestamp;

fn first_posts(state: &AppState, n: usize) -> Vec<PostId> {
    state.current_network_posts().filter(|post| !post.is_locked() && post.kind.is_standard()).take(n).map(|post| post.id.clone()).collect()
}

fn archive_liked() -> RuleSpec {
    RuleSpec { scope: RuleScope::Matching, when: Trigger::Liked, conditions: vec![], then: vec![RuleAction::Archive], enabled: true, limits: RuleLimits::default(), recipe: None }
}

#[test]
fn arranging_a_publication_keeps_a_version_the_stream_lists() {
    let mut state = AppState::new_in_memory();
    let id = state.create_publication(PublicationSpec::titled("Field notes", "en")).expect("created");
    state.add_to_publication(&id, first_posts(&state, 2)).expect("added");
    let revisions = state.post_revisions(&id);
    assert_eq!(revisions.len(), 1);
    assert_eq!(revisions[0].content, "Field notes", "the version before holds the title alone");
    let events = state.version_events();
    let event = events.iter().find(|event| event.post == id).expect("listed in the stream");
    assert_eq!(event.kind, KindKey::Publication);
    assert!(event.after.starts_with("Field notes\n\n- "), "{}", event.after);
    assert_eq!(event.after.lines().filter(|line| line.starts_with("- ")).count(), 2);
    assert!(read_only_history(state.publications.get(&id).expect("kept")));
}

#[test]
fn renaming_a_publication_keeps_a_version_but_a_release_does_not() {
    let mut state = AppState::new_in_memory();
    let id = state.create_publication(PublicationSpec::titled("Draft", "en")).expect("created");
    state.edit_publication(&id, |spec| spec.meta.title = "Essays".into()).expect("renamed");
    assert_eq!(state.post_revisions(&id).len(), 1);
    state.record_release(&id, TargetKind::Folder, FormatKey::Html, "out", Timestamp::now()).expect("released");
    assert_eq!(state.post_revisions(&id).len(), 1, "a release changes nothing it holds");
    assert_eq!(state.publications.spec(&id).map(|spec| spec.releases.len()), Some(1), "the release history stays its own");
    assert_ne!(state.post_head(&id).map(|head| head.version), Some(SemVer::ORIGINAL));
}

#[test]
fn a_rules_history_is_found_though_it_is_off_the_timeline() {
    let mut state = AppState::new_in_memory();
    let id = state.save_rule(archive_liked(), "When a post is liked, archive it").expect("saved");
    state.update_rule(&id, archive_liked(), "When a post is liked, archive it at once", Timestamp::now()).expect("updated");
    assert!(state.get_post(&id).is_none());
    let rule = state.post_or_rule(&id).expect("found among the rules");
    assert!(read_only_history(rule));
    let head = state.post_head(&id).expect("the version the rule shows");
    assert_ne!(head.version, SemVer::ORIGINAL);
    assert_eq!(state.post_revisions(&id).len(), 1);
    assert_eq!(state.post_version_events(&id).first().map(|event| event.kind), Some(KindKey::Rule));
}

#[test]
fn a_frame_board_keeps_a_version_per_change_of_its_pieces() {
    let mut state = AppState::new_in_memory();
    let frame = state.start_frame(ToolKey::Eisenhower, "What first?", None).expect("started");
    let piece = state.add_piece(&frame, Place::Quadrant(Quadrant::TopLeft), "Pay the bill").expect("piece");
    assert_eq!(state.post_revisions(&frame)[0].content, "What first?", "the board before held the question alone");
    let other = state.add_piece(&frame, Place::Quadrant(Quadrant::BottomRight), "Sort the drawer").expect("piece");
    state.move_piece(&frame, &piece, Place::Quadrant(Quadrant::TopRight)).expect("moved");
    state.remove_piece(&frame, &other).expect("taken off");
    assert_eq!(state.post_revisions(&frame).len(), 4, "add, add, move, take off");
    let shown = state.frame_text(state.get_post(&frame).expect("frame"));
    assert!(shown.starts_with("What first?\n\n") && shown.contains("- Pay the bill") && !shown.contains("Sort the drawer"), "{shown}");
    let events = state.post_version_events(&frame);
    assert_eq!((events.len(), events[0].kind), (4, KindKey::Frame));
    assert_eq!(events[0].after, shown);
}

#[test]
fn a_change_that_leaves_the_board_text_alone_keeps_no_version() {
    let mut state = AppState::new_in_memory();
    let frame = state.start_frame(ToolKey::Eisenhower, "What first?", None).expect("started");
    state.add_piece(&frame, Place::Quadrant(Quadrant::TopLeft), "Pay the bill").expect("piece");
    state.set_frame_mode(&frame, "any").expect("mode");
    assert_eq!(state.post_revisions(&frame).len(), 1);
    let kept = state.post_revisions(&frame).remove(0);
    assert_eq!(state.switch_post_head(&frame, &kept.id, Timestamp::now()).err(), Some(AppError::PostImmutable), "a board's versions are a record");
}
