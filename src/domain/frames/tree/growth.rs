//! Which places of a tree grow children, and what a child is called (its words are
//! `frames.tool.<tool>.place.<child>.{name,hint}`, its ask is in the tool's prompt).
//!
//! To let a tree tool grow: a row in [`GROWTH`].

use super::{depth, root_region, TreePiece};
use crate::domain::frames::{Place, ToolKey};

/// Most levels under a fixed place (five whys reach five; a little room beyond).
pub const MAX_DEPTH: usize = 6;

/// The fixed places of a tool that grow, and the key of their children.
struct Growth {
    tool: ToolKey,
    roots: &'static [&'static str],
    child: &'static str,
}

const GROWTH: &[Growth] = &[
    Growth { tool: ToolKey::IssueTree, roots: &["branch"], child: "sub_branch" },
    Growth { tool: ToolKey::Ishikawa, roots: &["people", "methods", "machines", "materials", "measurements", "environment"], child: "sub_cause" },
    Growth { tool: ToolKey::FirstPrinciples, roots: &["assumption"], child: "truth" },
];

fn growth(tool: ToolKey) -> Option<&'static Growth> {
    GROWTH.iter().find(|growth| growth.tool == tool)
}

/// The key of a child piece of `tool` (`None` when its pieces never grow).
pub fn child_key(tool: ToolKey) -> Option<&'static str> {
    growth(tool).map(|growth| growth.child)
}

/// Whether pieces in the fixed place `root` of `tool` grow children.
pub fn grows(tool: ToolKey, root: &str) -> bool {
    growth(tool).is_some_and(|growth| growth.roots.contains(&root))
}

/// Whether a piece at `place` may take a child: it hangs from a place that grows, and is
/// not yet [`MAX_DEPTH`] deep.
pub fn can_grow<P: TreePiece>(tool: ToolKey, pieces: &[P], place: &Place) -> bool {
    root_region(tool, pieces, place).is_some_and(|region| grows(tool, region.key)) && depth(pieces, place) + 1 < MAX_DEPTH
}
