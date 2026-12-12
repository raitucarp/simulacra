use super::{busy, install, NAMES};
use crate::domain::post::PostStatus;
use crate::state::AppState;
use crate::storage::{SettingKey, Vault};
use jiff::Timestamp;
use serde_json::{json, Value};
use std::path::PathBuf;

/// A vault in a folder of its own, removed with it.
struct Profile {
    folder: PathBuf,
    vault: Option<Vault>,
}

impl Profile {
    fn new() -> Self {
        let folder = std::env::temp_dir().join(format!("simulacra-fixture-test-{}", uuid::Uuid::new_v4().simple()));
        std::fs::create_dir_all(&folder).expect("a folder");
        let state = AppState::with_db_path(folder.join("simulacra.db"));
        Self { folder, vault: state.db.clone() }
    }

    fn vault(&self) -> &Vault {
        self.vault.as_ref().expect("a vault")
    }

    fn load(&self, name: &str, now: Timestamp) -> AppState {
        install(self.vault(), name, now).unwrap_or_else(|err| panic!("{name}: {err}"));
        AppState::from_vault(Ok(self.vault().clone()))
    }
}

impl Drop for Profile {
    fn drop(&mut self) {
        self.vault = None;
        let _ = std::fs::remove_dir_all(&self.folder);
    }
}

fn now() -> Timestamp {
    crate::time::utc(2026, 11, 27, 10, 12, 0)
}

/// A post without the random ids of its versions.
fn without_revision_ids(post: &crate::domain::Post) -> Value {
    let mut post = serde_json::to_value(post).expect("a post");
    if let Some(extras) = post.get_mut("extras").and_then(Value::as_object_mut) {
        extras.remove("head");
    }
    post
}

/// Everything the vault holds that a set writes, as comparable JSON and text.
fn contents(state: &AppState, vault: &Vault) -> Value {
    let book = vault.load_journal_book().expect("journal");
    let learning = vault.load_learning().expect("learning");
    json!({
        "posts": state.posts().iter().map(without_revision_ids).collect::<Vec<_>>(),
        "scheduled": serde_json::to_value(state.scheduled_posts()).expect("scheduled"),
        "documents": serde_json::to_value(state.documents()).expect("documents"),
        "profiles": state.user_profiles.iter().map(|profile| profile.id.as_str().to_string()).collect::<Vec<_>>(),
        "preferences": serde_json::to_value(state.preferences()).expect("preferences"),
        "reactions": state.reactions.rows().count(),
        "journal": format!("{book:?}"),
        "learning": format!("{:?}{:?}{:?}", learning.goals, learning.palaces, learning.sessions),
        "shelf": format!("{:?}", vault.load_saved_shelf().expect("shelf")),
        "deck": format!("{:?}", vault.load_review_deck().expect("deck")),
        "beliefs": format!("{:?}", vault.load_belief_book().expect("beliefs")),
        "cycles": format!("{:?}", vault.load_journey().expect("journey").cycles),
    })
}

#[test]
fn loading_a_set_twice_leaves_the_same_vault() {
    for name in NAMES {
        let profile = Profile::new();
        let once = profile.load(name, now());
        let first = contents(&once, profile.vault());
        let twice = profile.load(name, now());
        let second = contents(&twice, profile.vault());
        for (key, value) in first.as_object().expect("an object") {
            assert!(value == &second[key], "{name}: `{key}` differs after loading again");
        }
        assert!(twice.onboarding_done() && !twice.scheduler_enabled(), "{name}: quiet");
    }
}

#[test]
fn the_demo_holds_every_kind_of_record() {
    let profile = Profile::new();
    let state = profile.load("demo", now());
    let vault = profile.vault();
    assert!(state.posts().iter().any(|post| post.id.as_str() == "demo_p36"));
    assert_eq!(state.canvas_spec(&crate::domain::PostId::new(super::canvas::CANVAS)).map(|spec| (spec.items.len(), spec.links.len())), Some((5, 4)), "the demo canvas");
    assert!(state.posts().iter().all(|post| post.created_at <= now() && post.lifecycle.status != PostStatus::Scheduled));
    assert_eq!(state.scheduled_posts().len(), 2);
    assert!(state.posts().iter().any(AppState::is_capture), "the inbox has captures");
    assert!(state.documents().len() >= 6);
    let (book, learning, journey) = (vault.load_journal_book().expect("journal"), vault.load_learning().expect("learning"), vault.load_journey().expect("journey"));
    assert!(!book.entries.is_empty() && book.checkins.len() > 10 && !book.sessions.is_empty() && !book.capsules.is_empty());
    assert!(learning.goals.len() == 2 && learning.palaces.len() == 1 && learning.sessions.len() == 2);
    assert_eq!(journey.cycles.len(), 9);
    let deck = vault.load_review_deck().expect("deck");
    assert!(deck.items.len() == 8 && !deck.log.is_empty());
    let shelf = vault.load_saved_shelf().expect("shelf");
    assert!(shelf.bookmarks.len() == 4 && shelf.entries.len() == 5);
    assert!(!vault.load_belief_book().expect("beliefs").revisions.is_empty());
    assert!(profile.folder.join(super::PICTURE_PATH).is_file());
}

#[test]
fn the_other_sets_are_fuller_and_emptier() {
    let profile = Profile::new();
    let busy = profile.load("busy", now());
    assert!(busy.posts().len() > busy::POSTS && busy.documents().len() > busy::DOCUMENTS);
    let empty = profile.load("empty", now());
    assert!(empty.posts().is_empty() && empty.documents().is_empty());
    assert!(empty.user_profiles.iter().all(|profile| profile.is_human_persona()));
    assert!(!empty.networks.is_empty());
    assert!(install(profile.vault(), "nothing", now()).is_err());
}

#[test]
fn the_previous_vault_is_kept() {
    let profile = Profile::new();
    let mut state = AppState::from_vault(Ok(profile.vault().clone()));
    state.submit_post("Mine, before the demo.").expect("published");
    let kept = install(profile.vault(), "demo", now()).expect("installed");
    let before = AppState::with_db_path(&kept);
    assert!(before.posts().iter().any(|post| post.content == "Mine, before the demo."));
    let after = AppState::from_vault(Ok(profile.vault().clone()));
    assert!(after.posts().iter().all(|post| post.content != "Mine, before the demo."));
    assert_eq!(profile.vault().get_setting(SettingKey::OnboardingDone).expect("read").as_deref(), Some("true"));
}

#[test]
fn the_canvas_and_alchemy_sets_add_to_the_demo() {
    let profile = Profile::new();
    let state = profile.load("alchemy", now());
    let (canvas, frame) = (crate::domain::PostId::new(super::canvas::CANVAS), crate::domain::PostId::new(super::canvas::FRAME));
    let spec = state.canvas_spec(&canvas).expect("the demo canvas");
    assert!(spec.holds(&frame) && spec.items.len() == 7 && spec.links.len() == 5, "the frame and the sticky note on the board");
    assert_eq!(state.frame_pieces(&frame).len(), 4);
    assert_eq!(state.alchemies().count(), 3);
}

#[test]
fn the_publications_set_has_a_book_published_once_and_changed_since() {
    let profile = Profile::new();
    let state = profile.load("publications", now());
    let (post, spec) = state.network_publications().find(|(post, _)| post.content.starts_with(super::publications::TITLE)).expect("the book");
    assert_eq!(spec.releases.len(), 1, "published once");
    assert!(spec.entries.iter().any(|entry| entry.item == crate::domain::publish::EntryItem::Separator));
    assert!(!spec.since_last(&spec.snapshot(&|id| state.shown_version(id))).is_empty(), "changed since");
    assert_eq!(state.post_version_events(&post.id).len(), 2, "two changes kept as versions");
}

#[test]
fn the_threads_set_has_a_conversation_five_replies_deep() {
    let profile = Profile::new();
    let state = profile.load("threads", now());
    let root = state.get_post(&crate::domain::PostId::new(super::threads::ROOT)).expect("the conversation");
    let conversation = crate::state::build_conversation(&state, root, crate::state::ReplyLimits::UNLIMITED);
    assert_eq!((conversation.total, conversation.rows.iter().map(|row| row.depth).max()), (20, Some(5)));
    assert_eq!(state.backlinks(&root.id).len(), 2, "linked and quoted");
    assert_eq!(state.property_backlinks(&root.id).len(), 1, "a source of another post");
}
