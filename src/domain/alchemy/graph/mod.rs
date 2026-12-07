//! A graph on the bench: its nodes, the links between their sockets, labelled groups, and
//! the agents' cached answers. Saved as the spec of an alchemy post (`posts.kind_json`);
//! field names are persisted, never rename one.

mod link;
mod node;
mod order;

pub use link::{Link, Pin};
pub use node::{Node, NodeId};
pub use order::topological;

use super::kind::NodeKind;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// A labelled box drawn behind nodes that belong together.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Group {
    pub label: String,
    pub at: (i32, i32),
    pub size: (i32, i32),
}

/// A whole graph.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AlchemySpec {
    pub nodes: Vec<Node>,
    pub links: Vec<Link>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub groups: Vec<Group>,
    /// Agents' answers by the hex hash of what they were asked (see `eval::AiRequest`).
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub answers: BTreeMap<String, String>,
    /// The starter recipe this graph began as, if any.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recipe: Option<String>,
    next_id: u32,
}

/// A graph compares by its contents; its numbers are never NaN (settings are clamped).
impl Eq for AlchemySpec {}

impl AlchemySpec {
    /// Adds a node of `kind` at `at` with default settings; returns its id.
    pub fn add(&mut self, kind: NodeKind, at: (i32, i32)) -> NodeId {
        self.next_id = self.next_id.max(self.nodes.iter().map(|n| n.id.0 + 1).max().unwrap_or(0));
        let id = NodeId(self.next_id);
        self.next_id += 1;
        self.nodes.push(Node::new(id, kind, at));
        id
    }

    pub fn node(&self, id: NodeId) -> Option<&Node> {
        self.nodes.iter().find(|node| node.id == id)
    }

    pub fn node_mut(&mut self, id: NodeId) -> Option<&mut Node> {
        self.nodes.iter_mut().find(|node| node.id == id)
    }

    /// Removes node `id` and every link touching it.
    pub fn remove(&mut self, id: NodeId) {
        self.nodes.retain(|node| node.id != id);
        self.links.retain(|link| link.from.node != id && link.to.node != id);
    }

    /// The link feeding input `port` of `node`.
    pub fn link_into(&self, node: NodeId, port: u8) -> Option<&Link> {
        self.links.iter().find(|link| link.to == Pin::new(node, port))
    }

    /// The nodes feeding `node` directly.
    pub fn upstream(&self, node: NodeId) -> impl Iterator<Item = NodeId> + '_ {
        self.links.iter().filter(move |link| link.to.node == node).map(|link| link.from.node)
    }

    /// Whether `target` can be reached from `start` by following links downstream.
    pub fn reaches(&self, start: NodeId, target: NodeId) -> bool {
        let mut stack = vec![start];
        let mut seen = std::collections::BTreeSet::new();
        while let Some(at) = stack.pop() {
            if at == target {
                return true;
            }
            if seen.insert(at) {
                stack.extend(self.links.iter().filter(|link| link.from.node == at).map(|link| link.to.node));
            }
        }
        false
    }

    /// Moves every node in `ids` by `delta`.
    pub fn shift(&mut self, ids: &[NodeId], delta: (i32, i32)) {
        for node in self.nodes.iter_mut().filter(|node| ids.contains(&node.id)) {
            node.at = (node.at.0 + delta.0, node.at.1 + delta.1);
        }
    }

    /// The next free id (after loading a graph, so new nodes never reuse an id).
    pub fn next_id(&self) -> u32 {
        self.next_id
    }
}
