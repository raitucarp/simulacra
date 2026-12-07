//! The Text studio place's list: shaped posts first, then the newest; sealed posts never.

use super::locked::locked_post;
use crate::domain::text_ops::TextStudio;
use crate::state::store::AppState;

#[test]
fn shaped_posts_come_first_and_sealed_ones_never() {
    let mut state = AppState::new_in_memory();
    let sealed = locked_post(&mut state);
    let plain = state.submit_post("A plain   post\nwith two lines").expect("post");
    let shaped = state.submit_post("A shaped post").expect("post");
    let mut studio = TextStudio::default();
    studio.stack.push("cut_up");
    studio.stack.push("erasure");
    state.save_text_studio(&shaped, studio).expect("saved");
    let rows = state.studio_rows(usize::MAX);
    assert_eq!(rows[0].id, shaped);
    assert_eq!(rows[0].modifiers, 2);
    let row = rows.iter().find(|row| row.id == plain).expect("listed");
    assert_eq!((row.excerpt.as_str(), row.modifiers), ("A plain post with two lines", 0));
    assert!(rows.iter().all(|row| row.id != sealed), "a sealed post is never offered");
    assert_eq!(state.studio_rows(1).len(), 1);
}
