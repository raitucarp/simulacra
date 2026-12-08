//! Engine tests: socket typing, loops, caching, every deterministic node, recipes.

mod caching;
mod frames;
mod graph;
mod nodes_text;
mod nodes_measure;
mod transmute;
mod typing;

use super::graph::{AlchemySpec, NodeId, Pin};
use super::kind::NodeKind;
use super::library::Library;
use super::params::ParamValue;
use crate::domain::PostId;

/// A few posts: a thread `t1` (with replies `t2`, `t3`), tagged posts, an agent's posts.
pub(super) struct Shelf;

pub(super) const POSTS: &[(&str, &str, &str)] = &[
    ("t1", "Ada", "The queen stole the golden key. The prince set out on a journey at dawn."),
    ("t2", "Bo", "He fought the dragon in a great battle, and he won. He returned home."),
    ("t3", "Ada", "They married in spring. #fable The key was gold."),
    ("x1", "Cy", "A golden key opens nothing but the heart. #fable"),
];

impl Library for Shelf {
    fn post_text(&self, id: &PostId) -> Option<String> {
        POSTS.iter().find(|(key, ..)| *key == id.as_str()).map(|(_, _, text)| text.to_string())
    }
    fn speaker(&self, id: &PostId) -> Option<String> {
        POSTS.iter().find(|(key, ..)| *key == id.as_str()).map(|(_, who, _)| who.to_string())
    }
    fn thread(&self, root: &PostId) -> Vec<PostId> {
        if root.as_str() == "t1" { ["t1", "t2", "t3"].map(PostId::from).to_vec() } else { Vec::new() }
    }
    fn collection(&self, id: &str) -> Vec<PostId> {
        if id == "c1" { vec![PostId::from("x1")] } else { Vec::new() }
    }
    /// Frame `f1` holds two quick wins and a big bet (and a piece since deleted).
    fn frame(&self, id: &PostId) -> Vec<PostId> {
        if id.as_str() == "f1" { ["x1", "t3", "gone", "t2"].map(PostId::from).to_vec() } else { Vec::new() }
    }
    fn piece_place(&self, _: &PostId, piece: &PostId) -> Option<String> {
        Some(if piece.as_str() == "t2" { "Big bets" } else { "Quick wins" }.to_string())
    }
    fn search(&self, query: &str) -> Vec<PostId> {
        POSTS.iter().filter(|(_, _, text)| text.to_lowercase().contains(&query.to_lowercase())).map(|(id, ..)| PostId::from(*id)).collect()
    }
    fn tagged(&self, tag: &str) -> Vec<PostId> {
        self.search(&format!("#{tag}"))
    }
    fn by_agent(&self, profile: &str) -> Vec<PostId> {
        POSTS.iter().filter(|(_, who, _)| *who == profile).map(|(id, ..)| PostId::from(*id)).collect()
    }
    fn corpus(&self) -> Vec<PostId> {
        POSTS.iter().map(|(id, ..)| PostId::from(*id)).collect()
    }
}

/// A graph of a constant text feeding one node of `kind`; returns the graph and both ids.
pub(super) fn fed(text: &str, kind: NodeKind) -> (AlchemySpec, NodeId, NodeId) {
    let mut spec = AlchemySpec::default();
    let source = spec.add(NodeKind::ConstText, (0, 0));
    spec.node_mut(source).unwrap().set("text", ParamValue::Text(text.to_string()));
    let node = spec.add(kind, (300, 0));
    spec.link(Pin::new(source, 0), Pin::new(node, 0)).expect("text links in");
    (spec, source, node)
}

/// Sets `key` of node `id`.
pub(super) fn set(spec: &mut AlchemySpec, id: NodeId, key: &str, value: ParamValue) {
    spec.node_mut(id).expect("the node").set(key, value);
}

pub(super) fn text(value: &str) -> ParamValue {
    ParamValue::Text(value.to_string())
}
