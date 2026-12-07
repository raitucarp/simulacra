//! Canvases in the store: a canvas is a post on the timeline that keeps its board, places
//! posts once, holds sticky notes that are the user's posts, starts from templates and can
//! expand a post into its replies.

use crate::domain::canvas::{CanvasItem, CanvasSpec, Connection, LinkKind, Template};
use crate::state::store::AppState;

#[test]
fn a_canvas_is_a_post_that_keeps_its_board() {
    let mut state = AppState::new_in_memory();
    let a = state.submit_post("first idea").expect("a");
    let b = state.submit_post("second idea").expect("b");
    let mut spec = CanvasSpec::default();
    spec.place(CanvasItem::at(&a, 0, 0));
    spec.place(CanvasItem::at(&b, 400, 0));
    spec.connect(Connection::new(0, &a, &b, LinkKind::LeadsTo)).expect("link");
    let canvas = state.create_canvas("Research board", spec.clone()).expect("made");
    assert_eq!(state.get_post(&canvas).map(|p| p.content.as_str()), Some("Research board"));
    assert_eq!(state.canvas_spec(&canvas), Some(&spec));
    assert_eq!(state.canvases().first().map(|p| p.id.clone()), Some(canvas.clone()));
    assert!(state.save_canvas(&a, CanvasSpec::default()).is_err(), "only canvases keep boards");
    let other = state.create_canvas("Second", CanvasSpec::default()).expect("made");
    assert!(state.place_on_canvas(&other, &a).expect("placed"));
    assert!(!state.place_on_canvas(&other, &a).expect("again"), "a post sits once on a canvas");
    let mut holding = state.canvases_holding(&a);
    holding.sort();
    let mut both = vec![canvas, other];
    both.sort();
    assert_eq!(holding, both, "many canvases can hold the same post");
}

#[test]
fn placing_beside_keeps_cards_apart_and_stickies_are_posts() {
    let mut state = AppState::new_in_memory();
    let canvas = state.create_canvas("Board", CanvasSpec::default()).expect("made");
    let posts: Vec<_> = (0..3).map(|i| state.submit_post(&format!("idea {i}")).expect("post")).collect();
    for post in &posts {
        state.place_on_canvas(&canvas, post).expect("placed");
    }
    let note = state.add_sticky(&canvas, "check this", (40, 40)).expect("note");
    let spec = state.canvas_spec(&canvas).cloned().expect("spec");
    let rects: Vec<_> = spec.items.iter().map(CanvasItem::rect).collect();
    for (i, a) in rects.iter().enumerate().take(3) {
        assert!(rects[i + 1..3].iter().all(|b| !a.overlaps(b)));
    }
    assert!(spec.item(&note).is_some_and(|item| item.sticky));
    assert_eq!(state.get_post(&note).map(|p| p.content.as_str()), Some("check this"));
}

#[test]
fn a_template_makes_groups_notes_and_links() {
    let mut state = AppState::new_in_memory();
    let canvas = state.create_canvas_from("Debate", Template::ArgumentWeb, |key| key.rsplit('.').next().unwrap_or_default().to_string()).expect("made");
    let spec = state.canvas_spec(&canvas).cloned().expect("spec");
    assert_eq!(spec.groups.len(), Template::ArgumentWeb.groups().len());
    assert_eq!(spec.groups[2].parent, Some(spec.groups[1].id));
    assert_eq!(spec.groups[0].label, "claim");
    assert_eq!(spec.items.len(), 3);
    assert!(spec.items.iter().all(|item| item.sticky));
    assert_eq!(spec.links.len(), 2);
    assert_eq!(spec.template, Some(Template::ArgumentWeb));
}

#[test]
fn expand_finds_replies_and_quotes() {
    let mut state = AppState::new_in_memory();
    let root = state.submit_post("root").expect("root");
    let reply = state.submit_post_with_attachments("a reply", None, None, Some(root.clone()), None).expect("reply");
    let quote = state.submit_post_with_attachments("a quote", None, None, None, Some(root.clone())).expect("quote");
    let found = state.replies_and_quotes(&root);
    assert!(found.contains(&reply) && found.contains(&quote));
    assert_eq!(found.len(), 2);
}
