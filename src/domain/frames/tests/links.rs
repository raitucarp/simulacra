//! The system-map tools: links between pieces (drawn, flipped, named, taken away, stored),
//! feedback loops and their kind read from the signs, where map pieces sit, and what agents
//! are asked and suggest.

use super::*;
use crate::domain::canvas::LinkKind;
use crate::domain::PostId;

const MAPS: [ToolKey; 4] = [ToolKey::ConnectionCircles, ToolKey::BalancingLoop, ToolKey::ReinforcingLoop, ToolKey::ConceptMap];

fn ids(names: &[&str]) -> Vec<PostId> {
    names.iter().map(|name| PostId::new(*name)).collect()
}

/// A loop a → b → c → a with these signs.
fn triangle(signs: [Sign; 3]) -> FrameSpec {
    let mut spec = FrameSpec::new(ToolKey::ReinforcingLoop, None);
    let p = ids(&["a", "b", "c"]);
    for (i, sign) in signs.into_iter().enumerate() {
        let id = spec.connect(&p[i], &p[(i + 1) % 3], LinkStyle::Signed).expect("drawn");
        if sign == Sign::Minus {
            spec.flip_sign(id);
        }
    }
    spec
}

#[test]
fn the_system_tools_are_ready_on_their_own_shapes_with_one_growing_place() {
    for tool in MAPS {
        assert!(tool.is_ready() && tool.family() == Family::System, "{tool:?}");
        assert_eq!(regions(tool).iter().map(|region| &region.place).collect::<Vec<_>>(), vec![&Place::Node], "{tool:?}");
        assert!(link_style(tool).is_some());
        assert_eq!(output_of(tool, &Place::Node), None, "{tool:?}: a map piece stays a piece");
    }
    assert_eq!((ToolKey::ConnectionCircles.shape(), ToolKey::BalancingLoop.shape(), ToolKey::ConceptMap.shape()), (Shape::Circle, Shape::LoopMap, Shape::Map));
    assert_eq!((link_style(ToolKey::ReinforcingLoop), link_style(ToolKey::ConceptMap), link_style(ToolKey::Eisenhower)), (Some(LinkStyle::Signed), Some(LinkStyle::Labelled), None));
}

#[test]
fn links_are_drawn_once_flipped_named_and_taken_away() {
    let mut spec = FrameSpec::new(ToolKey::ConceptMap, None);
    let p = ids(&["a", "b", "c"]);
    let ab = spec.connect(&p[0], &p[1], LinkStyle::Labelled).expect("drawn");
    assert_eq!(spec.connect(&p[0], &p[1], LinkStyle::Labelled), None, "once each way");
    assert_eq!(spec.connect(&p[2], &p[2], LinkStyle::Labelled), None, "never to itself");
    let ba = spec.connect(&p[1], &p[0], LinkStyle::Signed).expect("the other way");
    assert_ne!(ab, ba);
    assert_eq!(spec.edge(ab).map(|edge| (edge.kind, edge.sign)), Some((Some(LinkKind::LeadsTo), None)));
    assert!(spec.relabel(ab, LinkKind::Custom, "  feeds ") && spec.edge(ab).unwrap().label == "feeds");
    assert!(spec.relabel(ab, LinkKind::PartOf, "ignored") && spec.edge(ab).unwrap().label.is_empty());
    assert_eq!(spec.edge(ba).unwrap().sign, Some(Sign::Plus));
    assert!(spec.flip_sign(ba) && spec.edge(ba).unwrap().sign == Some(Sign::Minus));
    assert!(spec.flip_sign(ba) && spec.edge(ba).unwrap().sign == Some(Sign::Plus));
    assert!(spec.flip_sign(ab) && spec.edge(ab).unwrap().sign == Some(Sign::Plus), "an unsigned link becomes +");
    assert!(!spec.flip_sign(99) && !spec.disconnect(99));
    let bc = spec.connect(&p[1], &p[2], LinkStyle::Signed).unwrap();
    spec.forget_piece(&p[0]);
    assert_eq!(spec.edges.iter().map(|edge| edge.id).collect::<Vec<_>>(), vec![bc]);
    assert!(spec.disconnect(bc) && spec.edges.is_empty());
}

#[test]
fn links_and_spots_survive_a_round_trip_and_old_frames_load_without_them() {
    let mut spec = triangle([Sign::Plus, Sign::Minus, Sign::Plus]);
    spec.edges[0].why = "more of one brings more of the other".into();
    spec.set_spot(&PostId::new("a"), (0.25, 2.0));
    let json = serde_json::to_string(&spec).unwrap();
    let read = spec_from_json(&json);
    assert_eq!(read, spec);
    assert_eq!(read.spot(&PostId::new("a")), Some((0.25, 0.9)), "kept inside the margins");
    assert_eq!(read.spot(&PostId::new("b")), None);
    let old = spec_from_json(r#"{"tool":"connection_circles","links":[{"post":"p2","place":"node"}]}"#);
    assert!(old.edges.is_empty() && old.links.len() == 1);
    let damaged = spec_from_json(r#"{"tool":"balancing_loop","edges":[{"id":1,"from":"a","to":"b","sign":"plus"},{"id":2,"from":"b"},{"id":3,"from":"b","to":"a","sign":"sideways"}]}"#);
    assert_eq!(damaged.edges.len(), 1, "a link that does not read is dropped, not the frame");
    let mut moved = read;
    moved.forget_spot(&PostId::new("a"));
    assert_eq!(moved.spot(&PostId::new("a")), None);
}

#[test]
fn a_loop_reads_reinforcing_with_an_even_number_of_minus_links_and_balancing_with_odd() {
    use Sign::{Minus, Plus};
    assert_eq!(LoopKind::of_signs([Some(Plus), Some(Plus)]), Some(LoopKind::Reinforcing));
    assert_eq!(LoopKind::of_signs([Some(Minus), Some(Minus), Some(Plus)]), Some(LoopKind::Reinforcing));
    assert_eq!(LoopKind::of_signs([Some(Minus), Some(Plus), Some(Plus)]), Some(LoopKind::Balancing));
    assert_eq!(LoopKind::of_signs([Some(Minus), None]), None, "an unsigned link leaves it unread");
    assert_eq!(LoopKind::of_signs([]), None);
    assert_eq!(main_loop(&triangle([Plus, Plus, Plus]).edges).and_then(|found| found.kind), Some(LoopKind::Reinforcing));
    let balancing = main_loop(&triangle([Plus, Minus, Plus]).edges).expect("a loop");
    assert_eq!((balancing.kind, balancing.pieces.clone(), balancing.links.len()), (Some(LoopKind::Balancing), ids(&["a", "b", "c"]), 3));
    assert_eq!((LoopKind::Balancing.letter(), LoopKind::Reinforcing.key()), ("B", "reinforcing"));
}

#[test]
fn every_loop_is_found_once_and_open_chains_are_none() {
    let mut spec = triangle([Sign::Plus; 3]);
    let p = ids(&["a", "b", "c", "d"]);
    spec.connect(&p[1], &p[0], LinkStyle::Signed);
    spec.connect(&p[2], &p[3], LinkStyle::Signed);
    let loops = find_loops(&spec.edges);
    assert_eq!(loops.iter().map(|found| found.links.len()).collect::<Vec<_>>(), vec![2, 3], "a ⇄ b, then a → b → c → a; the tail to d closes nothing");
    assert_eq!(main_loop(&spec.edges).map(|found| found.links.len()), Some(3));
    let mut chain = FrameSpec::new(ToolKey::ConnectionCircles, None);
    chain.connect(&p[0], &p[1], LinkStyle::Signed);
    chain.connect(&p[1], &p[2], LinkStyle::Signed);
    assert!(find_loops(&chain.edges).is_empty() && main_loop(&chain.edges).is_none());
}

#[test]
fn ring_and_grid_spots_stay_on_the_board() {
    let top = ring_spot(0, 4, 0.4);
    assert!((top.0 - 0.5).abs() < 1e-5 && (top.1 - 0.1).abs() < 1e-5, "the first at the top: {top:?}");
    let right = ring_spot(1, 4, 0.4);
    assert!((right.0 - 0.9).abs() < 1e-5, "then clockwise: {right:?}");
    for count in 1..12 {
        for index in 0..count {
            let (x, y) = grid_spot(index, count);
            assert!((0.1..=0.9).contains(&x) && (0.1..=0.9).contains(&y), "{index}/{count}: {x},{y}");
        }
    }
    assert_ne!(grid_spot(0, 4), grid_spot(1, 4));
}

#[test]
fn map_agents_see_the_board_and_their_link_lines_become_suggestions() {
    let known = vec!["Team morale".to_string(), "Overtime".to_string()];
    let line = agent_line(ToolKey::BalancingLoop, " Why do we keep missing deadlines? ", &Place::Node, &known, &FillContext::default()).expect("a line");
    assert!(line.contains("\"Why do we keep missing deadlines?\"") && line.contains("1. Team morale; 2. Overtime") && line.contains("Why: "), "{line}");
    assert!(!agent_line(ToolKey::ConceptMap, "Q", &Place::Node, &[], &FillContext::default()).unwrap().contains("LINK"), "nothing to link to yet");
    assert_eq!(agent_line(ToolKey::Eisenhower, "Q", &Place::Node, &known, &FillContext::default()), None);
    assert!(agent_line(ToolKey::Eisenhower, "Q", &Place::Quadrant(Quadrant::TopLeft), &known, &FillContext::default()).is_some_and(|line| !line.contains("LINK")));
    let p = ids(&["morale", "overtime"]);
    let (text, suggestion) = split_reply(ToolKey::BalancingLoop, "Stress\nWhy: it builds up.\nlink: to 1, -, because stress wears morale down", &p);
    let suggestion = suggestion.expect("a suggestion");
    assert_eq!(text, "Stress\nWhy: it builds up.");
    assert_eq!((suggestion.outward, suggestion.sign, suggestion.why.as_str()), (true, Some(Sign::Minus), "stress wears morale down"));
    let link = suggestion.link(&PostId::new("stress"));
    assert_eq!((link.from.as_str(), link.to.as_str()), ("stress", "morale"));
    let (_, labelled) = split_reply(ToolKey::ConceptMap, "Roots\nLINK: from 2, is part of, because a tree has roots", &p);
    assert_eq!(labelled.map(|s| (s.outward, s.kind, s.label)), Some((false, Some(LinkKind::PartOf), String::new())));
    let (_, custom) = split_reply(ToolKey::ConceptMap, "Roots\nLINK: to 1, Feeds Into, because", &p);
    assert_eq!(custom.map(|s| (s.kind, s.label)), Some((Some(LinkKind::Custom), "Feeds Into".to_string())));
    assert!(split_reply(ToolKey::BalancingLoop, "Stress\nLINK: to 7, +, because", &p).1.is_none(), "no such piece");
    assert!(split_reply(ToolKey::BalancingLoop, "Stress\nLINK: towards 1", &p).1.is_none());
    assert_eq!(split_reply(ToolKey::Eisenhower, "Pay\nLINK: to 1, +", &p), ("Pay\nLINK: to 1, +".to_string(), None));
}

#[test]
fn a_slot_keeps_a_suggestion_and_reads_a_damaged_one_as_none() {
    let p = ids(&["a"]);
    let (_, suggestion) = split_reply(ToolKey::ReinforcingLoop, "B\nLINK: to 1, +, because why", &p);
    let slot = Slot { suggests: suggestion, ..Slot::at(Place::Node) };
    assert_eq!(serde_json::from_str::<Slot>(&serde_json::to_string(&slot).unwrap()).unwrap(), slot);
    let damaged: Slot = serde_json::from_str(r#"{"place":"node","suggests":{"outward":"maybe"}}"#).unwrap();
    assert_eq!(damaged, Slot::at(Place::Node));
    assert_eq!(serde_json::to_string(&Slot::at(Place::Node)).unwrap(), r#"{"place":"node"}"#, "old readers see the same slot");
}
