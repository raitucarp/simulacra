//! Gathering a node's inputs from what ran upstream, and hashing them with its settings.

use super::super::graph::{AlchemySpec, Node};
use super::super::hash::StableHash;
use super::super::library::Library;
use super::super::params::ParamValue;
use super::super::value::Value;
use super::NodeState;
use std::collections::BTreeMap;

/// A node's inputs, converted to its socket types (`None`: something upstream is not ready).
pub(super) fn gather(spec: &AlchemySpec, node: &Node, states: &BTreeMap<super::NodeId, NodeState>, library: &dyn Library) -> Option<Vec<Value>> {
    let mut values = Vec::with_capacity(node.kind.inputs().len());
    for (index, port) in node.kind.inputs().iter().enumerate() {
        let Some(link) = spec.link_into(node.id, index as u8) else {
            values.push(Value::empty(port.ty));
            continue;
        };
        match states.get(&link.from.node) {
            Some(NodeState::Ready(outputs)) => {
                let value = outputs.get(usize::from(link.from.port)).map(|value| value.coerce(port.ty, library));
                values.push(value.unwrap_or_else(|| Value::empty(port.ty)));
            }
            Some(NodeState::Muted) | None => values.push(Value::empty(port.ty)),
            Some(_) => return None,
        }
    }
    Some(values)
}

/// The cache key of `node` over `inputs`: its kind, settings, bypass and every input.
pub(super) fn key(node: &Node, inputs: &[Value]) -> u64 {
    let mut hash = StableHash::default();
    hash.str(node.kind.key()).u64(u64::from(node.bypassed));
    for (name, value) in &node.params {
        hash.str(name);
        match value {
            ParamValue::Number(n) => hash.f64(*n),
            ParamValue::Text(text) => hash.str(text),
        };
    }
    inputs.iter().for_each(|value| value.feed(&mut hash));
    hash.finish()
}

/// A bypassed node's outputs: its first input passed to its first output, empty elsewhere.
pub(super) fn bypass(node: &Node, inputs: &[Value], library: &dyn Library) -> Vec<Value> {
    node.kind
        .outputs()
        .iter()
        .enumerate()
        .map(|(index, port)| match (index, inputs.first()) {
            (0, Some(value)) => value.coerce(port.ty, library),
            _ => Value::empty(port.ty),
        })
        .collect()
}
