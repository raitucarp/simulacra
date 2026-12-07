use super::super::*;
use super::{is_ordered, loops};

const STEP_TOOLS: [ToolKey; 5] = [ToolKey::ProductiveThinking, ToolKey::Inversion, ToolKey::Sbi, ToolKey::OodaLoop, ToolKey::ConflictResolution];

fn keys(tool: ToolKey) -> Vec<&'static str> {
    regions(tool).iter().map(|region| region.key).collect()
}

#[test]
fn every_step_tool_is_ready_drawn_as_steps_and_counts_its_steps_from_zero() {
    for tool in STEP_TOOLS {
        assert!(tool.is_ready() && is_ordered(tool), "{tool:?}");
        assert_eq!(tool.shape(), Shape::Steps, "{tool:?}");
        for (index, region) in regions(tool).iter().enumerate() {
            assert_eq!(region.place, Place::Step(index as u8), "{tool:?} {}", region.key);
            assert_ne!(super::step_name(region.key), "A step", "{tool:?} {} has no English name", region.key);
        }
    }
    assert!(!is_ordered(ToolKey::Eisenhower));
    assert_eq!(keys(ToolKey::OodaLoop), ["observe", "orient", "decide", "act"]);
    assert_eq!(keys(ToolKey::Sbi), ["situation", "behaviour", "impact"]);
    assert_eq!(keys(ToolKey::Inversion), ["goal", "fail", "avoid"]);
    assert_eq!(keys(ToolKey::ProductiveThinking).len(), 6);
    assert_eq!(keys(ToolKey::ConflictResolution), ["want_a", "want_b", "need_a", "need_b", "goal", "way_out"], "filled wants first, then needs, the goal and a way out");
}

#[test]
fn the_next_step_is_the_first_empty_one_and_only_a_loop_goes_round_again() {
    let filled = |upto: u8| move |place: &Place| matches!(place, Place::Step(index) if *index < upto);
    assert_eq!(next_step(ToolKey::Sbi, filled(0)).map(|r| r.key), Some("situation"));
    assert_eq!(next_step(ToolKey::Sbi, filled(2)).map(|r| r.key), Some("impact"));
    assert_eq!(next_step(ToolKey::Sbi, filled(3)), None, "every step holds a piece");
    assert!(loops(ToolKey::OodaLoop) && !loops(ToolKey::Inversion));
    assert_eq!(next_step(ToolKey::OodaLoop, filled(4)).map(|r| r.key), Some("observe"), "back to observe");
    assert_eq!(next_step(ToolKey::Eisenhower, filled(0)), None);
}

#[test]
fn an_agent_builds_on_the_steps_before_its_own_in_order() {
    let pieces = vec![(Place::Step(1), "You interrupted twice.".to_string()), (Place::Step(0), " In Monday's review ".to_string()), (Place::Step(2), "I lost my point.".to_string())];
    let line = so_far_line(ToolKey::Sbi, &Place::Step(2), &pieces);
    assert_eq!(line, "Build on what the steps before it hold, in order:\n- Situation: \"In Monday's review\"\n- Behaviour: \"You interrupted twice.\"");
    assert_eq!(so_far_line(ToolKey::Sbi, &Place::Step(0), &pieces), "", "the first step builds on nothing");
    assert_eq!(so_far_line(ToolKey::Eisenhower, &Place::Step(1), &pieces), "");
    let round = vec![(Place::Step(3), "Ship the fix.".to_string())];
    assert!(so_far_line(ToolKey::OodaLoop, &Place::Step(0), &round).contains("- Act: \"Ship the fix.\""), "observe again after the last round");
}

#[test]
fn the_ask_line_names_the_tool_and_the_step() {
    let line = fill_in_line(ToolKey::OodaLoop, "Should we launch?", &Place::Step(3)).unwrap();
    assert!(line.contains("OODA loop") && line.contains("\"Should we launch?\"") && line.contains("small enough to start now"), "{line}");
    assert!(fill_in_line(ToolKey::Inversion, "Q", &Place::Step(3)).is_none(), "inversion has three steps");
}

#[test]
fn avoid_act_and_way_out_become_to_dos_and_sbi_drafts_a_reply() {
    assert_eq!(output_of(ToolKey::OodaLoop, &Place::Step(3)), Some(PieceOutput::Todo { due: Some("today") }));
    assert_eq!(output_of(ToolKey::OodaLoop, &Place::Step(0)), None);
    assert_eq!(output_of(ToolKey::Inversion, &Place::Step(2)), Some(PieceOutput::Todo { due: None }));
    assert_eq!(output_of(ToolKey::Inversion, &Place::Step(1)), None, "a way to fail is not a to-do");
    assert_eq!(output_of(ToolKey::ProductiveThinking, &Place::Step(5)), Some(PieceOutput::Todo { due: None }));
    assert_eq!(output_of(ToolKey::ConflictResolution, &Place::Step(5)), Some(PieceOutput::Todo { due: None }));
    assert_eq!(output_of(ToolKey::Sbi, &Place::Step(0)), Some(PieceOutput::Reply));
    assert_eq!(output_of(ToolKey::Sbi, &Place::Step(7)), None);
}

#[test]
fn the_feedback_draft_reads_situation_behaviour_impact_in_order() {
    let pieces = vec![(Place::Step(2), "I lost my point.".to_string()), (Place::Step(0), "In Monday's review,".to_string()), (Place::Step(1), "you interrupted twice.".to_string()), (Place::Step(1), "And again later.".to_string())];
    assert_eq!(draft_of(ToolKey::Sbi, &pieces).as_deref(), Some("In Monday's review,\n\nyou interrupted twice. And again later.\n\nI lost my point."));
    assert_eq!(draft_of(ToolKey::Sbi, &[]), None);
    assert_eq!(draft_of(ToolKey::OodaLoop, &pieces), None, "only tools whose pieces draft a reply");
}
