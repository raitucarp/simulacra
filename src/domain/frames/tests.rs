use super::*;
use crate::domain::PostId;

#[test]
fn every_tool_has_a_family_and_a_shape_and_its_key_round_trips() {
    assert_eq!(ToolKey::ALL.len(), 25);
    for tool in ToolKey::ALL {
        assert_eq!(ToolKey::from_key(tool.key()), Some(*tool));
        let _ = (tool.family(), tool.shape());
    }
    for family in Family::ALL {
        assert!(ToolKey::ALL.iter().any(|tool| tool.family() == *family), "{family:?} lists no tool");
    }
}

#[test]
fn every_ready_tool_has_places_and_a_prompt_for_each() {
    for tool in READY {
        let prompt = tool_prompt(*tool).unwrap_or_else(|| panic!("{tool:?} has no prompts"));
        assert!(!regions(*tool).is_empty(), "{tool:?} has no places");
        for region in regions(*tool) {
            assert!(prompt.ask(region.key).is_some(), "{tool:?}: no ask for {}", region.key);
            assert!(fill_in_line(*tool, "What first?", &region.place).is_some_and(|line| line.contains("What first?")));
        }
    }
    assert!(ToolKey::Eisenhower.is_ready() && !ToolKey::Cynefin.is_ready());
    let decide: Vec<ToolKey> = ToolKey::ready_in(Family::Decide).collect();
    assert!(decide.first() == Some(&ToolKey::Eisenhower) && decide.iter().all(|tool| tool.family() == Family::Decide && tool.is_ready()), "{decide:?}");
}

#[test]
fn eisenhower_reads_urgent_left_and_important_on_top() {
    let keys: Vec<&str> = regions(ToolKey::Eisenhower).iter().map(|region| region.key).collect();
    assert_eq!(keys, ["do", "schedule", "delegate", "drop"]);
    assert_eq!(region_at(ToolKey::Eisenhower, &Place::Quadrant(Quadrant::TopLeft)).map(|r| r.key), Some("do"));
    assert!(fill_in_line(ToolKey::Eisenhower, "Q", &Place::Unplaced).is_none());
    assert!(fill_in_line(ToolKey::Cynefin, "Q", &Place::Quadrant(Quadrant::Centre)).is_none());
}

#[test]
fn a_frame_round_trips_and_damaged_parts_read_leniently() {
    let mut spec = FrameSpec::new(ToolKey::Eisenhower, Some(PostId::new("p1")));
    spec.links.push(FrameLink { post: PostId::new("p2"), place: Place::Quadrant(Quadrant::BottomRight) });
    spec.set_setting("mode", &"five_whys");
    let json = serde_json::to_string(&spec).unwrap();
    assert_eq!(spec_from_json(&json), spec);
    assert_eq!(spec.setting::<String>("mode").as_deref(), Some("five_whys"));
    let newer = r#"{"tool":"eisenhower","links":[{"post":"p2","place":{"spiral":3}},42],"data":{"x":1},"later":true}"#;
    let read = spec_from_json(newer);
    assert_eq!(read.links, vec![FrameLink { post: PostId::new("p2"), place: Place::Unplaced }]);
    assert_eq!(read.data.len(), 1);
    assert_eq!(spec_from_json("not json").tool, ToolKey::Eisenhower);
}

#[test]
fn a_slot_reads_an_unknown_place_as_unplaced() {
    let slot: Slot = serde_json::from_str(r#"{"place":{"quadrant":"top_left"}}"#).unwrap();
    assert_eq!(slot.place, Place::Quadrant(Quadrant::TopLeft));
    let slot: Slot = serde_json::from_str(r#"{"place":{"orbit":2}}"#).unwrap();
    assert_eq!(slot.place, Place::Unplaced);
    let branch = Slot::at(Place::Branch { parent: Some(PostId::new("p9")) });
    assert_eq!(serde_json::from_str::<Slot>(&serde_json::to_string(&branch).unwrap()).unwrap(), branch);
}

#[test]
fn do_and_schedule_pieces_become_dated_to_dos() {
    assert_eq!(output_of(ToolKey::Eisenhower, &Place::Quadrant(Quadrant::TopLeft)), Some(PieceOutput::Todo { due: Some("today") }));
    assert_eq!(output_of(ToolKey::Eisenhower, &Place::Quadrant(Quadrant::BottomRight)), None);
    assert_eq!(todo_line("  Call\n the bank ", Some("today")), "[ ] Call the bank ^today");
    assert_eq!(todo_line("[ ] Pay rent", None), "[ ] Pay rent");
    let line = todo_line("File taxes", Some("next-week"));
    let items = crate::domain::todo::parse_todos(&line);
    assert_eq!(items.len(), 1, "{line} reads as one to-do");
    assert_eq!(items[0].due_date(jiff::civil::date(2026, 12, 6)), Some(jiff::civil::date(2026, 12, 7)), "next week is the Monday after");
    assert!(items[0].text.starts_with("File taxes"));
}
