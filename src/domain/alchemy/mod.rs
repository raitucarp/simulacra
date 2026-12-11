//! Alchemy: a node editor for text, kept pure (no UI, no I/O). Text from posts is the clay:
//! sources read it, and nodes dissolve it into fragments, coagulate fragments into new
//! wholes, cast chance over it, measure it, read it through lenses of literary theory, hand
//! it to agents, and transmute it with the text-operator library, until output nodes write
//! the result as new posts linked back to their sources.
//!
//! - [`socket`]: typed sockets, which types convert, why a link is refused.
//! - [`kind`], [`family`], [`ports`], [`params`]: every node kind, where it sits in the Add
//!   menu, its sockets and settings.
//! - [`graph`]: the saved graph (`PostKind::Alchemy`'s spec), links, loops, running order.
//! - [`eval`]: the cached, dependency-ordered run; agents' nodes wait for the queue.
//! - [`nodes`]: what each deterministic node does; [`transmute`]: the operator adapter.
//! - [`recipes`]: starter graphs.

pub mod eval;
pub mod family;
pub mod graph;
pub mod hash;
pub mod kind;
pub mod library;
pub mod mark;
pub mod metrics;
pub mod nodes;
pub mod params;
pub mod ports;
pub mod recipes;
pub mod socket;
pub mod text;
pub mod transmute;
pub mod value;
#[cfg(test)]
mod tests;

pub use eval::{ai_upstream, AiRequest, AiTask, Evaluation, Evaluator, NodeState, OutputAction, Problem, Writing};
pub use family::{Family, Shelf};
pub use graph::{AlchemySpec, Group, Link, Node, NodeId, Pin};
pub use kind::NodeKind;
pub use library::{EmptyLibrary, Library};
pub use mark::AlchemyMark;
pub use metrics::{Label, Metrics, StyleProfile};
pub use params::{ParamDef, ParamKind, ParamValue};
pub use ports::Port;
pub use recipes::{recipe, RecipeKey};
pub use socket::{accepts, Refusal, SocketType};
pub use value::Value;

/// The spec stored as `json` (an empty graph when it cannot be read, so the post is kept).
pub fn spec_from_json(json: &str) -> AlchemySpec {
    serde_json::from_str(json).unwrap_or_default()
}
