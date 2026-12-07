use super::*;
use crate::domain::frames::{fill_in_line, output_of, region_at, tool_prompt, PieceOutput, Shape, READY};

const LEVELS: [ToolKey; 5] = [ToolKey::LadderOfInference, ToolKey::AbstractionLadder, ToolKey::Iceberg, ToolKey::MintoPyramid, ToolKey::SecondOrder];

fn keys(tool: ToolKey) -> Vec<&'static str> {
    regions(tool).iter().map(|region| region.key).collect()
}

#[test]
fn every_levels_tool_is_ready_with_rungs_counted_from_the_top() {
    for tool in LEVELS {
        assert!(READY.contains(&tool) && tool.shape() == Shape::Levels, "{tool:?}");
        for (at, region) in regions(tool).iter().enumerate() {
            assert_eq!(region.place, Place::Rung(at as u8), "{tool:?} {}", region.key);
        }
    }
    assert_eq!(keys(ToolKey::LadderOfInference), ["actions", "beliefs", "conclusions", "assumptions", "meanings", "selected", "data"]);
    assert_eq!(keys(ToolKey::AbstractionLadder), ["purpose", "why", "problem", "how", "act"]);
    assert_eq!(keys(ToolKey::Iceberg), ["events", "patterns", "structures", "models"]);
    assert_eq!(keys(ToolKey::MintoPyramid), ["answer", "arguments", "evidence"]);
    assert_eq!(keys(ToolKey::SecondOrder), ["first", "second", "third"]);
}

#[test]
fn every_level_is_filled_once_in_order_and_has_an_ask() {
    for tool in LEVELS {
        let mut order: Vec<&str> = fill_order(tool).iter().map(|level| level.key).collect();
        let prompt = tool_prompt(tool).expect("prompts");
        assert!(order.iter().all(|key| prompt.ask(key).is_some()));
        order.sort_unstable();
        let mut all = keys(tool);
        all.sort_unstable();
        assert_eq!(order, all, "{tool:?} fills each level once");
    }
    assert!(fill_order(ToolKey::Eisenhower).is_empty());
    let line = fill_in_line(ToolKey::Iceberg, "Why do we miss deadlines?", &Place::Rung(2)).unwrap();
    assert!(line.contains("Iceberg model") && line.contains("structure behind that pattern"), "{line}");
}

#[test]
fn fill_in_asks_for_the_next_level_only() {
    let none = |_: &Place| 0;
    assert_eq!(places_to_ask(ToolKey::LadderOfInference, none), vec![Place::Rung(0)], "down from the actions");
    assert_eq!(places_to_ask(ToolKey::AbstractionLadder, none), vec![Place::Rung(2)], "the problem first");
    assert_eq!(places_to_ask(ToolKey::MintoPyramid, none), vec![Place::Rung(0)], "the answer first");
    let answered = |at: &Place| usize::from(at == &Place::Rung(0));
    assert_eq!(places_to_ask(ToolKey::MintoPyramid, answered), vec![Place::Rung(1); 3], "then three arguments");
    let argued = |at: &Place| if at == &Place::Rung(1) { 2 } else { usize::from(at == &Place::Rung(0)) };
    assert_eq!(places_to_ask(ToolKey::MintoPyramid, argued), vec![Place::Rung(1)], "the missing argument before any evidence");
    let problem = |at: &Place| usize::from(at == &Place::Rung(2));
    assert_eq!(places_to_ask(ToolKey::AbstractionLadder, problem), vec![Place::Rung(1)], "one rung up: why");
    assert_eq!(places_to_ask(ToolKey::SecondOrder, |at: &Place| usize::from(at == &Place::Rung(0))), vec![Place::Rung(1); 2], "consequences spread out");
    assert_eq!(places_to_ask(ToolKey::Iceberg, |_: &Place| 5), vec![Place::Rung(3)], "a full frame goes one deeper");
    assert_eq!(places_to_ask(ToolKey::Eisenhower, none).len(), 4, "other tools ask every place");
}

#[test]
fn an_agent_sees_the_levels_before_its_own_and_its_siblings() {
    let pieces = vec![(Place::Rung(0), "Hire a second designer".to_string()), (Place::Rung(1), "Reviews wait a week".to_string()), (Place::Rung(2), "Unrelated".to_string())];
    let line = levels_so_far(ToolKey::MintoPyramid, &Place::Rung(1), &pieces).unwrap();
    assert!(line.contains("The answer: \"Hire a second designer\".") && line.contains("write a different one: \"Reviews wait a week\""), "{line}");
    assert!(!line.contains("Unrelated"), "later levels are not shown");
    assert_eq!(levels_so_far(ToolKey::MintoPyramid, &Place::Rung(0), &[]), None);
    assert_eq!(levels_so_far(ToolKey::Eisenhower, &Place::Rung(0), &pieces), None);
    let ladder = levels_so_far(ToolKey::AbstractionLadder, &Place::Rung(4), &[(Place::Rung(2), "How might we ship sooner?".into())]).unwrap();
    assert!(ladder.contains("The problem: \"How might we ship sooner?\""), "{ladder}");
}

#[test]
fn concrete_actions_become_undated_to_dos() {
    let todo = Some(PieceOutput::Todo { due: None });
    assert_eq!(output_of(ToolKey::LadderOfInference, &Place::Rung(0)), todo);
    assert_eq!(output_of(ToolKey::AbstractionLadder, &Place::Rung(4)), todo);
    assert_eq!(output_of(ToolKey::AbstractionLadder, &Place::Rung(0)), None);
    assert_eq!(output_of(ToolKey::MintoPyramid, &Place::Rung(0)), None);
    assert_eq!(region_at(ToolKey::AbstractionLadder, &Place::Rung(4)).map(|region| region.key), Some("act"));
}
