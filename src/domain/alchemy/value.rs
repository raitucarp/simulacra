//! What flows along a link, its conversions between socket types, and its stable hash.

use super::hash::StableHash;
use super::library::Library;
use super::metrics::{Metrics, StyleProfile};
use super::socket::SocketType;
use crate::domain::PostId;

/// A value on a socket.
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Text(String),
    Fragments(Vec<String>),
    Posts(Vec<PostId>),
    Number(f64),
    Choice(String),
    Seed(u64),
    Style(StyleProfile),
    Metrics(Metrics),
}

impl Value {
    /// The socket type this value fills.
    pub fn socket(&self) -> SocketType {
        match self {
            Self::Text(_) => SocketType::Text,
            Self::Fragments(_) => SocketType::Fragments,
            Self::Posts(_) => SocketType::PostRef,
            Self::Number(_) => SocketType::Number,
            Self::Choice(_) => SocketType::Choice,
            Self::Seed(_) => SocketType::Seed,
            Self::Style(_) => SocketType::Style,
            Self::Metrics(_) => SocketType::Metrics,
        }
    }

    /// The empty value of `ty`, read by an input nothing is linked to.
    pub fn empty(ty: SocketType) -> Self {
        match ty {
            SocketType::Text => Self::Text(String::new()),
            SocketType::Fragments => Self::Fragments(Vec::new()),
            SocketType::PostRef => Self::Posts(Vec::new()),
            SocketType::Number => Self::Number(0.0),
            SocketType::Choice => Self::Choice(String::new()),
            SocketType::Seed => Self::Seed(0),
            SocketType::Style => Self::Style(StyleProfile::default()),
            SocketType::Metrics => Self::Metrics(Metrics::default()),
        }
    }

    /// This value converted for a socket of type `to` (posts read through `library`); the
    /// empty value of `to` when the types do not convert.
    pub fn coerce(&self, to: SocketType, library: &dyn Library) -> Value {
        if self.socket() == to {
            return self.clone();
        }
        match (self, to) {
            (Self::Text(text), SocketType::Fragments) => Self::Fragments(if text.trim().is_empty() { Vec::new() } else { vec![text.clone()] }),
            (Self::Fragments(parts), SocketType::Text) => Self::Text(parts.join(" ")),
            (Self::Posts(ids), SocketType::Text) => Self::Text(post_texts(ids, library).join("\n")),
            (Self::Posts(ids), SocketType::Fragments) => Self::Fragments(post_texts(ids, library)),
            (Self::Number(n), SocketType::Seed) => Self::Seed(n.abs() as u64),
            (Self::Seed(seed), SocketType::Number) => Self::Number(*seed as f64),
            (Self::Number(n), SocketType::Text) => Self::Text(super::metrics::round(*n)),
            (Self::Choice(choice), SocketType::Text) => Self::Text(choice.clone()),
            (Self::Metrics(metrics), SocketType::Text) => Self::Text(metrics.to_text()),
            _ => Self::empty(to),
        }
    }

    /// The value as one text (for previews and outputs).
    pub fn preview(&self) -> String {
        match self {
            Self::Fragments(parts) => parts.join(" / "),
            Self::Posts(ids) => ids.iter().map(PostId::as_str).collect::<Vec<_>>().join(", "),
            Self::Seed(seed) => seed.to_string(),
            Self::Style(style) => style.metrics().to_text(),
            other => match other.coerce(SocketType::Text, &super::library::EmptyLibrary) {
                Self::Text(text) => text,
                _ => String::new(),
            },
        }
    }

    /// Feeds this value into `hash`.
    pub fn feed(&self, hash: &mut StableHash) {
        hash.str(self.socket().key());
        match self {
            Self::Text(text) | Self::Choice(text) => {
                hash.str(text);
            }
            Self::Fragments(parts) => parts.iter().for_each(|part| {
                hash.str(part);
            }),
            Self::Posts(ids) => ids.iter().for_each(|id| {
                hash.str(id);
            }),
            Self::Number(n) => {
                hash.f64(*n);
            }
            Self::Seed(seed) => {
                hash.u64(*seed);
            }
            Self::Style(style) => {
                hash.str(&style.metrics().to_text());
            }
            Self::Metrics(metrics) => {
                hash.str(&metrics.to_text());
            }
        }
    }
}

fn post_texts(ids: &[PostId], library: &dyn Library) -> Vec<String> {
    ids.iter().filter_map(|id| library.post_text(id)).collect()
}
