use super::super::eval::{AiTask, Evaluator, NodeState};
use super::super::graph::Pin;
use super::super::kind::NodeKind;
use super::super::value::Value;
use super::{fed, set, text, Shelf};

#[test]
fn an_unchanged_graph_runs_from_the_cache() {
    let (mut spec, _, words) = fed("one two three", NodeKind::Words);
    let sort = spec.add(NodeKind::Sort, (600, 0));
    spec.link(Pin::new(words, 0), Pin::new(sort, 0)).unwrap();
    let mut evaluator = Evaluator::default();
    let first = evaluator.evaluate(&spec, &Shelf);
    let runs = evaluator.runs();
    let second = evaluator.evaluate(&spec, &Shelf);
    assert_eq!(first, second);
    // Only the source reads again; the words and sort nodes come from the cache.
    assert_eq!(evaluator.runs(), runs + 1);
}

#[test]
fn a_changed_setting_reruns_only_what_lies_downstream() {
    let (mut spec, _, words) = fed("bb a ccc", NodeKind::Words);
    let sort = spec.add(NodeKind::Sort, (600, 0));
    let lines = spec.add(NodeKind::Lines, (0, 300));
    spec.link(Pin::new(words, 0), Pin::new(sort, 0)).unwrap();
    let mut evaluator = Evaluator::default();
    evaluator.evaluate(&spec, &Shelf);
    let runs = evaluator.runs();
    set(&mut spec, sort, "order", text("descending"));
    let evaluation = evaluator.evaluate(&spec, &Shelf);
    assert_eq!(evaluator.runs(), runs + 2, "the source and the sort, not the words or lines");
    assert_eq!(evaluation.state(sort).and_then(|s| s.output(0)), Some(&Value::Fragments(vec!["ccc".into(), "bb".into(), "a".into()])));
    assert!(evaluation.state(lines).is_some());
}

#[test]
fn an_agents_node_waits_then_reads_its_cached_answer() {
    let (mut spec, _, summary) = fed("A long story about a key.", NodeKind::Summarize);
    let preview = spec.add(NodeKind::Preview, (600, 0));
    spec.link(Pin::new(summary, 0), Pin::new(preview, 0)).unwrap();
    let mut evaluator = Evaluator::default();
    let evaluation = evaluator.evaluate(&spec, &Shelf);
    let pending = evaluation.pending();
    assert_eq!(pending.len(), 1);
    assert_eq!(pending[0].task, AiTask::Summarize);
    assert!(pending[0].prompt().contains("A long story about a key."));
    assert_eq!(evaluation.state(preview), Some(&NodeState::Blocked));
    let key = pending[0].key.clone();
    spec.answers.insert(key.clone(), "A key.".to_string());
    let evaluation = evaluator.evaluate(&spec, &Shelf);
    assert!(evaluation.pending().is_empty());
    assert_eq!(evaluation.answered.get(&summary).map(|request| request.key.as_str()), Some(key.as_str()), "Redo can ask again");
    assert_eq!(evaluation.writings[0].texts, vec!["A key.".to_string()]);
}

#[test]
fn a_changed_input_asks_the_agent_again() {
    let (mut spec, source, summary) = fed("first", NodeKind::Summarize);
    let mut evaluator = Evaluator::default();
    let key = evaluator.evaluate(&spec, &Shelf).pending()[0].key.clone();
    spec.answers.insert(key.clone(), "done".into());
    set(&mut spec, source, "text", text("second"));
    let evaluation = evaluator.evaluate(&spec, &Shelf);
    assert!(matches!(evaluation.state(summary), Some(NodeState::Waiting(request)) if request.key != key));
}

#[test]
fn muted_nodes_yield_nothing_and_bypassed_nodes_pass_through() {
    let (mut spec, _, sort) = fed("b a", NodeKind::Words);
    let dedupe = spec.add(NodeKind::Sort, (600, 0));
    spec.link(Pin::new(sort, 0), Pin::new(dedupe, 0)).unwrap();
    spec.node_mut(dedupe).unwrap().bypassed = true;
    let evaluation = Evaluator::default().evaluate(&spec, &Shelf);
    assert_eq!(evaluation.preview(dedupe), Some("b / a".to_string()));
    spec.node_mut(sort).unwrap().muted = true;
    let evaluation = Evaluator::default().evaluate(&spec, &Shelf);
    assert_eq!(evaluation.state(sort), Some(&NodeState::Muted));
    assert_eq!(evaluation.preview(dedupe), Some(String::new()));
}

#[test]
fn the_cache_key_is_stable_across_runs() {
    let (spec, ..) = fed("same text", NodeKind::Continue);
    let first = Evaluator::default().evaluate(&spec, &Shelf).pending()[0].key.clone();
    let second = Evaluator::default().evaluate(&spec.clone(), &Shelf).pending()[0].key.clone();
    assert_eq!(first, second);
    assert_eq!(first.len(), 16);
}
