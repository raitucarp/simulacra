use super::super::eval::{Evaluator, NodeState, Problem};
use super::super::graph::{AlchemySpec, Pin};
use super::super::kind::NodeKind;
use super::super::params::ParamValue;
use super::super::value::Value;
use super::{fed, set, text, Shelf};
use crate::domain::PostId;

/// The first output of a `kind` node fed `input`, with `params` set.
pub(super) fn out(input: &str, kind: NodeKind, params: &[(&str, ParamValue)]) -> Vec<Value> {
    let (mut spec, _, node) = fed(input, kind);
    for (key, value) in params {
        set(&mut spec, node, key, value.clone());
    }
    match Evaluator::default().evaluate(&spec, &Shelf).state(node) {
        Some(NodeState::Ready(values)) => values.clone(),
        other => panic!("{kind:?} did not run: {other:?}"),
    }
}

fn parts(values: &[Value]) -> Vec<String> {
    match values.first() {
        Some(Value::Fragments(parts)) => parts.clone(),
        other => panic!("not fragments: {other:?}"),
    }
}

fn strings(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| s.to_string()).collect()
}

fn source(kind: NodeKind, key: &str, value: &str) -> Vec<Value> {
    let mut spec = AlchemySpec::default();
    let id = spec.add(kind, (0, 0));
    set(&mut spec, id, key, text(value));
    match Evaluator::default().evaluate(&spec, &Shelf).state(id) {
        Some(NodeState::Ready(values)) => values.clone(),
        other => panic!("{other:?}"),
    }
}

#[test]
fn sources_read_the_library() {
    let ids = |values: Vec<Value>| match &values[0] {
        Value::Posts(ids) => ids.iter().map(|id| id.to_string()).collect::<Vec<_>>(),
        other => panic!("{other:?}"),
    };
    assert_eq!(ids(source(NodeKind::Thread, "post", "t1")), strings(&["t1", "t2", "t3"]));
    assert_eq!(ids(source(NodeKind::Collection, "collection", "c1")), strings(&["x1"]));
    assert_eq!(ids(source(NodeKind::Tag, "tag", "#fable")), strings(&["t3", "x1"]));
    assert_eq!(ids(source(NodeKind::Search, "query", "dragon")), strings(&["t2"]));
    assert_eq!(ids(source(NodeKind::AgentPosts, "agent", "Ada")), strings(&["t1", "t3"]));
    assert_eq!(source(NodeKind::Post, "post", "x1")[1], Value::Text(super::POSTS[3].2.to_string()));
    assert_eq!(source(NodeKind::Clipboard, "text", "pasted"), vec![Value::Text("pasted".into())]);
}

#[test]
fn a_source_naming_a_missing_post_fails() {
    let mut spec = AlchemySpec::default();
    let id = spec.add(NodeKind::Post, (0, 0));
    set(&mut spec, id, "post", text("gone"));
    assert_eq!(Evaluator::default().evaluate(&spec, &Shelf).state(id), Some(&NodeState::Failed(Problem::MissingSource)));
}

#[test]
fn dissolve_splits_text() {
    assert_eq!(parts(&out("One. Two? Three!", NodeKind::Sentences, &[])), strings(&["One.", "Two?", "Three!"]));
    assert_eq!(parts(&out("I came, I saw and I left", NodeKind::Clauses, &[])), strings(&["I came", "I saw", "and I left"]));
    assert_eq!(parts(&out("Hello, wide world!", NodeKind::Words, &[])), strings(&["Hello", "wide", "world"]));
    assert_eq!(parts(&out("a\n\n b \nc", NodeKind::Lines, &[])), strings(&["a", "b", "c"]));
    assert_eq!(parts(&out("a — b, c", NodeKind::Punctuation, &[("marks", text("dashes"))])), strings(&["a", "b, c"]));
    assert_eq!(parts(&out("the cat sat", NodeKind::Ngrams, &[("n", ParamValue::Number(2.0))])), strings(&["the cat", "cat sat"]));
}

#[test]
fn speakers_come_from_posts_and_typed_lines() {
    let mut spec = AlchemySpec::default();
    let thread = spec.add(NodeKind::Thread, (0, 0));
    set(&mut spec, thread, "post", text("t1"));
    let speakers = spec.add(NodeKind::Speakers, (300, 0));
    spec.link(Pin::new(thread, 0), Pin::new(speakers, 0)).unwrap();
    set(&mut spec, speakers, "speaker", text("ada"));
    let evaluation = Evaluator::default().evaluate(&spec, &Shelf);
    let Some(Value::Fragments(lines)) = evaluation.state(speakers).and_then(|s| s.output(0)).cloned() else { panic!() };
    assert_eq!(lines.len(), 2);
    assert!(lines.iter().all(|line| line.starts_with("Ada: ")));
}

fn pair(kind: NodeKind, a: &[&str], b: &[&str], params: &[(&str, ParamValue)]) -> Value {
    let mut spec = AlchemySpec::default();
    let (left, right) = (spec.add(NodeKind::ConstText, (0, 0)), spec.add(NodeKind::ConstText, (0, 200)));
    set(&mut spec, left, "text", text(&a.join("\n")));
    set(&mut spec, right, "text", text(&b.join("\n")));
    let (split_a, split_b) = (spec.add(NodeKind::Lines, (300, 0)), spec.add(NodeKind::Lines, (300, 200)));
    let node = spec.add(kind, (600, 0));
    for (from, to, port) in [(left, split_a, 0), (right, split_b, 0)] {
        spec.link(Pin::new(from, 0), Pin::new(to, 0)).unwrap();
        spec.link(Pin::new(to, 0), Pin::new(node, port)).unwrap();
    }
    params.iter().for_each(|(key, value)| set(&mut spec, node, key, value.clone()));
    Evaluator::default().evaluate(&spec, &Shelf).state(node).and_then(|s| s.output(0)).cloned().expect("ran")
}

#[test]
fn coagulate_joins_fragments() {
    assert_eq!(pair(NodeKind::Concat, &["a", "b"], &["c"], &[("joiner", text("newline"))]), Value::Text("a\nb\nc".into()));
    assert_eq!(pair(NodeKind::Interleave, &["a1", "a2"], &["b1", "b2", "b3"], &[]), Value::Fragments(strings(&["a1", "b1", "a2", "b2", "b3"])));
    assert_eq!(pair(NodeKind::Braid, &["a1", "a2", "a3"], &["b1"], &[]), Value::Fragments(strings(&["a1", "a2", "b1", "a3"])));
    let woven = pair(NodeKind::Weave, &["the sea is cold", "a red door"], &["the sea at night", "the door shut"], &[]);
    assert_eq!(woven, Value::Fragments(strings(&["the sea is cold", "the sea at night", "a red door", "the door shut"])));
    assert_eq!(parts(&out("ccc\na\nbb", NodeKind::Lines, &[])).len(), 3);
}

#[test]
fn sort_and_dedupe_order_fragments() {
    use super::super::nodes::coagulate as c;
    assert_eq!(c::sort(strings(&["ccc", "a", "bb"]), "length", false), strings(&["a", "bb", "ccc"]));
    assert_eq!(c::sort(strings(&["b", "A", "c"]), "alphabet", true), strings(&["c", "b", "A"]));
    assert_eq!(c::sort(strings(&["sad tears", "fine", "joy and love"]), "sentiment", false), strings(&["sad tears", "fine", "joy and love"]));
    assert_eq!(c::dedupe(strings(&["Echo", "echo ", "other"])), strings(&["Echo", "other"]));
}

#[test]
fn chance_follows_its_seed() {
    let seeded = |seed: f64| out("one two three four five six seven", NodeKind::Dice, &[("seed", ParamValue::Number(seed)), ("per_line", ParamValue::Number(3.0))]);
    assert_eq!(seeded(4.0), seeded(4.0));
    assert_ne!(seeded(4.0), seeded(5.0));
    let lines = parts(&seeded(4.0));
    assert_eq!(lines.len(), 3);
    let mut words: Vec<&str> = lines.iter().flat_map(|line| line.split(' ')).collect();
    words.sort_unstable();
    assert_eq!(words, vec!["five", "four", "one", "seven", "six", "three", "two"]);
    let markov = out("the cat sat on the mat and the cat ran", NodeKind::Markov, &[("length", ParamValue::Number(8.0))]);
    let Value::Text(walk) = &markov[0] else { panic!() };
    assert!(walk.split(' ').count() <= 8 && !walk.is_empty());
}

#[test]
fn sampling_and_shuffling_keep_the_fragments() {
    use super::super::nodes::rng::Rng;
    let picked = super::super::nodes::chance::sample(strings(&["a", "b", "c", "d"]), 2, &mut Rng::new(1));
    assert_eq!(picked.len(), 2);
    let mut shuffled = strings(&["a", "b", "c", "d"]);
    Rng::new(9).shuffle(&mut shuffled);
    shuffled.sort();
    assert_eq!(shuffled, strings(&["a", "b", "c", "d"]));
    assert_eq!(PostId::from("x").as_str(), "x");
}
