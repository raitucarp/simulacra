//! The fixed places of the tree tools. A tree's root is the frame's question; these are the
//! places its first pieces hang from (children grow under pieces, see [`super::growth`]).

use crate::domain::frames::{Place, Region, ToolKey};

/// Issue tree: the question splits into branches, each splitting again.
static ISSUE_TREE: [Region; 1] = [Region::new(Place::Branch { parent: None }, "branch")];

/// Fishbone: the problem is the head; the six classic cause categories (the 6M) are bones.
static ISHIKAWA: [Region; 6] = [
    Region::new(Place::Lane(0), "people"),
    Region::new(Place::Lane(1), "methods"),
    Region::new(Place::Lane(2), "machines"),
    Region::new(Place::Lane(3), "materials"),
    Region::new(Place::Lane(4), "measurements"),
    Region::new(Place::Lane(5), "environment"),
];

/// First principles: assumptions broken down to truths, then rebuilt; its five whys mode is
/// a chain of five steps (see `modes.rs`).
static FIRST_PRINCIPLES: [Region; 7] = [
    Region::new(Place::Branch { parent: None }, "assumption"),
    Region::new(Place::Lane(0), "rebuild"),
    Region::new(Place::Step(0), "why_1"),
    Region::new(Place::Step(1), "why_2"),
    Region::new(Place::Step(2), "why_3"),
    Region::new(Place::Step(3), "why_4"),
    Region::new(Place::Step(4), "why_5"),
];

/// The fixed places of a tree tool (none for any other).
pub fn tree_regions(tool: ToolKey) -> &'static [Region] {
    match tool {
        ToolKey::IssueTree => &ISSUE_TREE,
        ToolKey::Ishikawa => &ISHIKAWA,
        ToolKey::FirstPrinciples => &FIRST_PRINCIPLES,
        _ => &[],
    }
}
