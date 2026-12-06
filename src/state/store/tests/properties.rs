//! Post properties in the store: a change of the user's own post is a patch version that keeps
//! the earlier properties in the kept record; on an agent's post the user's properties are
//! annotations and make no version; backlinks group by key; recent keys and property edges.

use super::locked::locked_post;
use crate::domain::data::history::{PostRecord, SemVer};
use crate::domain::post::properties::{PostProperty, PropertyEdit, PropertyProblem};
use crate::domain::{Post, PostId};
use crate::state::store::{AppState, PostEdit, PropertySave};

fn at(hour: i8) -> jiff::Timestamp {
    crate::time::utc(2026, 12, 6, hour, 0, 0)
}

fn add(state: &mut AppState, id: &PostId, key: &str, value: &PostId) -> Result<PropertySave, PropertyProblem> {
    state.edit_properties(id, &PropertyEdit::Add(PostProperty::new(key, value.clone())), at(10))
}

fn version(state: &AppState, id: &PostId) -> Option<SemVer> {
    state.get_post(id).and_then(|post| post.extras.head.as_ref()).map(|head| head.version)
}

fn agent_post(state: &mut AppState, text: &str) -> PostId {
    let agent = state.user_profiles.iter().find(|p| p.is_agent()).cloned().expect("a seeded agent");
    let post = Post::create("agent_says", state.active_network_id.as_str(), agent.id.as_str(), text).expect("a post");
    state.publish_batch(vec![post]).expect("published");
    PostId::new("agent_says")
}

#[test]
fn editing_properties_makes_a_patch_version() {
    let mut state = AppState::new_in_memory();
    let claim = state.submit_post("Habits compound.").expect("posted");
    let source = state.submit_post("Atomic Habits, chapter one.").expect("posted");
    let kept = add(&mut state, &claim, "Source", &source).expect("added");
    let PropertySave::Version(revision) = kept else { panic!("the user's post takes a new version") };
    assert_eq!(version(&state, &claim), Some(SemVer::new(1, 0, 1)));
    assert_eq!(PostRecord::parse(&revision.record_json).and_then(|record| record.properties), None, "the version it showed had none");
    assert_eq!(state.get_post(&claim).expect("post").extras.properties[0].key, "source");
    let next = state.submit_post("Then: systems over goals.").expect("posted");
    add(&mut state, &claim, "next", &next).expect("added");
    state.edit_properties(&claim, &PropertyEdit::Move { from: 1, to: 0 }, at(11)).expect("moved");
    assert_eq!(version(&state, &claim), Some(SemVer::new(1, 0, 3)));
    let keys: Vec<String> = state.get_post(&claim).expect("post").extras.properties.iter().map(|p| p.key.clone()).collect();
    assert_eq!(keys, ["next", "source"]);
    state.edit_post_version(&claim, &PostEdit::text("Habits compound, slowly."), at(12)).expect("saved").expect("changed");
    assert_eq!(state.get_post(&claim).expect("post").extras.properties.len(), 2, "a text edit keeps the properties");
    assert_eq!(add(&mut state, &claim, "source", &source), Err(PropertyProblem::Duplicate));
    assert_eq!(add(&mut state, &claim, "source", &PostId::new("nowhere")), Err(PropertyProblem::MissingPost));
    state.edit_properties(&claim, &PropertyEdit::Remove(0), at(13)).expect("removed");
    assert!(state.get_post(&claim).expect("post").extras.annotations.is_empty());
}

#[test]
fn on_an_agents_post_properties_are_annotations() {
    let mut state = AppState::new_in_memory();
    let theirs = agent_post(&mut state, "Error is a privation.");
    let mine = state.submit_post("Spinoza on error.").expect("posted");
    assert_eq!(add(&mut state, &theirs, "see also", &mine), Ok(PropertySave::Annotation));
    let post = state.get_post(&theirs).expect("post");
    assert!(post.extras.head.is_none(), "no version: the agent's post is never edited");
    assert!(post.extras.properties.is_empty() && post.extras.annotations.len() == 1);
    assert_eq!(state.property_backlinks(&mine)[0].posts, vec![theirs.clone()]);
    state.edit_properties(&theirs, &PropertyEdit::Remove(0), at(11)).expect("removed");
    assert!(state.get_post(&theirs).expect("post").extras.annotations.is_empty());
}

#[test]
fn a_locked_post_has_no_properties_on_either_side() {
    let mut state = AppState::new_in_memory();
    let locked = locked_post(&mut state);
    let open = state.submit_post("Out in the open.").expect("posted");
    assert_eq!(add(&mut state, &locked, "source", &open), Err(PropertyProblem::Locked));
    assert_eq!(add(&mut state, &open, "source", &locked), Err(PropertyProblem::MissingPost));
}

#[test]
fn backlinks_group_by_key_and_keys_are_recent_first() {
    let mut state = AppState::new_in_memory();
    let target = state.submit_post("The hard problem of consciousness.").expect("posted");
    let users: Vec<PostId> = (0..4).map(|n| state.submit_post(&format!("Thought {n}")).expect("posted")).collect();
    add(&mut state, &users[0], "source", &target).expect("added");
    add(&mut state, &users[1], "source", &target).expect("added");
    add(&mut state, &users[2], "source", &target).expect("added");
    add(&mut state, &users[3], "counterargument", &target).expect("added");
    add(&mut state, &users[3], "example", &users[0]).expect("added");
    let groups = state.property_backlinks(&target);
    assert_eq!(groups.iter().map(|g| (g.key.as_str(), g.posts.len())).collect::<Vec<_>>(), [("source", 3), ("counterargument", 1)]);
    assert_eq!(groups[0].posts[0], users[2], "newest first within a key");
    assert_eq!(state.recent_property_keys(2), ["example", "counterargument"]);
    assert_eq!(state.property_key_uses().len(), 5);
    let among = state.property_edges_among(&[users[3].clone(), users[0].clone()]);
    assert_eq!(among.len(), 1, "only edges with both ends in the set");
    assert_eq!((among[0].key.as_str(), &among[0].to), ("example", &users[0]));
    assert_eq!(state.property_edges_from(&[users[3].clone()]).len(), 2);
}
