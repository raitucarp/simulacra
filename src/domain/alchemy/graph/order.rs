//! The order a graph runs in: every node after the nodes that feed it (Kahn's algorithm).
//! A graph read from disk could hold a loop the editor would have refused; its nodes are
//! reported rather than run.

use super::{AlchemySpec, NodeId};
use std::collections::BTreeMap;

/// The nodes in running order, or `Err` with the nodes caught in a loop.
pub fn topological(spec: &AlchemySpec) -> Result<Vec<NodeId>, Vec<NodeId>> {
    let mut waiting: BTreeMap<NodeId, usize> = spec.nodes.iter().map(|node| (node.id, 0)).collect();
    for link in &spec.links {
        if let Some(count) = waiting.get_mut(&link.to.node) {
            *count += 1;
        }
    }
    let mut ready: Vec<NodeId> = waiting.iter().filter(|(_, count)| **count == 0).map(|(id, _)| *id).collect();
    let mut order = Vec::with_capacity(spec.nodes.len());
    while let Some(id) = ready.pop() {
        order.push(id);
        for link in spec.links.iter().filter(|link| link.from.node == id) {
            if let Some(count) = waiting.get_mut(&link.to.node) {
                *count -= 1;
                if *count == 0 {
                    ready.push(link.to.node);
                }
            }
        }
    }
    if order.len() == spec.nodes.len() {
        Ok(order)
    } else {
        Err(spec.nodes.iter().map(|node| node.id).filter(|id| !order.contains(id)).collect())
    }
}
