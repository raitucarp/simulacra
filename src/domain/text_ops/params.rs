//! Typed operator parameters: a [`ParamSpec`] declares a key, a kind, a default and a range;
//! [`Params`] holds the values a modifier set, read back clamped (a stale or damaged value
//! reads as the default, never as an error).

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// What a parameter holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParamKind {
    /// A whole number within `min..=max`.
    Int { min: i64, max: i64, default: i64 },
    /// One of `options` (stable keys; locale keys `studio.choice.<option>`).
    Choice { options: &'static [&'static str], default: &'static str },
    /// An agent's id (empty: any agent); the UI lists the agents.
    Agent,
}

/// One declared parameter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ParamSpec {
    /// Stable key (locale keys `studio.param.<key>`).
    pub key: &'static str,
    pub kind: ParamKind,
}

impl ParamSpec {
    pub const fn int(key: &'static str, min: i64, max: i64, default: i64) -> Self {
        Self { key, kind: ParamKind::Int { min, max, default } }
    }

    pub const fn choice(key: &'static str, options: &'static [&'static str], default: &'static str) -> Self {
        Self { key, kind: ParamKind::Choice { options, default } }
    }

    pub const fn agent(key: &'static str) -> Self {
        Self { key, kind: ParamKind::Agent }
    }

    /// The default value.
    pub fn default_value(&self) -> ParamValue {
        match self.kind {
            ParamKind::Int { default, .. } => ParamValue::Int(default),
            ParamKind::Choice { default, .. } => ParamValue::Text(default.to_string()),
            ParamKind::Agent => ParamValue::Text(String::new()),
        }
    }
}

/// A stored value.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ParamValue {
    Int(i64),
    Text(String),
}

/// The values one modifier set, by key (sorted, so hashing them is stable).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Params(BTreeMap<String, ParamValue>);

impl Params {
    /// Every parameter of `specs` at its default.
    pub fn defaults(specs: &[ParamSpec]) -> Self {
        Self(specs.iter().map(|spec| (spec.key.to_string(), spec.default_value())).collect())
    }

    /// Sets `key` to `value`.
    pub fn set(&mut self, key: &str, value: ParamValue) {
        self.0.insert(key.to_string(), value);
    }

    /// `self` with `key` set (for tests and callers building params).
    pub fn with(mut self, key: &str, value: ParamValue) -> Self {
        self.set(key, value);
        self
    }

    /// The raw value of `key`.
    pub fn raw(&self, key: &str) -> Option<&ParamValue> {
        self.0.get(key)
    }

    /// The number `spec` holds, clamped to its range (the default when missing).
    pub fn int(&self, spec: &ParamSpec) -> i64 {
        let ParamKind::Int { min, max, default } = spec.kind else { return 0 };
        match self.0.get(spec.key) {
            Some(ParamValue::Int(value)) => (*value).clamp(min, max),
            _ => default,
        }
    }

    /// The option `spec` holds (the default when missing or no longer an option).
    pub fn choice(&self, spec: &ParamSpec) -> &'static str {
        let ParamKind::Choice { options, default } = spec.kind else { return "" };
        match self.0.get(spec.key) {
            Some(ParamValue::Text(text)) => options.iter().find(|option| **option == text.as_str()).copied().unwrap_or(default),
            _ => default,
        }
    }

    /// The text `key` holds (empty when missing).
    pub fn text(&self, key: &str) -> &str {
        match self.0.get(key) {
            Some(ParamValue::Text(text)) => text,
            _ => "",
        }
    }

    /// The values as stable JSON (for hashing).
    pub fn canonical(&self) -> String {
        serde_json::to_string(&self.0).unwrap_or_default()
    }
}
