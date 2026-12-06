//! Immutable posts and the Versions place: every change is a version, delete becomes retract
//! (and taking it back is a version too), restoring keeps every version, agents revise their
//! own posts with a changelog note, and the stream lists it all.

use crate::domain::data::history::stream::{DateWindow, StreamFilter, WhoFilter};
use crate::domain::data::history::{Bump, SemVer, VersionMark};
use crate::domain::post::correction::CorrectionKind;
use crate::domain::{Post, PostId, Profile, ProfileId};
use crate::error::AppError;
use crate::state::store::{AppState, PostEdit};
use jiff::Timestamp;

fn at(day: i8, hour: i8) -> Timestamp {
    crate::time::utc(2026, 11, day, hour, 0, 0)
}

fn immutable_state() -> AppState {
    let mut state = AppState::new_in_memory();
    let mut prefs = state.preferences().clone();
    prefs.writing.immutable_posts = true;
    state.update_preferences(prefs);
    state
}

fn with_agent(state: &mut AppState) -> PostId {
    let mut agent = Profile::new_agent("ada", "Ada", "@ada", "historian");
    agent.network_id = Some(state.active_network_id.clone());
    state.user_profiles.push(agent);
    let mut post = Post::create("ada_post", state.active_network_id.clone(), "ada", "Attention is effort, held long enough.").expect("post");
    post.created_at = at(1, 9);
    state.insert_reply_after_parent(post).expect("stored");
    PostId::new("ada_post")
}

#[test]
fn an_immutable_post_is_never_deleted_or_switched_back() {
    let mut state = immutable_state();
    let id = state.submit_post("Habits compound.").unwrap();
    assert_eq!(state.delete_post(&id), Err(AppError::PostImmutable));
    state.edit_post_version(&id, &PostEdit::text("Habits compound, slowly."), at(2, 9)).unwrap();
    let kept = state.post_revisions(&id).remove(0);
    assert_eq!(state.switch_post_head(&id, &kept.id, at(2, 10)).err(), Some(AppError::PostImmutable));
    assert!(state.get_post(&id).is_some(), "the post stays");
}

#[test]
fn a_single_post_can_be_locked_while_the_setting_is_off() {
    let mut state = AppState::new_in_memory();
    let id = state.submit_post("Habits compound.").unwrap();
    assert!(!state.is_immutable_post(&id));
    assert_eq!(state.set_post_immutable(&id, true), Ok(true));
    assert_eq!(state.set_post_immutable(&id, true), Ok(false));
    assert!(state.is_immutable_post(&id));
    assert_eq!(state.delete_post(&id), Err(AppError::PostImmutable));
    state.set_post_immutable(&id, false).unwrap();
    assert!(state.delete_post(&id).is_ok(), "unlocked, it deletes again");
}

#[test]
fn retracting_is_a_major_version_and_taking_it_back_another() {
    let mut state = immutable_state();
    let id = state.submit_post("The moon is made of cheese.").unwrap();
    let mark = state.mark_correction(&id, CorrectionKind::Retracted, "It is rock.", at(2, 9)).unwrap();
    assert_eq!(mark.reason, "It is rock.");
    let head = state.post_head(&id).unwrap();
    assert_eq!((head.version, head.mark, head.note.as_str()), (SemVer::new(2, 0, 0), Some(VersionMark::Retracted), "It is rock."));
    let post = state.get_post(&id).unwrap();
    assert_eq!((post.content.as_str(), post.extras.correction.as_ref().map(|c| c.kind)), ("The moon is made of cheese.", Some(CorrectionKind::Retracted)));
    state.withdraw_correction(&id).unwrap();
    let head = state.post_head(&id).unwrap();
    assert_eq!((head.version, head.mark), (SemVer::new(3, 0, 0), Some(VersionMark::Unretracted)));
    assert!(state.get_post(&id).unwrap().extras.correction.is_none());
    let kept = state.post_revisions(&id);
    assert_eq!(kept.len(), 2, "the original and the retracted version are kept");
    let events = state.post_version_events(&id);
    let marks: Vec<Option<VersionMark>> = events.iter().map(|e| e.mark).collect();
    assert_eq!(marks, vec![Some(VersionMark::Unretracted), Some(VersionMark::Retracted)], "each version keeps its mark");
}

#[test]
fn outside_immutable_mode_a_retraction_stays_a_plain_mark() {
    let mut state = AppState::new_in_memory();
    let id = state.submit_post("The moon is made of cheese.").unwrap();
    state.mark_correction(&id, CorrectionKind::Retracted, "It is rock.", at(2, 9)).unwrap();
    assert!(state.get_post(&id).unwrap().extras.head.is_none() && state.post_revisions(&id).is_empty());
}

#[test]
fn restoring_an_old_version_adds_a_version_and_keeps_every_other() {
    let mut state = immutable_state();
    let id = state.submit_post("Habits compound.").unwrap();
    state.edit_post_version(&id, &PostEdit::text("Attention is the rarest generosity."), at(2, 9)).unwrap();
    let original = state.post_revisions(&id).remove(0);
    let restored = state.restore_as_new_version(&id, &original.id, "back to v1.0.0", at(3, 9)).unwrap();
    assert!(restored.is_some());
    let post = state.get_post(&id).unwrap();
    let head = post.extras.head.clone().unwrap();
    assert_eq!((post.content.as_str(), head.version, head.mark), ("Habits compound.", SemVer::new(3, 0, 0), Some(VersionMark::Restored)));
    assert_eq!(state.post_revisions(&id).len(), 2);
    assert_eq!(state.restore_as_new_version(&id, &state.post_revisions(&id)[1].id, "", at(4, 9)), Ok(None), "the text shown already");
}

#[test]
fn an_agent_revises_only_its_own_post_and_the_original_stays() {
    let mut state = AppState::new_in_memory();
    let theirs = with_agent(&mut state);
    let mine = state.submit_post("Mine.").unwrap();
    assert!(state.agent_revise_post(&mine, "Changed by an agent.", "", at(2, 9)).is_err(), "never the user's post");
    let kept = state.agent_revise_post(&theirs, "Attention is waiting, not effort.", "Changelog: I confused effort with care.\nmore", at(2, 9)).unwrap().expect("a version");
    assert_eq!(kept.content, "Attention is effort, held long enough.");
    let head = state.post_head(&theirs).unwrap();
    assert_eq!((head.mark, head.note.as_str()), (Some(VersionMark::Revised), "Changelog: I confused effort with care."));
    assert_eq!(head.bump, Some(Bump::between("Attention is effort, held long enough.", "Attention is waiting, not effort.")));
    assert_eq!(state.agent_revise_post(&theirs, " Attention is waiting, not effort. ", "", at(3, 9)), Ok(None));
    assert!(state.edit_post_version(&theirs, &PostEdit::text("The user cannot."), at(3, 9)).is_err(), "agents' posts stay theirs");
}

#[test]
fn an_agent_drafts_the_note_of_a_version_without_one() {
    let mut state = AppState::new_in_memory();
    let id = state.submit_post("Habits compound.").unwrap();
    state.edit_post_version(&id, &PostEdit::text("Habits compound, slowly and then all at once."), at(2, 9)).unwrap();
    let head = state.post_head(&id).unwrap();
    assert_eq!(state.set_head_note(&id, &head.id, "  Added how they compound \n"), Ok(true));
    assert_eq!(state.post_head(&id).unwrap().note, "Added how they compound");
    assert_eq!(state.set_head_note(&id, &head.id, "Another"), Ok(false), "a note is never replaced");
}

#[test]
fn agents_rethink_answered_posts_that_are_old_and_quiet() {
    let mut state = AppState::new_in_memory();
    let theirs = with_agent(&mut state);
    let ada = ProfileId::new("ada");
    assert_eq!(state.revisable_post(&ada, at(5, 9)), None, "nobody answered it yet");
    let reply = Post::create_reply("r1", state.active_network_id.clone(), "user_main", "Is it?", theirs.clone(), None, None).unwrap();
    state.insert_reply_after_parent(reply).unwrap();
    assert_eq!(state.revisable_post(&ada, at(1, 20)), None, "too young");
    assert_eq!(state.revisable_post(&ada, at(5, 9)), Some(theirs.clone()));
    state.agent_revise_post(&theirs, "Attention is waiting.", "", at(5, 9)).unwrap();
    assert_eq!(state.revisable_post(&ada, at(6, 9)), None, "revised lately");
    assert_eq!(state.revisable_post(&ada, at(13, 9)), Some(theirs));
}

#[test]
fn the_stream_lists_every_versioned_post_and_filters_by_author() {
    let mut state = AppState::new_in_memory();
    let theirs = with_agent(&mut state);
    let mine = state.submit_post("Habits compound.").unwrap();
    state.edit_post_version(&mine, &PostEdit::text("Habits compound!"), at(2, 9)).unwrap();
    state.edit_post_version(&mine, &PostEdit::text("Habits compound, slowly, then all at once, like interest."), at(3, 9)).unwrap();
    state.agent_revise_post(&theirs, "Attention is waiting.", "rethought", at(4, 9)).unwrap();
    let events = state.version_events();
    let steps: Vec<(String, SemVer)> = events.iter().map(|e| (e.post.as_str().to_string(), e.to)).collect();
    assert_eq!(steps, vec![(theirs.as_str().into(), SemVer::new(2, 0, 0)), (mine.as_str().into(), SemVer::new(1, 1, 0)), (mine.as_str().into(), SemVer::new(1, 0, 1))]);
    assert!(events[0].author.agent && !events[1].author.agent);
    assert!(events[2].first && !events[1].first);
    let tz = jiff::tz::TimeZone::UTC;
    let now = at(4, 12);
    assert_eq!(StreamFilter { who: WhoFilter::Mine, ..StreamFilter::default() }.apply(&events, now, &tz).len(), 2);
    assert_eq!(StreamFilter { who: WhoFilter::Agent(ProfileId::new("ada")), ..StreamFilter::default() }.apply(&events, now, &tz).len(), 1);
    assert_eq!(StreamFilter { bump: Some(Bump::Patch), ..StreamFilter::default() }.apply(&events, now, &tz).len(), 1);
    assert_eq!(StreamFilter { window: DateWindow::Today, ..StreamFilter::default() }.apply(&events, now, &tz).len(), 1);
}
