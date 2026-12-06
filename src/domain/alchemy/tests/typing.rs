use super::super::graph::{AlchemySpec, Pin};
use super::super::kind::NodeKind;
use super::super::socket::{accepts, Refusal, SocketType};
use super::super::value::Value;
use super::Shelf;
use crate::domain::PostId;

#[test]
fn every_type_accepts_itself() {
    for ty in SocketType::ALL {
        assert!(accepts(*ty, *ty), "{ty:?}");
    }
}

#[test]
fn conversions_go_one_way_where_they_lose_nothing() {
    assert!(accepts(SocketType::Text, SocketType::Fragments));
    assert!(accepts(SocketType::PostRef, SocketType::Text));
    assert!(!accepts(SocketType::Text, SocketType::PostRef));
    assert!(!accepts(SocketType::Metrics, SocketType::Number));
    assert!(!accepts(SocketType::Style, SocketType::Text));
}

#[test]
fn an_incompatible_link_is_refused_with_its_reason() {
    let mut spec = AlchemySpec::default();
    let count = spec.add(NodeKind::WordCount, (0, 0));
    let shuffle = spec.add(NodeKind::Fingerprint, (300, 0));
    let fingerprint = spec.add(NodeKind::Fingerprint, (600, 0));
    // Metrics flow into a text socket (shown as a table) but a style never does.
    assert_eq!(spec.link(Pin::new(count, 0), Pin::new(shuffle, 0)), Ok(()));
    assert_eq!(spec.can_link(Pin::new(shuffle, 0), Pin::new(fingerprint, 0)), Err(Refusal::Types));
    assert_eq!(spec.can_link(Pin::new(count, 0), Pin::new(fingerprint, 9)), Err(Refusal::Missing));
    assert_eq!(spec.can_link(Pin::new(count, 9), Pin::new(fingerprint, 0)), Err(Refusal::Missing));
}

#[test]
fn a_node_cannot_feed_itself() {
    let mut spec = AlchemySpec::default();
    let sort = spec.add(NodeKind::Sort, (0, 0));
    assert_eq!(spec.can_link(Pin::new(sort, 0), Pin::new(sort, 0)), Err(Refusal::SameNode));
}

#[test]
fn an_input_takes_one_link() {
    let (mut spec, source, node) = super::fed("a b", NodeKind::Words);
    let other = spec.add(NodeKind::ConstText, (0, 200));
    spec.link(Pin::new(other, 0), Pin::new(node, 0)).unwrap();
    assert_eq!(spec.links.len(), 1);
    assert_eq!(spec.links[0].from.node, other);
    spec.unlink(Pin::new(node, 0));
    assert!(spec.links.is_empty());
    assert!(spec.node(source).is_some());
}

#[test]
fn values_convert_between_sockets() {
    let posts = Value::Posts(vec![PostId::from("t3"), PostId::from("x1")]);
    assert_eq!(posts.coerce(SocketType::Fragments, &Shelf), Value::Fragments(vec![super::POSTS[2].2.to_string(), super::POSTS[3].2.to_string()]));
    assert_eq!(Value::Text("one".into()).coerce(SocketType::Fragments, &Shelf), Value::Fragments(vec!["one".into()]));
    assert_eq!(Value::Text("  ".into()).coerce(SocketType::Fragments, &Shelf), Value::Fragments(Vec::new()));
    assert_eq!(Value::Number(12.0).coerce(SocketType::Seed, &Shelf), Value::Seed(12));
    assert_eq!(Value::Fragments(vec!["a".into(), "b".into()]).coerce(SocketType::Text, &Shelf), Value::Text("a b".into()));
}

#[test]
fn every_kind_has_a_place_and_sensible_sockets() {
    for kind in NodeKind::ALL {
        let (family, shelf) = kind.place();
        assert!(family.shelves().contains(&shelf), "{kind:?} on a shelf its family lacks");
        if kind.is_source() {
            assert!(kind.inputs().is_empty(), "{kind:?}");
        }
        if kind.is_output() {
            assert!(kind.outputs().is_empty() && !kind.inputs().is_empty(), "{kind:?}");
        } else {
            assert!(!kind.outputs().is_empty(), "{kind:?}");
        }
        for def in kind.params() {
            assert_eq!(kind.param(def.key), Some(def));
        }
    }
}

#[test]
fn a_saved_graph_reads_back_the_same() {
    let spec = super::super::recipe(super::super::RecipeKey::BraidVoices, None);
    let json = serde_json::to_string(&spec).unwrap();
    let back = super::super::spec_from_json(&json);
    assert_eq!(back, spec);
    assert_eq!(super::super::spec_from_json("not json"), AlchemySpec::default());
}
