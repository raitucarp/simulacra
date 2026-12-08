//! Links between pieces in the store: drawn, flipped, named and taken away, kept through a
//! reload, gone with their piece; an agent's suggested link kept or dropped; concept-map
//! spots saved.

use crate::domain::canvas::LinkKind;
use crate::domain::frames::{split_reply, Place, Sign, Slot, ToolKey};
use crate::state::store::AppState;
use crate::storage::{Database, Vault};

fn with_vault() -> (AppState, Vault) {
    let vault = Vault::spawn(Database::in_memory().expect("in-memory db")).expect("vault");
    (AppState::fallback_seed(Some(vault.clone())), vault)
}

#[test]
fn links_are_drawn_changed_and_kept_through_a_reload() {
    let (mut state, vault) = with_vault();
    let frame = state.start_frame(ToolKey::ReinforcingLoop, "Why is the team growing so fast?", None).expect("started");
    let hires = state.add_piece(&frame, Place::Node, "New hires").expect("piece");
    let fame = state.add_piece(&frame, Place::Node, "Reputation").expect("piece");
    let outside = state.submit_post("Not on the board").expect("posted");
    let id = state.connect_pieces(&frame, &hires, &fame).expect("drawn").expect("new");
    assert_eq!(state.connect_pieces(&frame, &hires, &fame).expect("no error"), None, "drawn once");
    assert!(state.connect_pieces(&frame, &hires, &outside).is_err(), "only between pieces");
    let back = state.connect_pieces(&frame, &fame, &hires).expect("drawn").expect("new");
    state.flip_link(&frame, back).expect("flipped");
    let reloaded = AppState::load_from_db(&vault).expect("reload");
    let spec = reloaded.frame(&frame).expect("a frame").1;
    assert_eq!(spec.edges.iter().map(|edge| (edge.id, edge.sign)).collect::<Vec<_>>(), vec![(id, Some(Sign::Plus)), (back, Some(Sign::Minus))]);
    state.unlink_pieces(&frame, id).expect("taken away");
    state.remove_piece(&frame, &fame).expect("off the board");
    assert!(state.frame(&frame).unwrap().1.edges.is_empty(), "its links go with it");
}

#[test]
fn a_concept_map_names_its_links_and_keeps_its_spots() {
    let (mut state, vault) = with_vault();
    let frame = state.start_frame(ToolKey::ConceptMap, "What is a tree?", None).expect("started");
    let roots = state.add_piece(&frame, Place::Node, "Roots").expect("piece");
    let water = state.add_piece(&frame, Place::Node, "Water").expect("piece");
    let id = state.connect_pieces(&frame, &roots, &water).expect("drawn").expect("new");
    state.relabel_link(&frame, id, LinkKind::Custom, "draw up").expect("named");
    state.place_on_map(&frame, &roots, (0.3, 0.7)).expect("placed");
    assert!(state.place_on_map(&frame, &frame, (0.5, 0.5)).is_err());
    let reloaded = AppState::load_from_db(&vault).expect("reload");
    let spec = reloaded.frame(&frame).expect("a frame").1;
    assert_eq!(spec.edge(id).map(|edge| (edge.kind, edge.label.as_str(), edge.sign)), Some((Some(LinkKind::Custom), "draw up", None)));
    assert_eq!(spec.spot(&roots), Some((0.3, 0.7)));
    let eisenhower = state.start_frame(ToolKey::Eisenhower, "This week?", None).expect("started");
    assert!(state.connect_pieces(&eisenhower, &roots, &water).is_err(), "a grid draws no links");
}

#[test]
fn an_agents_suggested_link_is_kept_once_or_dropped() {
    let mut state = AppState::new_in_memory();
    let frame = state.start_frame(ToolKey::BalancingLoop, "Why does the room never get warm?", None).expect("started");
    let heat = state.add_piece(&frame, Place::Node, "Heating").expect("piece");
    let suggest = |state: &mut AppState, text: &str| {
        let piece = state.add_piece(&frame, Place::Node, text).expect("piece");
        let (_, suggests) = split_reply(ToolKey::BalancingLoop, "x\nLINK: from 1, -, because heat closes the gap", std::slice::from_ref(&heat));
        state.set_slot(&piece, Some(Slot { suggests, ..Slot::at(Place::Node) })).expect("slot");
        piece
    };
    let gap = suggest(&mut state, "Gap to the set point");
    let id = state.keep_suggestion(&frame, &gap).expect("kept").expect("drawn");
    let edge = state.frame(&frame).unwrap().1.edge(id).cloned().expect("a link");
    assert_eq!((edge.from, edge.to, edge.sign, edge.why.as_str()), (heat.clone(), gap.clone(), Some(Sign::Minus), "heat closes the gap"));
    assert_eq!(state.get_post(&gap).and_then(|post| post.extras.slot.clone()), Some(Slot::at(Place::Node)), "the suggestion is used up");
    assert_eq!(state.keep_suggestion(&frame, &gap).expect("no error"), None);
    let draught = suggest(&mut state, "Draught");
    state.drop_suggestion(&draught).expect("dropped");
    assert_eq!(state.frame(&frame).unwrap().1.edges.len(), 1);
    assert_eq!(state.get_post(&draught).and_then(|post| post.extras.slot.clone()), Some(Slot::at(Place::Node)));
}
