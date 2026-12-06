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
}

#[test]
fn the_library_reads_threads_tags_and_collections_but_not_graphs() {
    let mut state = AppState::new_in_memory();
    let root = state.submit_post("The key is gold. #fable").expect("posted");
    let graph = state.start_alchemy("A graph", AlchemySpec::default()).expect("started");
    let library = state.alchemy_library(HashMap::from([("c".to_string(), vec![root.clone(), graph.clone()])]));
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
    let library = state.alchemy_library(HashMap::new());
    let spec = state.alchemy(&graph).unwrap().1.clone();
    let evaluation = Evaluator::default().evaluate(&spec, &library);
    let writing = evaluation.writings.iter().find(|w| w.action == OutputAction::Thread).expect("a thread").clone();
    let written = state.write_alchemy(&graph, &writing).expect("written");
    assert!(!written.is_empty());
    let post = state.get_post(&written[0]).expect("the new post");
    assert!(post.linked_posts.contains(&source));
    assert_eq!(post.extras.alchemy.as_ref().map(|mark| mark.graph.clone()), Some(graph));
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
