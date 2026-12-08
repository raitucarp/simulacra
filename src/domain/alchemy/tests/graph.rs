use super::super::eval::{Evaluator, NodeState, Problem};
use super::super::graph::{topological, AlchemySpec, Link, Pin};
use super::super::kind::NodeKind;
use super::super::recipes::{recipe, RecipeKey};
use super::super::socket::Refusal;
use super::Shelf;
use crate::domain::PostId;

#[test]
fn a_link_that_closes_a_loop_is_refused() {
    let mut spec = AlchemySpec::default();
    let a = spec.add(NodeKind::Sort, (0, 0));
    let b = spec.add(NodeKind::Dedupe, (300, 0));
    let c = spec.add(NodeKind::Shuffle, (600, 0));
    spec.link(Pin::new(a, 0), Pin::new(b, 0)).unwrap();
    spec.link(Pin::new(b, 0), Pin::new(c, 0)).unwrap();
    assert_eq!(spec.link(Pin::new(c, 0), Pin::new(a, 0)), Err(Refusal::Cycle));
    assert_eq!(topological(&spec), Ok(vec![a, b, c]));
}

#[test]
fn running_order_puts_every_node_after_its_feeders() {
    let spec = recipe(RecipeKey::BraidVoices, None);
    let order = topological(&spec).expect("no loop");
    for link in &spec.links {
        let (from, to) = (order.iter().position(|id| *id == link.from.node), order.iter().position(|id| *id == link.to.node));
        assert!(from < to, "{link:?}");
    }
}

#[test]
fn a_loop_read_from_disk_fails_its_nodes_and_spares_the_rest() {
    let mut spec = AlchemySpec::default();
    let a = spec.add(NodeKind::Sort, (0, 0));
    let b = spec.add(NodeKind::Dedupe, (300, 0));
    let free = spec.add(NodeKind::ConstText, (0, 300));
    spec.links.push(Link { from: Pin::new(a, 0), to: Pin::new(b, 0), via: Vec::new() });
    spec.links.push(Link { from: Pin::new(b, 0), to: Pin::new(a, 0), via: Vec::new() });
    assert!(topological(&spec).is_err());
    let evaluation = Evaluator::default().evaluate(&spec, &Shelf);
    assert_eq!(evaluation.state(a), Some(&NodeState::Failed(Problem::Loop)));
    assert_eq!(evaluation.state(b), Some(&NodeState::Failed(Problem::Loop)));
    assert!(matches!(evaluation.state(free), Some(NodeState::Ready(_))));
}

#[test]
fn removing_a_node_drops_its_links_and_ids_are_never_reused() {
    let (mut spec, source, node) = super::fed("x", NodeKind::Words);
    spec.remove(source);
    assert!(spec.links.is_empty());
    let next = spec.add(NodeKind::Lines, (0, 0));
    assert!(next.0 > node.0);
}

#[test]
fn reroute_dots_stay_in_order_along_a_link() {
    let (mut spec, _, node) = super::fed("x", NodeKind::Words);
    spec.reroute(Pin::new(node, 0), (200, 10));
    spec.reroute(Pin::new(node, 0), (100, 10));
    assert_eq!(spec.links[0].via, vec![(100, 10), (200, 10)]);
}

#[test]
fn every_recipe_links_cleanly_and_seeds_its_post() {
    for key in RecipeKey::ALL {
        let spec = recipe(*key, Some(PostId::from("t1")));
        assert!(!spec.nodes.is_empty() && !spec.links.is_empty(), "{key:?}");
        assert!(topological(&spec).is_ok(), "{key:?}");
        for node in spec.nodes.iter().filter(|n| matches!(n.kind, NodeKind::Post | NodeKind::Thread)) {
            assert_eq!(node.text("post"), "t1", "{key:?}");
        }
    }
}

#[test]
fn the_propp_recipe_maps_a_thread() {
    let spec = recipe(RecipeKey::ProppMap, Some(PostId::from("t1")));
    let evaluation = Evaluator::default().evaluate(&spec, &Shelf);
    let thread = evaluation.writings.iter().find(|w| w.action == super::super::OutputAction::Thread).expect("a thread out");
    assert!(thread.texts.iter().any(|line| line.starts_with("[villainy]")), "{:?}", thread.texts);
    assert_eq!(thread.sources, ["t1", "t2", "t3"].map(PostId::from).to_vec());
}
