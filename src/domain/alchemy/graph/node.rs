//! One node of a graph: its kind, place on the bench, settings, and whether it is muted (it
//! yields nothing) or bypassed (its first input passes straight through).

use super::super::kind::NodeKind;
use super::super::params::{ParamKind, ParamValue};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// A node's id, unique within its graph.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct NodeId(pub u32);

fn is_false(value: &bool) -> bool {
    !value
}

/// A node on the bench.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Node {
    pub id: NodeId,
    pub kind: NodeKind,
    /// Top-left corner in bench units.
    pub at: (i32, i32),
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub params: BTreeMap<String, ParamValue>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub muted: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub bypassed: bool,
}

impl Node {
    /// A node of `kind` at `at` with every setting at its default.
    pub fn new(id: NodeId, kind: NodeKind, at: (i32, i32)) -> Self {
        let params = kind.params().iter().map(|def| (def.key.to_string(), def.default_value())).collect();
        Self { id, kind, at, params, muted: false, bypassed: false }
    }

    /// The number setting `key` (its default when unset or not a number).
    pub fn number(&self, key: &str) -> f64 {
        let default = match self.kind.param(key).map(|def| def.kind) {
            Some(ParamKind::Number { default, .. }) => default,
            _ => 0.0,
        };
        match self.params.get(key) {
            Some(ParamValue::Number(value)) => *value,
            _ => default,
        }
    }

    /// The number setting `key` as a count (at least 1).
    pub fn count(&self, key: &str) -> usize {
        self.number(key).max(1.0) as usize
    }

    /// The text setting `key` (a choice's first option when unset).
    pub fn text(&self, key: &str) -> String {
        match self.params.get(key) {
            Some(ParamValue::Text(text)) => text.clone(),
            Some(ParamValue::Number(n)) => n.to_string(),
            None => self.kind.param(key).map(|def| def.default_value()).and_then(|value| match value {
                ParamValue::Text(text) => Some(text),
                ParamValue::Number(_) => None,
            }).unwrap_or_default(),
        }
    }

    /// Sets `key` to `value` (a number is clamped to its setting's range).
    pub fn set(&mut self, key: &str, value: ParamValue) {
        let value = match (value, self.kind.param(key)) {
            (ParamValue::Number(n), Some(def)) => ParamValue::Number(def.clamp(n)),
            (value, _) => value,
        };
        self.params.insert(key.to_string(), value);
    }
}
