//! Starter recipes: small graphs to begin from, each seeded with a post when opened from one.
//! Keys name locale keys `alchemy.recipe.<key>.{name,hint}` and art keys `alchemy_recipe_<key>`.

use super::graph::{AlchemySpec, NodeId, Pin};
use super::kind::NodeKind;
use super::params::ParamValue;
use crate::domain::document::keyed::keyed_enum;
use crate::domain::PostId;

keyed_enum! {
    /// A starter recipe. Stored in a graph's spec; never rename one.
    RecipeKey {
        CutUp => "cut_up",
        BraidVoices => "braid_voices",
        SummarizeContrast => "summarize_contrast",
        OulipoN7 => "oulipo_n7",
        TagConcordance => "tag_concordance",
        ProppMap => "propp_map",
    }
}

/// Horizontal step between columns of a recipe, in bench units.
const COLUMN: i32 = 280;
/// Vertical step between rows.
const ROW: i32 = 200;

struct Builder {
    spec: AlchemySpec,
    seed: Option<PostId>,
}

impl Builder {
    fn node(&mut self, kind: NodeKind, (column, row): (i32, i32)) -> NodeId {
        let id = self.spec.add(kind, (column * COLUMN, row * ROW));
        if let (Some(seed), true) = (&self.seed, matches!(kind, NodeKind::Post | NodeKind::Thread)) {
            self.set(id, "post", ParamValue::Text(seed.to_string()));
        }
        id
    }

    fn set(&mut self, id: NodeId, key: &str, value: ParamValue) {
        if let Some(node) = self.spec.node_mut(id) {
            node.set(key, value);
        }
    }

    fn join(&mut self, from: (NodeId, u8), to: (NodeId, u8)) {
        let _ = self.spec.link(Pin::new(from.0, from.1), Pin::new(to.0, to.1));
    }
}

/// A new graph from `recipe`, its post and thread sources reading `seed` when given.
pub fn recipe(key: RecipeKey, seed: Option<PostId>) -> AlchemySpec {
    let mut b = Builder { spec: AlchemySpec::default(), seed };
    b.spec.recipe = Some(key.key().to_string());
    match key {
        RecipeKey::CutUp => {
            chain(&mut b, NodeKind::Thread, &[NodeKind::Clauses, NodeKind::Shuffle, NodeKind::Concat, NodeKind::Preview]);
        }
        RecipeKey::OulipoN7 => {
            let ids = chain(&mut b, NodeKind::Post, &[NodeKind::Transmute, NodeKind::Preview]);
            b.set(ids[1], "operator", ParamValue::Text("n_plus_7".to_string()));
        }
        RecipeKey::ProppMap => {
            let ids = chain(&mut b, NodeKind::Thread, &[NodeKind::Propp, NodeKind::ThreadOut]);
            let metrics = b.node(NodeKind::Preview, (2, 1));
            b.join((ids[1], 1), (metrics, 0));
        }
        RecipeKey::TagConcordance => {
            let ids = chain(&mut b, NodeKind::Tag, &[NodeKind::Concordance, NodeKind::Preview]);
            let count = b.node(NodeKind::WordCount, (1, 1));
            b.join((ids[0], 1), (count, 0));
        }
        RecipeKey::BraidVoices => two_voices(&mut b),
        RecipeKey::SummarizeContrast => summarize_contrast(&mut b),
    }
    b.spec
}

/// `first` then each of `rest` in a row, each fed by the one before (first ports).
fn chain(b: &mut Builder, first: NodeKind, rest: &[NodeKind]) -> Vec<NodeId> {
    let mut ids = vec![b.node(first, (0, 0))];
    for (column, kind) in rest.iter().enumerate() {
        let id = b.node(*kind, (column as i32 + 1, 0));
        let from = *ids.last().unwrap_or(&id);
        let port = u8::from(b.spec.node(from).is_some_and(|n| n.kind.is_source()));
        b.join((from, port), (id, 0));
        ids.push(id);
    }
    ids
}

fn two_voices(b: &mut Builder) {
    let (first, second) = (b.node(NodeKind::AgentPosts, (0, 0)), b.node(NodeKind::AgentPosts, (0, 1)));
    let (split_a, split_b) = (b.node(NodeKind::Sentences, (1, 0)), b.node(NodeKind::Sentences, (1, 1)));
    let braid = b.node(NodeKind::Braid, (2, 0));
    let out = b.node(NodeKind::ThreadOut, (3, 0));
    b.join((first, 1), (split_a, 0));
    b.join((second, 1), (split_b, 0));
    b.join((split_a, 0), (braid, 0));
    b.join((split_b, 0), (braid, 1));
    b.join((braid, 0), (out, 0));
}

fn summarize_contrast(b: &mut Builder) {
    let (thread, other) = (b.node(NodeKind::Thread, (0, 0)), b.node(NodeKind::Search, (0, 1)));
    let (first, second) = (b.node(NodeKind::Summarize, (1, 0)), b.node(NodeKind::Summarize, (1, 1)));
    let contrast = b.node(NodeKind::Rewrite, (2, 0));
    b.set(contrast, "instruction", ParamValue::Text("Set the two side by side and name where they differ.".to_string()));
    let out = b.node(NodeKind::Preview, (3, 0));
    b.join((thread, 1), (first, 0));
    b.join((other, 1), (second, 0));
    b.join((first, 0), (contrast, 0));
    b.join((second, 0), (contrast, 1));
    b.join((contrast, 0), (out, 0));
}
