//! U-60: likes and reposts are each persona's own. Switching persona shows that persona's
//! heart and repost, pressing them undoes only its own, and the likes go to the Trash and
//! come back with their post or network, also after a restart.

use crate::domain::{NetworkId, PostId, ProfileId};
use crate::state::store::AppState;
use crate::storage::{Database, Vault};
use jiff::Timestamp;

fn with_vault() -> (Vault, AppState) {
    let vault = Vault::spawn(Database::in_memory().expect("db")).expect("vault");
    let state = AppState::fallback_seed(Some(vault.clone()));
    (vault, state)
}

/// The store, a post of someone else's to act on, and a second persona of the user's.
fn two_personas() -> (Vault, AppState, PostId, ProfileId) {
    let (vault, mut state) = with_vault();
    let me = state.active_profile_id.clone();
    let post = state.posts.iter().find(|post| post.author_id != me && !post.is_repost()).expect("a post").id.clone();
    let alt = state.create_human_persona("Tan Malaka", "@tan_malaka", "Dialectician").expect("persona");
    (vault, state, post, alt)
}

#[test]
fn a_like_is_the_acting_personas_own() {
    let (vault, mut state, post, alt) = two_personas();
    let (me, likes) = (state.active_profile_id.clone(), state.get_post(&post).expect("post").likes);
    state.toggle_like(&post);
    state.switch_profile(&alt).expect("switch");
    assert!(!state.is_liked(&post), "the other persona has not liked it");
    state.toggle_like(&post);
    assert_eq!(state.get_post(&post).expect("post").likes, likes + 2, "both likes count");
    state.toggle_like(&post);
    assert_eq!(state.get_post(&post).expect("post").likes, likes + 1, "only this persona's like is taken back");
    let reloaded = AppState::load_from_db(&vault).expect("restart");
    assert!(reloaded.reactions.liked_by(&post, &me) && !reloaded.reactions.liked_by(&post, &alt));
    assert_eq!(reloaded.reactions.rows().count(), state.reactions.rows().count(), "a like is no reaction");
}

#[test]
fn a_repost_is_the_acting_personas_own() {
    let (_vault, mut state, post, alt) = two_personas();
    let count = state.get_post(&post).expect("post").reposts_count;
    state.repost(&post).expect("repost");
    state.switch_profile(&alt).expect("switch");
    assert!(!state.is_reposted(&post), "the icon is not lit for the other persona");
    state.repost(&post).expect("a repost of its own, not an undo");
    assert_eq!(state.get_post(&post).expect("post").reposts_count, count + 2);
    state.repost(&post).expect("undo");
    assert_eq!(state.get_post(&post).expect("post").reposts_count, count + 1);
    assert!(!state.is_reposted(&post));
}

#[test]
fn likes_go_to_the_trash_and_come_back_with_their_post() {
    let (vault, mut state) = with_vault();
    let id = state.submit_post("Liked, then deleted").expect("post");
    state.toggle_like(&id);
    state.trash_post(&id, Timestamp::now()).expect("trash");
    assert!(!state.reactions.all_rows().any(|row| row.post_id == id));
    let mut reloaded = AppState::load_from_db(&vault).expect("restart");
    reloaded.restore_trashed(id.as_str()).expect("restore");
    assert!(reloaded.is_liked(&id) && reloaded.get_post(&id).expect("back").likes == 1);
    assert!(AppState::load_from_db(&vault).expect("restart").is_liked(&id));
}

#[test]
fn likes_come_back_with_a_deleted_network() {
    let (vault, mut state) = with_vault();
    let network = NetworkId::new("net_creative");
    state.switch_network(&network).expect("open it");
    let id = state.submit_post("Liked in a network").expect("post");
    state.toggle_like(&id);
    state.switch_network(&NetworkId::new("net_philosophy")).expect("leave it");
    let item = state.delete_network(&network, Timestamp::now()).expect("delete");
    state.restore_trashed(&item.id).expect("restore");
    assert!(state.reactions.all_rows().any(|row| row.post_id == id && row.is_like()));
    assert!(AppState::load_from_db(&vault).expect("restart").reactions.all_rows().any(|row| row.post_id == id && row.is_like()));
}

#[test]
fn the_example_name_is_offered_until_the_user_gives_theirs() {
    let (vault, mut state) = with_vault();
    assert!(state.needs_your_name(), "a new vault still writes as the example person");
    let issues = state.set_your_name(" x ", "").expect_err("too short");
    assert!(!issues.is_empty() && state.needs_your_name(), "nothing changes when refused");
    let me = state.set_your_name("Sam Rivera", "").expect("named");
    assert_eq!((me.name.as_str(), me.handle.as_str()), ("Sam Rivera", "@sam_rivera"), "the example handle is made from the name");
    assert!(!state.needs_your_name());
    let reloaded = AppState::load_from_db(&vault).expect("restart");
    assert_eq!(reloaded.primary_profile().map(|p| p.name.as_str()), Some("Sam Rivera"));
    assert!(!reloaded.needs_your_name(), "a name the user gave is never asked for again");
    let mut state = reloaded;
    let kept = state.set_your_name("Sam R.", "").expect("renamed");
    assert_eq!(kept.handle, "@sam_rivera", "a handle of the user's own stays when none is typed");
    assert!(state.set_your_name("Sam", "@b").is_err(), "a handle too short is refused");
}
