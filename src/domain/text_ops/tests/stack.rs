//! The modifier stack, its run and the stored studio.

use crate::domain::text_ops::{run_stack, ModifierStack, ParamValue, StageStatus, TextStudio, MAX_CACHED};

fn stack(keys: &[&str]) -> ModifierStack {
    let mut stack = ModifierStack::default();
    for key in keys {
        stack.push(key).expect("a known operator");
    }
    stack
}

#[test]
fn pushing_gives_fresh_ids_even_after_removal() {
    let mut stack = stack(&["condense", "lipogram"]);
    assert_eq!(stack.modifiers.iter().map(|m| m.id).collect::<Vec<_>>(), [0, 1]);
    stack.remove(1);
    assert_eq!(stack.push("snowball"), Some(2));
    assert_eq!(stack.push("no_such_operator"), None);
}

#[test]
fn modifiers_move_toggle_and_fold() {
    let mut stack = stack(&["condense", "lipogram", "snowball"]);
    assert!(stack.move_by(2, -1));
    assert_eq!(stack.modifiers.iter().map(|m| m.op.as_str()).collect::<Vec<_>>(), ["condense", "snowball", "lipogram"]);
    assert!(!stack.move_by(0, -1), "the top cannot move up");
    assert!(!stack.move_by(1, 1), "the bottom cannot move down");
    stack.toggle(0);
    stack.fold(0);
    assert!(!stack.modifiers[0].enabled && stack.modifiers[0].collapsed);
}

#[test]
fn the_stack_applies_in_order() {
    let mut stack = stack(&["condense", "point_of_view"]);
    stack.set_param(1, "to", ParamValue::Text("second".into()));
    let run = run_stack(&stack.modifiers, "I am really very tired.", &|_| None);
    assert_eq!(run.stages[0].output, "I am tired.");
    assert_eq!(run.stages[1].input, "I am tired.");
    assert_eq!(run.output, "You are tired.");
    assert!(run.stages.iter().all(|stage| stage.status == StageStatus::Done));
}

#[test]
fn a_disabled_modifier_passes_its_input_through() {
    let mut stack = stack(&["condense"]);
    stack.toggle(0);
    let run = run_stack(&stack.modifiers, "It is very good.", &|_| None);
    assert_eq!(run.output, "It is very good.");
    assert_eq!(run.stages[0].status, StageStatus::Disabled);
}

#[test]
fn an_ai_stage_waits_then_reads_its_cached_answer() {
    let mut studio = TextStudio { stack: stack(&["tone", "condense"]), ..Default::default() };
    let first = studio.run("It is very late.");
    let StageStatus::Waiting { hash, prompt } = first.stages[0].status.clone() else { panic!("waiting") };
    assert!(prompt.contains("It is very late."));
    assert_eq!(first.stages[0].output, "It is very late.", "passes through while waiting");
    assert_eq!(first.waiting().count(), 1);
    studio.remember(&hash, "It is very late, love.");
    let second = studio.run("It is very late.");
    assert_eq!(second.stages[0].status, StageStatus::Done);
    assert_eq!(second.output, "It is late, love.");
    assert!(matches!(studio.run("It is early.").stages[0].status, StageStatus::Waiting { .. }), "an edit asks again");
}

#[test]
fn unknown_operators_are_skipped() {
    let mut stack = stack(&["condense"]);
    stack.modifiers[0].op = "from_the_future".into();
    let run = run_stack(&stack.modifiers, "Very well.", &|_| None);
    assert_eq!((run.output.as_str(), &run.stages[0].status), ("Very well.", &StageStatus::Unknown));
}

#[test]
fn take_through_bakes_the_top_of_the_stack() {
    let mut stack = stack(&["condense", "lipogram", "snowball"]);
    let taken = stack.take_through(1);
    assert_eq!(taken.iter().map(|m| m.id).collect::<Vec<_>>(), [0, 1]);
    assert_eq!(stack.modifiers.len(), 1);
    assert!(stack.take_through(9).is_empty());
}

#[test]
fn the_cache_keeps_the_newest_answers() {
    let mut studio = TextStudio::default();
    for index in 0..MAX_CACHED + 5 {
        studio.remember(&format!("h{index}"), "x");
    }
    assert_eq!(studio.cache.len(), MAX_CACHED);
    assert!(studio.cached("h0").is_none());
    studio.remember("h10", "y");
    assert_eq!((studio.cached("h10").as_deref(), studio.cache.last().map(|c| c.hash.as_str())), (Some("y"), Some("h10")));
}

#[test]
fn the_studio_round_trips_and_reads_leniently() {
    let mut studio = TextStudio { stack: stack(&["erasure", "tone"]), ..Default::default() };
    studio.remember("abc", "text");
    let json = serde_json::to_string(&studio).unwrap();
    assert_eq!(serde_json::from_str::<TextStudio>(&json).unwrap(), studio);
    assert_eq!(serde_json::to_string(&TextStudio::default()).unwrap(), "{}");
    let old: TextStudio = serde_json::from_str(r#"{"stack":{"modifiers":[{"id":3,"op":"condense"}]},"future":1}"#).unwrap();
    assert!(old.stack.modifiers[0].enabled, "a missing switch reads as on");
}
