//! What the output nodes write when a graph is run, and the posts each result came from (so
//! the new posts link back to their sources).

use super::super::graph::{AlchemySpec, Node, NodeId};
use super::super::kind::NodeKind;
use super::super::library::Library;
use super::super::value::Value;
use super::{Evaluation, NodeState};
use crate::domain::PostId;
use std::collections::BTreeSet;

/// Where an output node sends its text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OutputAction {
    /// A new post (a thread when longer than one post).
    NewPost,
    /// A reply to this post.
    Reply(PostId),
    /// A thread of posts, one per fragment.
    Thread,
    /// A new post filed in this collection.
    Collection(String),
    /// New posts added to the end of this publication.
    Publication(PostId),
    /// Shown on the bench only.
    Preview,
}

/// One output node's result.
#[derive(Debug, Clone, PartialEq)]
pub struct Writing {
    pub node: NodeId,
    pub action: OutputAction,
    /// The texts to write, in order (one per post of a thread).
    pub texts: Vec<String>,
    /// The posts the texts came from.
    pub sources: Vec<PostId>,
}

/// The writings of every ready output node of `spec`.
pub(super) fn writings(spec: &AlchemySpec, evaluation: &Evaluation, library: &dyn Library) -> Vec<Writing> {
    spec.nodes
        .iter()
        .filter(|node| node.kind.is_output())
        .filter_map(|node| {
            let value = evaluation.state(node.id)?.output(0)?;
            let texts = match (node.kind, value) {
                (NodeKind::ThreadOut, Value::Fragments(parts)) => parts.clone(),
                (_, value) => vec![value.coerce(super::super::socket::SocketType::Text, library).preview()],
            };
            let texts: Vec<String> = texts.into_iter().filter(|text| !text.trim().is_empty()).collect();
            let action = action(node)?;
            (!texts.is_empty()).then(|| Writing { node: node.id, action, texts, sources: sources(spec, evaluation, node.id) })
        })
        .collect()
}

/// Where output `node` writes (`None` while the post, collection or publication it names is unset).
fn action(node: &Node) -> Option<OutputAction> {
    let (post, collection, publication) = (node.text("post"), node.text("collection"), node.text("publication"));
    Some(match node.kind {
        NodeKind::NewPost => OutputAction::NewPost,
        NodeKind::ReplyTo if !post.is_empty() => OutputAction::Reply(PostId::new(post)),
        NodeKind::ThreadOut => OutputAction::Thread,
        NodeKind::AddToCollection if !collection.is_empty() => OutputAction::Collection(collection),
        NodeKind::AddToPublication if !publication.is_empty() => OutputAction::Publication(PostId::new(publication)),
        NodeKind::Preview => OutputAction::Preview,
        _ => return None,
    })
}

/// The posts read by the source nodes upstream of `node`, without repeats, in order.
pub fn sources(spec: &AlchemySpec, evaluation: &Evaluation, node: NodeId) -> Vec<PostId> {
    let (mut stack, mut seen, mut found) = (vec![node], BTreeSet::new(), Vec::new());
    while let Some(at) = stack.pop() {
        if !seen.insert(at) {
            continue;
        }
        let is_source = spec.node(at).is_some_and(|n| n.kind.is_source());
        if let (true, Some(NodeState::Ready(values))) = (is_source, evaluation.state(at)) {
            for value in values {
                if let Value::Posts(ids) = value {
                    found.extend(ids.iter().filter(|id| !found.contains(*id)).cloned().collect::<Vec<_>>());
                }
            }
        }
        stack.extend(spec.upstream(at));
    }
    found
}
