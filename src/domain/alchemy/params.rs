//! The inline settings of each kind of node. Keys are persisted in a graph's spec (never
//! rename one) and name locale keys `alchemy.param.<key>`; a choice's options name
//! `alchemy.option.<option>`.

use super::kind::NodeKind;
use serde::{Deserialize, Serialize};

/// What a setting holds and its default.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ParamKind {
    /// A number between `min` and `max`, moved by `step`.
    Number { min: f64, max: f64, step: f64, default: f64 },
    /// One of `options` (the first is the default).
    Choice(&'static [&'static str]),
    /// Free text: a query, a tag, an instruction.
    Text,
    /// A post picked from the library (its id).
    Post,
    /// A collection (its id).
    Collection,
    /// A frame (its post id), from the network's thinking tools.
    Frame,
    /// A publication (its post id).
    Publication,
    /// An agent (its profile id).
    Agent,
    /// A text-operator key (Transmute).
    Operator,
}

/// One setting of a node.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ParamDef {
    pub key: &'static str,
    pub kind: ParamKind,
}

/// A stored setting.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ParamValue {
    Number(f64),
    Text(String),
}

const fn def(key: &'static str, kind: ParamKind) -> ParamDef {
    ParamDef { key, kind }
}

const fn number(key: &'static str, min: f64, max: f64, default: f64) -> ParamDef {
    def(key, ParamKind::Number { min, max, step: 1.0, default })
}

const SEED: ParamDef = number("seed", 0.0, 9999.0, 7.0);
const TEXT: ParamDef = def("text", ParamKind::Text);
const LANGUAGES: &[&str] = &["en", "fr", "de", "es", "pt", "id", "ru", "ja", "zh", "ar"];

impl NodeKind {
    /// The settings shown inline and in the properties sidebar.
    pub fn params(self) -> &'static [ParamDef] {
        use NodeKind::*;
        match self {
            Post | Thread => const { &[def("post", ParamKind::Post)] },
            Collection | AddToCollection => const { &[def("collection", ParamKind::Collection)] },
            Frame => const { &[def("frame", ParamKind::Frame)] },
            AddToPublication => const { &[def("publication", ParamKind::Publication)] },
            Search => const { &[def("query", ParamKind::Text)] },
            Tag => const { &[def("tag", ParamKind::Text)] },
            AgentPosts => const { &[def("agent", ParamKind::Agent)] },
            Clipboard | ConstText => const { &[TEXT] },
            ConstNumber => const { &[number("value", -9999.0, 9999.0, 1.0)] },
            ConstSeed | Shuffle => const { &[SEED] },
            Punctuation => const { &[def("marks", ParamKind::Choice(&["commas", "stops", "dashes", "all"]))] },
            Ngrams => const { &[number("n", 1.0, 6.0, 2.0)] },
            Speakers => const { &[def("speaker", ParamKind::Text)] },
            Concat => const { &[def("joiner", ParamKind::Choice(&["space", "newline", "none"]))] },
            Braid => const { &[number("ratio_a", 1.0, 9.0, 2.0), number("ratio_b", 1.0, 9.0, 1.0)] },
            Sort => const { &[def("by", ParamKind::Choice(&["length", "sentiment", "alphabet"])), def("order", ParamKind::Choice(&["ascending", "descending"]))] },
            Sample => const { &[number("count", 1.0, 99.0, 3.0), SEED] },
            Dice => const { &[number("per_line", 1.0, 12.0, 4.0), SEED] },
            Markov => const { &[number("order", 1.0, 3.0, 1.0), number("length", 5.0, 200.0, 40.0), SEED] },
            Readability => const { &[def("language", ParamKind::Choice(LANGUAGES))] },
            Keyness | Collocations => const { &[number("top", 1.0, 50.0, 10.0)] },
            Concordance => const { &[def("keyword", ParamKind::Text), number("width", 1.0, 12.0, 4.0)] },
            Kristeva => const { &[number("phrase", 2.0, 8.0, 3.0)] },
            AnswerAs => const { &[def("agent", ParamKind::Agent)] },
            Translate => const { &[def("language", ParamKind::Choice(LANGUAGES))] },
            Rewrite => const { &[def("instruction", ParamKind::Text)] },
            Transmute => const { &[def("operator", ParamKind::Operator)] },
            ReplyTo => const { &[def("post", ParamKind::Post)] },
            _ => &[],
        }
    }

    /// The setting `key` of this kind.
    pub fn param(self, key: &str) -> Option<&'static ParamDef> {
        self.params().iter().find(|param| param.key == key)
    }
}

impl ParamDef {
    /// The value a new node starts with.
    pub fn default_value(&self) -> ParamValue {
        match self.kind {
            ParamKind::Number { default, .. } => ParamValue::Number(default),
            ParamKind::Choice(options) => ParamValue::Text(options.first().copied().unwrap_or_default().to_string()),
            _ => ParamValue::Text(String::new()),
        }
    }

    /// `value` kept inside this setting's range (a number is clamped and rounded to its step).
    pub fn clamp(&self, value: f64) -> f64 {
        match self.kind {
            ParamKind::Number { min, max, step, .. } => ((value / step).round() * step).clamp(min, max),
            _ => value,
        }
    }
}
