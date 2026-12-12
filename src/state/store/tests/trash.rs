//! The Trash (U-09): a deleted post or document leaves the feed, search, the graph and what an
//! export draws from, comes back whole when put back, survives a restart, and is deleted for
//! good with what was kept about it when the Trash is emptied or its time is up.

use crate::domain::data::history::RevisionSubject;
use crate::domain::graph::NodeRef;
use crate::domain::trash::KEEP_DAYS;
use crate::state::graph::GraphScene;
use crate::state::store::AppState;
use crate::storage::{Database, Vault};
use jiff::{SignedDuration, Timestamp};

const WORDS: &str = "Quokka harbour sketches";

fn with_vault() -> (Vault, AppState) {
    let vault = Vault::spawn(Database::in_memory().expect("db")).expect("vault");
    let state = AppState::fallback_seed(Some(vault.clone()));
    (vault, state)
}

fn in_graph(state: &AppState, node: &NodeRef) -> bool {
    GraphScene::of(state).model.nodes().iter().any(|n| &n.node == node)
}

#[test]
fn a_trashed_post_leaves_every_view_and_comes_back_whole() {
    let (vault, mut state) = with_vault();
    let root = state.submit_post("A root thought").expect("post");
    let id = state.submit_reply(&root, WORDS, None, None).expect("reply");
    let replies = state.get_post(&root).expect("root").replies_count;
    state.trash_post(&id, Timestamp::now()).expect("trash");
    assert!(state.get_post(&id).is_none());
    assert_eq!(state.filtered_posts("quokka").count(), 0, "the feed and its search");
    assert!(vault.search_posts("quokka", 5).expect("search").is_empty(), "the full-text search");
    assert!(!in_graph(&state, &NodeRef::Post(id.clone())), "the graph");
    assert!(state.posts().iter().all(|post| post.id != id), "what exports draw from");
    assert_eq!(state.get_post(&root).expect("root").replies_count, replies - 1);
    assert_eq!(state.trash_items().count(), 1);
    let item = state.restore_trashed(id.as_str()).expect("restore");
    assert!(item.is_post() && state.trash_items().next().is_none());
    assert_eq!(state.get_post(&id).expect("back").content, WORDS);
    assert_eq!(state.get_post(&root).expect("root").replies_count, replies, "counted again");
    assert_eq!(vault.search_posts("quokka", 5).expect("search"), vec![id]);
}

#[test]
fn the_trash_survives_a_restart_and_restores_from_there() {
    let (vault, mut state) = with_vault();
    let id = state.submit_post(WORDS).expect("post");
    state.trash_post(&id, Timestamp::now()).expect("trash");
    let mut reloaded = AppState::load_from_db(&vault).expect("reload");
    assert!(reloaded.get_post(&id).is_none());
    assert_eq!(reloaded.trash_items().map(|item| item.id.clone()).collect::<Vec<_>>(), vec![id.to_string()]);
    reloaded.restore_trashed(id.as_str()).expect("restore");
    let again = AppState::load_from_db(&vault).expect("reload");
    assert!(again.get_post(&id).is_some() && again.trash.is_empty());
}

#[test]
fn a_trashed_document_leaves_the_vault_and_the_graph_until_put_back() {
    let (vault, mut state) = with_vault();
    let id = state.add_document("Harbour notes", WORDS).expect("document");
    state.trash_document(&id, Timestamp::now()).expect("trash");
    assert!(state.current_documents().all(|doc| doc.id != id));
    assert!(!in_graph(&state, &NodeRef::Document(id.clone())));
    assert!(AppState::load_from_db(&vault).expect("reload").documents.iter().all(|doc| doc.id != id));
    assert!(!state.restore_trashed(&id).expect("restore").is_post());
    assert!(state.current_documents().any(|doc| doc.id == id && doc.content == WORDS));
    assert!(AppState::load_from_db(&vault).expect("reload").documents.iter().any(|doc| doc.id == id));
}

#[test]
fn emptying_deletes_for_good_with_the_kept_versions() {
    let (vault, mut state) = with_vault();
    let id = state.submit_post(WORDS).expect("post");
    state.edit_post(&id, "edited once").expect("edit");
    state.trash_post(&id, Timestamp::now()).expect("trash");
    assert_eq!(vault.revisions_of(RevisionSubject::Post(id.clone())).expect("versions").len(), 1, "kept while in the Trash");
    assert_eq!(state.empty_trash().expect("empty"), 1);
    assert!(state.trash.is_empty() && state.restore_trashed(id.as_str()).is_err());
    assert!(vault.revisions_of(RevisionSubject::Post(id.clone())).expect("versions").is_empty());
    assert!(AppState::load_from_db(&vault).expect("reload").trash.is_empty());
}

#[test]
fn items_older_than_the_keeping_period_are_purged_when_the_vault_opens() {
    let (vault, mut state) = with_vault();
    let now = Timestamp::now();
    let (old, recent) = (state.submit_post("old thought").expect("post"), state.submit_post("recent thought").expect("post"));
    state.trash_post(&old, now - SignedDuration::from_hours(KEEP_DAYS * 24 + 1)).expect("trash");
    state.trash_post(&recent, now).expect("trash");
    let reloaded = AppState::load_from_db(&vault).expect("reload");
    let left: Vec<String> = reloaded.trash.iter().map(|item| item.id.clone()).collect();
    assert_eq!(left, vec![recent.to_string()]);
}

#[test]
fn an_item_still_live_after_an_unfinished_delete_is_harmless() {
    let (vault, mut state) = with_vault();
    let root = state.submit_post("A root thought").expect("post");
    let id = state.submit_reply(&root, WORDS, None, None).expect("reply");
    let (posts, replies) = (state.posts().len(), state.get_post(&root).expect("root").replies_count);
    // The Trash row is written first; here the delete after it never happened.
    let reply = state.get_post(&id).cloned().expect("reply");
    let item = crate::domain::trash::TrashItem::post(vec![reply], Vec::new(), Timestamp::now()).expect("item");
    vault.save_trash_item(&item).expect("kept");
    state.trash.insert(0, item);
    state.restore_trashed(id.as_str()).expect("restore");
    assert_eq!((state.posts().len(), state.get_post(&root).expect("root").replies_count), (posts, replies), "nothing doubled");
    vault.save_trash_item(&crate::domain::trash::TrashItem::post(vec![state.get_post(&id).cloned().expect("live")], Vec::new(), Timestamp::now()).expect("item")).expect("kept");
    let mut reloaded = AppState::load_from_db(&vault).expect("reload");
    assert!(reloaded.trash.is_empty() && reloaded.get_post(&id).is_some(), "a live item leaves the Trash on load");
    assert_eq!(reloaded.empty_trash().expect("empty"), 0);
}
