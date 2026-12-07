//! Transmute: the Text studio's operators, run as nodes on the bench.

use super::{fed, set, text, Shelf};
use crate::domain::alchemy::eval::{AiTask, Evaluator, NodeState};
use crate::domain::alchemy::transmute::{operator, operators};
use crate::domain::alchemy::{recipe, AlchemySpec, NodeId, NodeKind, RecipeKey, Value};
use crate::domain::text_ops;

#[test]
fn every_text_operator_is_on_the_bench() {
    assert_eq!(operators().len(), text_ops::registry().len());
    assert!(text_ops::registry().iter().all(|op| operator(op.key()).is_some_and(|found| found.key() == op.key())));
    assert!(operator("no_such_operator").is_none());
}

/// The first output of `node` once `spec` runs.
fn first_output(spec: &AlchemySpec, node: NodeId) -> Option<Value> {
    Evaluator::default().evaluate(spec, &Shelf).state(node).and_then(|state| state.output(0)).cloned()
}

#[test]
fn a_deterministic_operator_reshapes_the_text_with_the_node_settings() {
    let (mut spec, _, node) = fed("The cat sat on the mat at noon, safe and still.", NodeKind::Transmute);
    set(&mut spec, node, "operator", text("lipogram"));
    let Some(Value::Text(without_e)) = first_output(&spec, node) else { panic!("a lipogram writes text") };
    assert!(!without_e.contains('e') && without_e.to_lowercase().contains("cat"), "{without_e}");
    set(&mut spec, node, "letter", text("s"));
    let Some(Value::Text(without_s)) = first_output(&spec, node) else { panic!("a lipogram writes text") };
    assert!(!without_s.to_lowercase().contains('s') && without_s.contains('e'), "{without_s}");
}

#[test]
fn an_ai_operator_asks_with_its_own_prompt_and_settings() {
    let (mut spec, _, node) = fed("We walk to the river.", NodeKind::Transmute);
    set(&mut spec, node, "operator", text("tense"));
    set(&mut spec, node, "tense", text("future"));
    let evaluation = Evaluator::default().evaluate(&spec, &Shelf);
    let Some(NodeState::Waiting(request)) = evaluation.state(node) else { panic!("an AI operator waits for an agent") };
    assert!(matches!(&request.task, AiTask::Operator { key, .. } if key == "tense"));
    let prompt = request.prompt();
    assert!(prompt.contains("future") && prompt.contains("<text>\nWe walk to the river.\n</text>"), "{prompt}");
    assert_eq!(prompt.matches("We walk to the river.").count(), 1, "the text is quoted once");
}

#[test]
fn the_oulipo_recipe_runs_n_plus_seven() {
    let spec = recipe(RecipeKey::OulipoN7, None);
    let transmute = spec.nodes.iter().find(|node| node.kind == NodeKind::Transmute).expect("a transmute node");
    assert!(operator(&transmute.text("operator")).is_some(), "the recipe names a registered operator");
}
