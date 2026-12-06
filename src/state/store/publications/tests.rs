//! Publications in the store: publication posts stay off the timeline but are found by id,
//! posts are added once, releases are numbered, and the book reads the chain's posts.

use crate::domain::post::PostKind;
use crate::domain::publish::{FormatKey, PublicationSpec, TargetKind};
use crate::domain::data::history::SemVer;
use crate::domain::PostId;
use crate::state::store::AppState;
use jiff::Timestamp;

fn first_posts(state: &AppState, n: usize) -> Vec<PostId> {
    state.current_network_posts().filter(|post| !post.is_locked() && post.kind.is_standard()).take(n).map(|post| post.id.clone()).collect()
}

#[test]
fn a_publication_post_is_kept_off_the_timeline() {
    let mut state = AppState::new_in_memory();
    let before = state.posts.len();
    let id = state.create_publication(PublicationSpec::titled("Field notes", "en")).expect("created");
    assert_eq!(state.posts.len(), before);
    assert!(state.get_post(&id).is_none());
    assert_eq!(state.post_or_rule(&id).map(|post| post.content.as_str()), Some("Field notes"));
    assert!(matches!(state.publications.get(&id).map(|post| &post.kind), Some(PostKind::Publication(_))));
}

#[test]
fn posts_are_added_once_and_the_title_follows_the_metadata() {
    let mut state = AppState::new_in_memory();
    let id = state.create_publication(PublicationSpec::titled("Draft", "en")).expect("created");
    let posts = first_posts(&state, 3);
    assert_eq!(state.add_to_publication(&id, posts.clone()).expect("added"), 3);
    assert_eq!(state.add_to_publication(&id, posts.clone()).expect("added"), 0);
    state.edit_publication(&id, |spec| {
        spec.meta.title = "Essays".into();
        spec.meta.subtitle = "On walking".into();
    }).expect("edited");
    assert_eq!(state.publications.get(&id).map(|post| post.content.as_str()), Some("Essays\nOn walking"));
    assert!(state.publications.holding(&posts[0]).any(|post| post.id == id));
}

#[test]
fn releases_are_numbered_and_the_book_reads_the_chain() {
    let mut state = AppState::new_in_memory();
    let id = state.create_publication(PublicationSpec::titled("Zine", "en")).expect("created");
    let posts = first_posts(&state, 2);
    state.add_to_publication(&id, posts.clone()).expect("added");
    let now = Timestamp::UNIX_EPOCH;
    assert_eq!(state.record_release(&id, TargetKind::Folder, FormatKey::Html, "out", now).expect("released"), SemVer::ORIGINAL);
    state.add_to_publication(&id, first_posts(&state, 3)).expect("added");
    assert_eq!(state.record_release(&id, TargetKind::Folder, FormatKey::Html, "out", now).expect("released"), SemVer::new(1, 1, 0));
    let book = state.publication_book(&id, SemVer::ORIGINAL, now).expect("book");
    assert_eq!(book.pieces.len(), 3);
    assert_eq!(book.pieces[0].post.as_ref().map(|(post, _)| post), Some(&posts[0]));
}

#[test]
fn the_demo_publication_is_on_the_shelf_not_the_timeline() {
    let state = AppState::new_in_memory();
    let id = PostId::new(crate::state::seed::SEED_PUBLICATION_ID);
    assert!(state.get_post(&id).is_none());
    let spec = state.publications.spec(&id).expect("the demo publication");
    assert!(spec.post_ids().iter().all(|post| state.get_post(post).is_some()));
    let book = state.publication_book(&id, SemVer::ORIGINAL, Timestamp::UNIX_EPOCH).expect("its book");
    assert_eq!(book.pieces.len(), spec.post_ids().len() + 2, "its posts, an interlude and a separator");
}
