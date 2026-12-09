//! The `alchemy` set: the `canvas` set with three graphs on the bench, built from the demo's
//! posts. A cut-up of Weil's thread on attention, a "Summarize and contrast" waiting for its
//! agents, and a graph reading the week's reading frame into the seed's publication.

use crate::domain::alchemy::{recipe, AlchemySpec, NodeId, NodeKind, ParamValue, Pin, RecipeKey};
use crate::domain::post::PostKind;
use crate::domain::{Post, PostId};
use crate::error::Result;
use crate::state::seed::SEED_PUBLICATION_ID;
use crate::state::AppState;
use jiff::{Timestamp, ToSpan};

/// The graphs' ids.
const CUT_UP: &str = "demo_alchemy_cut_up";
const CONTRAST: &str = "demo_alchemy_contrast";
const BOOKLET: &str = "demo_alchemy_booklet";
const NETWORK: &str = "net_philosophy";
const AUTHOR: &str = "user_main";
/// The thread the recipes read, and the words the contrast searches for.
const THREAD: &str = "demo_p03";
const SEARCH: &str = "attention";
/// The contrast's search node (the recipe's second).
const SEARCH_NODE: NodeId = NodeId(1);

fn set(spec: &mut AlchemySpec, node: NodeId, key: &str, value: &str) {
    if let Some(node) = spec.node_mut(node) {
        node.set(key, ParamValue::Text(value.to_string()));
    }
}

/// The frame of the week's reading, measured, and added to the end of the publication.
fn booklet() -> AlchemySpec {
    let mut spec = AlchemySpec::default();
    let frame = spec.add(NodeKind::Frame, (0, 0));
    let publish = spec.add(NodeKind::AddToPublication, (600, 0));
    let count = spec.add(NodeKind::WordCount, (300, 240));
    let preview = spec.add(NodeKind::Preview, (600, 240));
    set(&mut spec, frame, "frame", super::canvas::FRAME);
    set(&mut spec, publish, "publication", SEED_PUBLICATION_ID);
    for (from, to) in [(Pin::new(frame, 1), Pin::new(publish, 0)), (Pin::new(frame, 1), Pin::new(count, 0)), (Pin::new(count, 0), Pin::new(preview, 0))] {
        let _ = spec.link(from, to);
    }
    spec
}

/// The three graphs, newest last: id, title, spec and how many hours before `now` each was made.
fn graphs() -> [(&'static str, &'static str, AlchemySpec, i64); 3] {
    let thread = Some(PostId::new(THREAD));
    let mut contrast = recipe(RecipeKey::SummarizeContrast, thread.clone());
    set(&mut contrast, SEARCH_NODE, "query", SEARCH);
    [(CUT_UP, "Cut-up", recipe(RecipeKey::CutUp, thread), 3), (CONTRAST, "Summarize and contrast", contrast, 2), (BOOKLET, "The week's reading, into the book", booklet(), 1)]
}

pub(super) fn add(state: &mut AppState, now: Timestamp) -> Result<()> {
    let mut posts = Vec::new();
    for (id, title, spec, hours) in graphs() {
        let post = Post::create_with_attachments(id, NETWORK, AUTHOR, title, None, None, None, None, None)?;
        posts.push(Post { created_at: now.checked_sub(hours.hours()).unwrap_or(now), kind: PostKind::Alchemy(Box::new(spec)), ..post });
    }
    state.publish_batch(posts).map(|_| ())
}
