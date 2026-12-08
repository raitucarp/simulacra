//! Links between sockets: an output pin to an input pin, through optional reroute dots.
//! Joining two sockets checks that both exist, that their types convert, and that the link
//! would not close a loop; an input takes one link (a new one replaces the old).

use super::super::socket::{check, Refusal};
use super::{AlchemySpec, NodeId};
use serde::{Deserialize, Serialize};

/// One socket of one node: the node and the index of its port.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct Pin {
    pub node: NodeId,
    pub port: u8,
}

impl Pin {
    pub const fn new(node: NodeId, port: u8) -> Self {
        Self { node, port }
    }
}

/// A link from an output to an input.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Link {
    pub from: Pin,
    pub to: Pin,
    /// Reroute dots the curve passes through, in bench units.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub via: Vec<(i32, i32)>,
}

impl AlchemySpec {
    /// Whether output `from` may join input `to`, and why not.
    pub fn can_link(&self, from: Pin, to: Pin) -> Result<(), Refusal> {
        let (source, target) = (self.node(from.node).ok_or(Refusal::Missing)?, self.node(to.node).ok_or(Refusal::Missing)?);
        let out = source.kind.outputs().get(usize::from(from.port)).ok_or(Refusal::Missing)?;
        let input = target.kind.inputs().get(usize::from(to.port)).ok_or(Refusal::Missing)?;
        if from.node == to.node {
            return Err(Refusal::SameNode);
        }
        check(out.ty, input.ty)?;
        if self.reaches(to.node, from.node) {
            return Err(Refusal::Cycle);
        }
        Ok(())
    }

    /// Joins output `from` to input `to`, replacing the input's old link.
    pub fn link(&mut self, from: Pin, to: Pin) -> Result<(), Refusal> {
        self.can_link(from, to)?;
        self.links.retain(|link| link.to != to);
        self.links.push(Link { from, to, via: Vec::new() });
        Ok(())
    }

    /// Takes away the link into input `to`.
    pub fn unlink(&mut self, to: Pin) {
        self.links.retain(|link| link.to != to);
    }

    /// Adds a reroute dot at `at` to the link into `to`, between the dots it passes nearest.
    pub fn reroute(&mut self, to: Pin, at: (i32, i32)) {
        if let Some(link) = self.links.iter_mut().find(|link| link.to == to) {
            let index = link.via.iter().position(|dot| dot.0 > at.0).unwrap_or(link.via.len());
            link.via.insert(index, at);
        }
    }
}
