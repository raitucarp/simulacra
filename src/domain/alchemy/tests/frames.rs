//! A frame read as a source (its pieces in board order, under their places' names), and an
//! output that adds what it writes to a publication.

use super::super::eval::{Evaluator, NodeState, OutputAction};
use super::super::graph::{AlchemySpec, Pin};
use super::super::kind::NodeKind;
use super::super::value::Value;
use super::{set, text, Shelf, POSTS};
use crate::domain::PostId;

/// The values of a Frame node reading frame `frame`.
fn read(frame: &str) -> Vec<Value> {
    let mut spec = AlchemySpec::default();
    let id = spec.add(NodeKind::Frame, (0, 0));
    set(&mut spec, id, "frame", text(frame));
    match Evaluator::default().evaluate(&spec, &Shelf).state(id) {
        Some(NodeState::Ready(values)) => values.clone(),
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_frame_reads_its_pieces_in_board_order_under_their_places() {
    let values = read("f1");
    let ids: Vec<PostId> = ["x1", "t3", "gone", "t2"].map(PostId::from).to_vec();
    assert_eq!(values[0], Value::Posts(ids));
    let expected = format!("Quick wins:\n{}\n{}\n\nBig bets:\n{}", POSTS[3].2, POSTS[2].2, POSTS[1].2);
    assert_eq!(values[1], Value::Text(expected));
}

#[test]
fn an_unset_empty_or_missing_frame_reads_nothing() {
    let nothing = vec![Value::Posts(Vec::new()), Value::Text(String::new())];
    assert_eq!(read(""), nothing);
    assert_eq!(read("  "), nothing);
    assert_eq!(read("no-such-frame"), nothing);
}

#[test]
fn a_publication_output_writes_into_the_publication_it_names() {
    let mut spec = AlchemySpec::default();
    let source = spec.add(NodeKind::Frame, (0, 0));
    set(&mut spec, source, "frame", text("f1"));
    let out = spec.add(NodeKind::AddToPublication, (300, 0));
    spec.link(Pin::new(source, 1), Pin::new(out, 0)).expect("text links in");
    assert!(Evaluator::default().evaluate(&spec, &Shelf).writings.is_empty(), "no publication picked yet");
    set(&mut spec, out, "publication", text("pub1"));
    let evaluation = Evaluator::default().evaluate(&spec, &Shelf);
    let writing = evaluation.writings.first().expect("a writing");
    assert_eq!(writing.action, OutputAction::Publication(PostId::from("pub1")));
    assert!(writing.texts[0].starts_with("Quick wins:"));
    assert_eq!(writing.sources.first(), Some(&PostId::from("x1")));
}
