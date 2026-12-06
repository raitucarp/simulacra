//! The mark on a post an alchemy graph wrote: which graph, and which of its output nodes.
//! Stored in the post's extras; field names are persisted, never rename one.

use super::graph::NodeId;
use crate::domain::PostId;
use serde::{Deserialize, Serialize};

/// Where a post came from on the bench.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AlchemyMark {
    pub graph: PostId,
    pub node: NodeId,
}
