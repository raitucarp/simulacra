//! Manage networks: renaming, moving content (threads stay together), merging, and refusing to
//! delete the open or the only network; every change survives a reload of the vault.

use crate::domain::{NetworkId, PostId};
use crate::error::AppError;
use crate::state::store::{AppState, MoveChoice, NetworkNameError, NetworkRefusal};
use crate::storage::{Database, Vault};
use jiff::Timestamp;

const SYSTEMS: &str = "net_systems";
const CREATIVE: &str = "net_creative";

fn with_vault() -> (Vault, AppState) {
    let vault = Vault::spawn(Database::in_memory().expect("db")).expect("vault");
    let state = AppState::fallback_seed(Some(vault.clone()));
    (vault, state)
}

fn network_of(state: &AppState, id: &PostId) -> NetworkId {
    state.get_post(id).expect("a post").network_id.clone()
}

/// A root, a reply, a reply to the reply and an instant repost of the root.
fn thread(state: &mut AppState) -> Vec<PostId> {
    let root = state.submit_post("A thread to move").expect("root");
    let reply = state.submit_reply(&root, "First answer", None, None).expect("reply");
    let deeper = state.submit_reply(&reply, "Answer to the answer", None, None).expect("deeper");
    let repost = state.repost(&root).expect("repost");
    vec![root, reply, deeper, repost]
}

#[test]
fn a_network_is_renamed_like_one_is_named() {
    let (vault, mut state) = with_vault();
    let id = state.active_network_id.clone();
    let taken = state.networks.iter().find(|n| n.id.as_str() == SYSTEMS).expect("systems").name.clone();
    assert!(matches!(state.edit_network(&id, "  ", ""), Err(NetworkNameError::Empty)));
    assert!(matches!(state.edit_network(&id, &taken.to_uppercase(), ""), Err(NetworkNameError::Duplicate(_))));
    state.edit_network(&id, "  My notes ", "  Things I think about. ").expect("rename");
    let edited = state.current_network().expect("open").clone();
    assert_eq!((edited.name.as_str(), edited.slug.as_str(), edited.description.as_str()), ("My notes", "my-notes", "Things I think about."));
    state.edit_network(&id, "my notes", "").expect("its own name in another case is fine");
    let reloaded = AppState::load_from_db(&vault).expect("reload");
    assert_eq!(reloaded.current_network().expect("open").name, "my notes");
}

#[test]
fn moving_a_post_takes_its_whole_thread_and_survives_a_reload() {
    let (vault, mut state) = with_vault();
    let posts = thread(&mut state);
    let from = state.active_network_id.clone();
    let to = NetworkId::new(SYSTEMS);
    let before = state.network_overviews().into_iter().find(|o| o.network.id == to).expect("systems").posts;
    state.add_reaction_as(&posts[0], &state.active_profile_id.clone(), "👍", Timestamp::now()).expect("a reaction");
    let choice = MoveChoice { posts: vec![posts[2].clone()], ..Default::default() }; // a reply deep in the thread
    let report = state.move_network_items(&from, &to, &choice).expect("move");
    assert_eq!(report.posts, posts.len(), "the root, both replies and the repost");
    assert!(posts.iter().all(|id| network_of(&state, id) == to));
    assert!(state.reactions_of(&posts[0]).is_some(), "reactions follow their post");
    let after = state.network_overviews().into_iter().find(|o| o.network.id == to).expect("systems").posts;
    assert_eq!(after, before + posts.len());
    let reloaded = AppState::load_from_db(&vault).expect("reload");
    assert!(posts.iter().all(|id| network_of(&reloaded, id) == to));
}

#[test]
fn agents_and_documents_move_when_chosen() {
    let (_vault, mut state) = with_vault();
    let from = state.active_network_id.clone();
    let to = NetworkId::new(CREATIVE);
    let document = state.add_document("Harbour notes", "Some words").expect("document");
    let agent = state.agents_for_network(&from).first().map(|p| p.id.clone()).expect("an agent");
    let choice = MoveChoice { agents: vec![agent.clone()], documents: vec![document.clone()], ..Default::default() };
    let report = state.move_network_items(&from, &to, &choice).expect("move");
    assert_eq!((report.posts, report.agents, report.documents), (0, 1, 1));
    assert!(state.agents_for_network(&to).iter().any(|p| p.id == agent));
    assert!(state.documents.iter().any(|doc| doc.id == document && doc.network_id == to));
}

#[test]
fn merging_moves_everything_and_trashes_the_empty_network() {
    let (vault, mut state) = with_vault();
    let (from, into) = (NetworkId::new(SYSTEMS), state.active_network_id.clone());
    let held = state.network_overviews().into_iter().find(|o| o.network.id == from).expect("systems");
    let posts: Vec<PostId> = state.every_post().filter(|p| p.network_id == from).map(|p| p.id.clone()).collect();
    assert!(!posts.is_empty() && held.agents > 0 && held.documents > 0);
    let item = state.merge_network(&from, &into, Timestamp::now()).expect("merge");
    assert!(state.networks.iter().all(|n| n.id != from));
    assert!(posts.iter().all(|id| network_of(&state, id) == into));
    assert!(item.bundle().is_some_and(|b| b.posts.is_empty() && b.networks.len() == 1));
    assert!(state.trash_items().any(|kept| kept.id == item.id), "listed in the open network's Trash");
    let reloaded = AppState::load_from_db(&vault).expect("reload");
    assert!(reloaded.networks.iter().all(|n| n.id != from));
    assert_eq!(reloaded.agents_for_network(&into).len(), state.agents_for_network(&into).len());
}

#[test]
fn the_open_and_the_only_network_are_never_deleted() {
    let (_vault, mut state) = with_vault();
    let open = state.active_network_id.clone();
    assert_eq!(state.network_refusal(&open), Some(NetworkRefusal::Open));
    assert!(matches!(state.delete_network(&open, Timestamp::now()), Err(AppError::NetworkKept(_))));
    assert!(matches!(state.merge_network(&open, &NetworkId::new(SYSTEMS), Timestamp::now()), Err(AppError::NetworkKept(_))));
    state.delete_network(&NetworkId::new(SYSTEMS), Timestamp::now()).expect("delete");
    state.delete_network(&NetworkId::new(CREATIVE), Timestamp::now()).expect("delete");
    assert_eq!(state.network_refusal(&open), Some(NetworkRefusal::Only));
    assert_eq!(state.networks.len(), 1);
}
