//! A deleted network (or the example content) in the Trash: it leaves with everything it held,
//! comes back whole when put back (also after a restart), and goes for good with every trace.

use crate::domain::data::history::RevisionSubject;
use crate::domain::trash::{TrashKind, KEEP_DAYS};
use crate::domain::NetworkId;
use crate::state::store::AppState;
use crate::storage::{Database, Vault};
use jiff::{SignedDuration, Timestamp};

const CREATIVE: &str = "net_creative";

fn with_vault() -> (Vault, AppState) {
    let vault = Vault::spawn(Database::in_memory().expect("db")).expect("vault");
    let state = AppState::fallback_seed(Some(vault.clone()));
    (vault, state)
}

fn held_by(state: &AppState, id: &NetworkId) -> (usize, usize, usize) {
    let posts = state.every_post().filter(|p| &p.network_id == id).count();
    (posts, state.agents_for_network(id).len(), state.documents.iter().filter(|d| &d.network_id == id).count())
}

#[test]
fn a_deleted_network_goes_to_the_trash_whole_and_comes_back() {
    let (vault, mut state) = with_vault();
    let id = NetworkId::new(CREATIVE);
    state.switch_network(&id).expect("open it");
    state.add_document("Studio notes", "Colour studies").expect("document");
    state.submit_post("A post of mine").expect("post");
    state.switch_network(&NetworkId::new("net_philosophy")).expect("leave it");
    let held = held_by(&state, &id);
    assert!(held.0 >= 2 && held.1 > 0 && held.2 == 1);
    let item = state.delete_network(&id, Timestamp::now()).expect("delete");
    assert_eq!(item.kind(), TrashKind::Network);
    assert!(state.networks.iter().all(|n| n.id != id));
    assert_eq!(held_by(&state, &id), (0, 0, 0), "nothing of it is left in use");
    let reloaded = AppState::load_from_db(&vault).expect("restart");
    assert_eq!(held_by(&reloaded, &id), (0, 0, 0), "not even the seed agents come back");
    assert!(reloaded.trash_items().any(|kept| kept.id == item.id));
    let mut reloaded = reloaded;
    reloaded.restore_trashed(&item.id).expect("restore");
    assert!(reloaded.networks.iter().any(|n| n.id == id));
    assert_eq!(held_by(&reloaded, &id), held);
    assert!(reloaded.trash.iter().all(|kept| kept.id != item.id));
    assert_eq!(held_by(&AppState::load_from_db(&vault).expect("restart"), &id), held);
}

#[test]
fn a_network_put_back_under_a_taken_name_gets_a_free_one() {
    let (_vault, mut state) = with_vault();
    let id = NetworkId::new(CREATIVE);
    let name = state.networks.iter().find(|n| n.id == id).expect("creative").name.clone();
    let item = state.delete_network(&id, Timestamp::now()).expect("delete");
    state.create_network(&name).expect("the same name again");
    state.restore_trashed(&item.id).expect("restore");
    assert_eq!(state.networks.iter().find(|n| n.id == id).expect("back").name, format!("{name} (2)"));
}

#[test]
fn emptying_deletes_a_network_for_good_with_its_traces() {
    let (vault, mut state) = with_vault();
    let id = NetworkId::new(CREATIVE);
    state.switch_network(&id).expect("open it");
    let post = state.submit_post("Draft one").expect("post");
    state.edit_post(&post, "Draft two").expect("edit");
    state.switch_network(&NetworkId::new("net_philosophy")).expect("leave it");
    let item = state.delete_network(&id, Timestamp::now()).expect("delete");
    assert_eq!(vault.revisions_of(RevisionSubject::Post(post.clone())).expect("versions").len(), 1, "kept while in the Trash");
    assert!(state.empty_trash().expect("empty") >= 1);
    assert!(state.restore_trashed(&item.id).is_err());
    assert!(vault.revisions_of(RevisionSubject::Post(post)).expect("versions").is_empty());
    assert!(AppState::load_from_db(&vault).expect("restart").trash.is_empty());
}

#[test]
fn a_network_past_its_keeping_period_is_purged_at_load() {
    let (vault, mut state) = with_vault();
    let gone = Timestamp::now() - SignedDuration::from_hours(24 * (KEEP_DAYS + 1));
    state.delete_network(&NetworkId::new(CREATIVE), gone).expect("delete");
    let reloaded = AppState::load_from_db(&vault).expect("restart");
    assert!(reloaded.trash.is_empty(), "purged when the vault opened");
}

#[test]
fn example_content_is_removed_at_once_and_put_back_from_the_trash() {
    let (vault, mut state) = with_vault();
    let open = state.active_network_id.clone();
    let mine = state.submit_post("My own words").expect("post");
    let plan = state.example_content();
    assert!(!plan.posts.is_empty() && !plan.agents.is_empty() && !plan.documents.is_empty());
    assert!(!plan.networks.contains(&open), "the open network stays");
    let networks = state.networks.len();
    let item = state.remove_example_content(Timestamp::now()).expect("remove");
    assert_eq!(item.kind(), TrashKind::Examples);
    assert!(state.example_content().is_empty());
    assert!(state.get_post(&mine).is_some(), "the user's own posts stay");
    assert_eq!(state.networks.len(), networks - plan.networks.len());
    assert!(AppState::load_from_db(&vault).expect("restart").example_content().is_empty(), "no seed comes back");
    state.restore_trashed(&item.id).expect("restore");
    assert_eq!(state.example_content(), plan);
    assert_eq!(state.networks.len(), networks);
}
