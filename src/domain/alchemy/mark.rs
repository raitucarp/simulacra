//! The mark on a post an alchemy graph wrote (which graph, which of its output nodes), or on
//! an agent's answer to one of its AI nodes (with the key the answer is cached under).
//! Stored in the post's extras; field names are persisted, never rename one.

use super::graph::NodeId;
use crate::domain::PostId;
use serde::{Deserialize, Serialize};

/// Where a post came from on the bench.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AlchemyMark {
    pub graph: PostId,
    pub node: NodeId,
    /// An agent's answer: the request's cache key (empty on a written output).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub key: String,
}
