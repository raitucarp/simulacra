//! Graphs in the store: kept as posts, saved without a new version, answers cached, and
//! outputs written as marked posts that link back to their sources.

use crate::domain::alchemy::{recipe, AlchemySpec, Evaluator, Library, NodeKind, OutputAction, RecipeKey, Writing};
use crate::domain::alchemy::NodeId;
use crate::domain::post::MAX_POST_CHARS;
use crate::domain::PostId;
use crate::state::store::AppState;
use std::collections::HashMap;

#[test]
fn a_graph_is_a_post_that_saves_its_spec() {
    let mut state = AppState::new_in_memory();
    let id = state.start_alchemy("Cut-up", AlchemySpec::default()).expect("started");
    assert_eq!(state.alchemies().count(), 1);
    let spec = recipe(RecipeKey::CutUp, None);
    state.save_alchemy(&id, spec.clone()).expect("saved");
    assert_eq!(state.alchemy(&id).map(|(_, stored)| stored.clone()), Some(spec));
    state.store_alchemy_answer(&id, "00ff", " An answer. ").expect("kept");
    assert_eq!(state.alchemy(&id).unwrap().1.answers.get("00ff").map(String::as_str), Some("An answer."));
    state.store_alchemy_answer(&id, "0f0f", "  ").expect("refused quietly");
    assert!(!state.alchemy(&id).unwrap().1.answers.contains_key("0f0f"), "a failed call is never cached as an answer");
}

#[test]
fn the_library_reads_threads_tags_and_collections_but_not_graphs() {
    let mut state = AppState::new_in_memory();
    let root = state.submit_post("The key is gold. #fable").expect("posted");
    let graph = state.start_alchemy("A graph", AlchemySpec::default()).expect("started");
    let library = state.alchemy_library(HashMap::from([("c".to_string(), vec![root.clone(), graph.clone()])]), HashMap::new());
    assert!(library.post_text(&graph).is_none());
    assert_eq!(library.tagged("fable"), vec![root.clone()]);
    assert_eq!(library.thread(&root), vec![root.clone()]);
    assert_eq!(library.collection("c"), vec![root.clone()]);
    assert_eq!(library.search("KEY"), vec![root]);
}

#[test]
fn a_run_writes_marked_posts_linked_to_their_sources() {
    let mut state = AppState::new_in_memory();
    let source = state.submit_post("A queen stole the golden key and set out at dawn.").expect("posted");
    let graph = state.start_alchemy("Map", recipe(RecipeKey::ProppMap, Some(source.clone()))).expect("started");
    let library = state.alchemy_library(HashMap::new(), HashMap::new());
    let spec = state.alchemy(&graph).unwrap().1.clone();
    let evaluation = Evaluator::default().evaluate(&spec, &library);
    let writing = evaluation.writings.iter().find(|w| w.action == OutputAction::Thread).expect("a thread").clone();
    let written = state.write_alchemy(&graph, &writing).expect("written");
    assert!(!written.is_empty());
    let post = state.get_post(&written[0]).expect("the new post");
    assert!(post.linked_posts.contains(&source));
    assert_eq!(post.extras.alchemy.as_ref().map(|mark| mark.graph.clone()), Some(graph));
    assert!(post.extras.made.is_none(), "U-15: no agent answered for it");
}

#[test]
fn a_long_output_becomes_a_thread_and_a_preview_writes_nothing() {
    let mut state = AppState::new_in_memory();
    let graph = state.start_alchemy("Long", AlchemySpec::default()).expect("started");
    let long = "word ".repeat(MAX_POST_CHARS);
    let writing = Writing { node: NodeId(1), action: OutputAction::NewPost, texts: vec![long], sources: Vec::new() };
    let written = state.write_alchemy(&graph, &writing).expect("written");
    assert!(written.len() > 1);
    assert_eq!(state.get_post(&written[1]).and_then(|p| p.reply_to_id.clone()), Some(written[0].clone()));
    let preview = Writing { action: OutputAction::Preview, ..writing };
    assert!(state.write_alchemy(&graph, &preview).expect("nothing").is_empty());
    assert!(state.write_alchemy(&PostId::from("nope"), &preview).is_err());
    let _ = NodeKind::Preview;
}

#[test]
fn a_frame_reads_its_pieces_in_board_order_with_their_places() {
    use crate::domain::frames::{region_at, Place, Quadrant, ToolKey};
    let mut state = AppState::new_in_memory();
    let frame = state.start_frame(ToolKey::Eisenhower, "What first?", None).expect("started");
    let drop = state.add_piece(&frame, Place::Quadrant(Quadrant::BottomRight), "Old reports").expect("piece");
    let first = state.add_piece(&frame, Place::Quadrant(Quadrant::TopLeft), "Pay the rent").expect("piece");
    let later = state.add_piece(&frame, Place::Quadrant(Quadrant::TopRight), "Plan the trip").expect("piece");
    let second = state.add_piece(&frame, Place::Quadrant(Quadrant::TopLeft), "Call the bank").expect("piece");
    let frames = state.alchemy_frames(|tool, place| region_at(tool, place).map(|region| region.key.to_string()));
    let library = state.alchemy_library(HashMap::new(), frames);
    // Within a place the board lists pieces as the store keeps them, newest first.
    assert_eq!(library.frame(&frame), vec![second, first.clone(), later, drop.clone()]);
    assert_eq!(library.piece_place(&frame, &first).as_deref(), Some("do"));
    assert_eq!(library.piece_place(&frame, &drop).as_deref(), Some("drop"));
    assert!(library.frame(&PostId::from("no-such-frame")).is_empty());
    let empty = state.start_frame(ToolKey::Eisenhower, "Nothing yet", None).expect("started");
    let library = state.alchemy_library(HashMap::new(), state.alchemy_frames(|_, _| None));
    assert!(library.frame(&empty).is_empty());
}

#[test]
fn a_publication_output_adds_what_it_wrote_to_the_publication() {
    use crate::domain::publish::PublicationSpec;
    let mut state = AppState::new_in_memory();
    let graph = state.start_alchemy("Digest", AlchemySpec::default()).expect("started");
    let publication = state.create_publication(PublicationSpec::titled("Field notes", "en")).expect("created");
    let writing = Writing { node: NodeId(1), action: OutputAction::Publication(publication.clone()), texts: vec!["A digest.".into()], sources: Vec::new() };
    let written = state.write_alchemy(&graph, &writing).expect("written");
    assert_eq!(written.len(), 1);
    assert_eq!(state.publish_alchemy(&writing, &written).expect("added"), Some((publication.clone(), 1)));
    assert!(state.publications.spec(&publication).expect("the publication").contains(&written[0]));
    assert_eq!(state.publish_alchemy(&writing, &written).expect("already in"), Some((publication, 0)));
    let elsewhere = Writing { action: OutputAction::NewPost, ..writing.clone() };
    assert_eq!(state.publish_alchemy(&elsewhere, &written).expect("nothing to add"), None);
    let gone = Writing { action: OutputAction::Publication(PostId::from("gone")), ..writing };
    assert!(state.publish_alchemy(&gone, &written).is_err());
}

#[test]
fn an_output_an_agent_answered_for_is_marked_as_made_with_ai() {
    use crate::domain::post::{AiAsk, MadeWithAi};
    let mut state = AppState::new_in_memory();
    let source = state.submit_post("Cities should be for walking.").expect("posted");
    let spec = recipe(RecipeKey::SummarizeContrast, Some(source));
    let output = spec.nodes.iter().find(|node| node.kind.is_output()).expect("an output").id;
    let graph = state.start_alchemy("Contrast", spec).expect("started");
    let writing = Writing { node: output, action: OutputAction::NewPost, texts: vec!["A contrast.".into()], sources: Vec::new() };
    let written = state.write_alchemy(&graph, &writing).expect("written");
    let post = state.get_post(&written[0]).expect("the new post");
    assert_eq!(post.extras.made.as_deref(), Some(&MadeWithAi::of(AiAsk::Alchemy)));
}
