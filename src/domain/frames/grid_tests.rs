//! The grid family: each tool's places sit where its axes say, its prompts carry its logic,
//! and the right pieces turn into to-dos.

use super::*;

const GRIDS: [ToolKey; 5] = [ToolKey::Eisenhower, ToolKey::ImpactEffort, ToolKey::HardChoice, ToolKey::SpeedOrQuality, ToolKey::Cynefin];

fn key_at(tool: ToolKey, quadrant: Quadrant) -> Option<&'static str> {
    region_at(tool, &Place::Quadrant(quadrant)).map(|region| region.key)
}

fn todo(tool: ToolKey, quadrant: Quadrant) -> Option<PieceOutput> {
    output_of(tool, &Place::Quadrant(quadrant))
}

#[test]
fn every_grid_is_ready_with_one_place_per_quadrant_and_unique_keys() {
    for tool in GRIDS {
        assert!(tool.is_ready() && tool.shape() == Shape::Grid2x2, "{tool:?}");
        for quadrant in Quadrant::CORNERS {
            assert!(key_at(tool, quadrant).is_some(), "{tool:?} has nothing at {quadrant:?}");
        }
        let mut keys: Vec<&str> = regions(tool).iter().map(|region| region.key).collect();
        keys.sort_unstable();
        keys.dedup();
        assert_eq!(keys.len(), regions(tool).len(), "{tool:?} repeats a key");
        assert_eq!(move_targets(tool).count(), regions(tool).len());
    }
}

#[test]
fn the_grids_read_their_axes() {
    assert_eq!(key_at(ToolKey::ImpactEffort, Quadrant::TopLeft), Some("quick_wins"));
    assert_eq!(key_at(ToolKey::ImpactEffort, Quadrant::BottomRight), Some("money_pits"));
    assert_eq!(key_at(ToolKey::HardChoice, Quadrant::TopRight), Some("hard"));
    assert_eq!(key_at(ToolKey::HardChoice, Quadrant::BottomLeft), Some("no_brainer"));
    assert_eq!(key_at(ToolKey::SpeedOrQuality, Quadrant::TopRight), Some("get_it_right"));
    assert_eq!(key_at(ToolKey::SpeedOrQuality, Quadrant::BottomLeft), Some("ship_it"));
    assert_eq!(key_at(ToolKey::Cynefin, Quadrant::TopLeft), Some("complex"));
    assert_eq!(key_at(ToolKey::Cynefin, Quadrant::BottomRight), Some("clear"));
}

#[test]
fn only_cynefin_has_a_centre_and_it_is_confusion() {
    assert_eq!(key_at(ToolKey::Cynefin, Quadrant::Centre), Some("confusion"));
    assert_eq!(regions(ToolKey::Cynefin).len(), 5);
    for tool in [ToolKey::Eisenhower, ToolKey::ImpactEffort, ToolKey::HardChoice, ToolKey::SpeedOrQuality] {
        assert_eq!(key_at(tool, Quadrant::Centre), None, "{tool:?}");
    }
    let line = fill_in_line(ToolKey::Cynefin, "Why did the launch slip?", &Place::Quadrant(Quadrant::Centre)).unwrap();
    assert!(line.contains("Cynefin") && line.contains("not yet clear which kind"), "{line}");
}

#[test]
fn the_prompts_carry_each_tool_s_logic() {
    let line = |tool, quadrant| fill_in_line(tool, "  Plan the move ", &Place::Quadrant(quadrant)).unwrap();
    let quick = line(ToolKey::ImpactEffort, Quadrant::TopLeft);
    assert!(quick.contains("\"Plan the move\"") && quick.contains("big difference for little work"), "{quick}");
    assert!(line(ToolKey::HardChoice, Quadrant::TopRight).contains("on a par"));
    assert!(line(ToolKey::SpeedOrQuality, Quadrant::TopRight).contains("hard to undo"));
    assert!(line(ToolKey::Cynefin, Quadrant::BottomLeft).contains("act at once"));
    for tool in GRIDS {
        let prompt = tool_prompt(tool).unwrap();
        assert_eq!(prompt.asks.len(), regions(tool).len(), "{tool:?} asks for a place it does not have");
    }
}

#[test]
fn the_pieces_that_call_for_action_become_to_dos() {
    let due = |due| Some(PieceOutput::Todo { due: Some(due) });
    assert_eq!(todo(ToolKey::ImpactEffort, Quadrant::TopLeft), due("today"));
    assert_eq!(todo(ToolKey::ImpactEffort, Quadrant::TopRight), due("next-week"));
    assert_eq!(todo(ToolKey::ImpactEffort, Quadrant::BottomLeft), Some(PieceOutput::Todo { due: None }));
    assert_eq!(todo(ToolKey::ImpactEffort, Quadrant::BottomRight), None, "money pits are avoided");
    assert_eq!(todo(ToolKey::HardChoice, Quadrant::BottomLeft), due("today"));
    assert_eq!(todo(ToolKey::HardChoice, Quadrant::TopRight), None, "a hard choice needs thought, not a to-do");
    assert_eq!(todo(ToolKey::SpeedOrQuality, Quadrant::BottomLeft), due("today"));
    assert_eq!(todo(ToolKey::SpeedOrQuality, Quadrant::BottomRight), due("tomorrow"));
    assert_eq!(todo(ToolKey::SpeedOrQuality, Quadrant::TopRight), None);
    assert_eq!(todo(ToolKey::Cynefin, Quadrant::BottomLeft), due("today"));
    assert_eq!(todo(ToolKey::Cynefin, Quadrant::Centre), None);
    assert_eq!(output_of(ToolKey::Cynefin, &Place::Unplaced), None);
    let line = todo_line("Check the backup", Some("tomorrow"));
    let items = crate::domain::todo::parse_todos(&line);
    assert_eq!(items[0].due_date(jiff::civil::date(2026, 12, 7)), Some(jiff::civil::date(2026, 12, 8)), "{line}");
}
