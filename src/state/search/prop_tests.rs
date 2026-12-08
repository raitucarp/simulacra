//! `prop:` and `has:prop` in the search (post properties).

use super::tests::run;
use crate::domain::post::properties::{PostProperty, PropertyEdit};
use crate::state::AppState;

#[test]
fn posts_are_found_by_their_properties() {
    let mut state = AppState::new_in_memory();
    let book = state.submit_post("The Hard Problem, a book on consciousness.").expect("posted");
    let essay = state.submit_post("What is it like to be a bat?").expect("posted");
    let claim = state.submit_post("Qualia resist physical description.").expect("posted");
    let other = state.submit_post("Zombies are conceivable.").expect("posted");
    let plain = state.submit_post("Nothing attached here.").expect("posted");
    let now = jiff::Timestamp::now();
    state.edit_properties(&claim, &PropertyEdit::Add(PostProperty::new("source", book.clone())), now).expect("added");
    state.edit_properties(&other, &PropertyEdit::Add(PostProperty::new("Inspired by", essay.clone())), now).expect("added");
    let found = |query: &str| run(&state, query, &[]);
    assert_eq!(found("prop:source"), vec![claim.clone()]);
    assert_eq!(found(r#"prop:"source=hard problem""#), vec![claim.clone()]);
    assert!(found("prop:source=bat").is_empty());
    assert_eq!(found(r#"prop:"inspired by=bat""#), vec![other.clone()]);
    assert_eq!(found("prop:inspired_by"), vec![other.clone()]);
    let any = found("has:prop");
    assert!(any.contains(&claim) && any.contains(&other) && !any.contains(&plain) && any.len() == 2);
    assert!(found("-has:prop").contains(&plain) && !found("-has:prop").contains(&claim));
    assert_eq!(found("qualia prop:source"), vec![claim]);
}
