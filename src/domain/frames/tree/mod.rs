//! Trees: boards whose pieces grow from a root (issue tree, fishbone, first principles). A
//! top-level piece sits in one of the tool's fixed places (`Place::Branch` with no parent,
//! a fishbone bone); a child names its parent, `Place::Branch { parent: Some(id) }`, the
//! parent being any piece of the same frame (written or linked). Nothing new is stored: the
//! parent is the slot's place, so older frames read as they were.
//!
//! Chains are walked with a loop guard, so a damaged link never hangs a board: a piece whose
//! chain does not end in a fixed place is not on the tree, and shows in the tray.
//!
//! - [`growth`]: which places grow children and what a child is called;
//! - [`context`]: what an agent is told about the pieces around the one it writes;
//! - [`regions`], [`prompts`], [`outputs`]: the tree tools' places, asks and to-dos.

pub mod context;
pub mod growth;
pub mod outputs;
pub mod prompts;
pub mod regions;

use super::place::{Place, Region};
use super::regions::region_at;
use super::tool::ToolKey;
use crate::domain::PostId;

pub use context::{fill_context, FillContext};
pub use growth::{can_grow, child_key, grows, MAX_DEPTH};

/// A piece as a tree sees it: its id and its place.
pub trait TreePiece {
    fn tree_id(&self) -> &PostId;
    fn tree_place(&self) -> &Place;
}

/// The parent `place` names, if it is a child's place.
pub fn parent_of(place: &Place) -> Option<&PostId> {
    match place {
        Place::Branch { parent: Some(parent) } => Some(parent),
        _ => None,
    }
}

/// The place of a child of `parent`.
pub fn under(parent: PostId) -> Place {
    Place::Branch { parent: Some(parent) }
}

/// The children of `parent`, in the order of `pieces`.
pub fn children<'a, P: TreePiece>(pieces: &'a [P], parent: &PostId) -> impl Iterator<Item = &'a P> + 'a {
    let parent = parent.clone();
    pieces.iter().filter(move |piece| parent_of(piece.tree_place()) == Some(&parent))
}

/// The pieces above `place`, nearest first; the walk stops at a missing parent or a loop.
pub fn ancestors<'a, P: TreePiece>(pieces: &'a [P], place: &Place) -> Vec<&'a P> {
    let mut chain: Vec<&'a P> = Vec::new();
    let mut parent = parent_of(place).cloned();
    while let Some(id) = parent {
        if chain.iter().any(|seen| seen.tree_id() == &id) {
            break;
        }
        let Some(found) = pieces.iter().find(|piece| piece.tree_id() == &id) else { break };
        chain.push(found);
        parent = parent_of(found.tree_place()).cloned();
    }
    chain
}

/// Where the chain above `place` starts: `place` itself when it names no parent, else the
/// top piece's place; `None` when a parent is missing or the chain loops.
pub fn root_place<'a, P: TreePiece>(pieces: &'a [P], place: &'a Place) -> Option<&'a Place> {
    let top = ancestors(pieces, place).last().map_or(place, |piece| piece.tree_place());
    parent_of(top).is_none().then_some(top)
}

/// The fixed place of `tool` a piece at `place` hangs from, if it is on the board.
pub fn root_region<P: TreePiece>(tool: ToolKey, pieces: &[P], place: &Place) -> Option<&'static Region> {
    region_at(tool, root_place(pieces, place)?)
}

/// How deep a piece at `place` sits: 0 in a fixed place, 1 under a top-level piece.
pub fn depth<P: TreePiece>(pieces: &[P], place: &Place) -> usize {
    ancestors(pieces, place).len()
}

/// The key of the words and the ask of `place` on a `tool` board: its region's key, or the
/// tool's child key for a child's place.
pub fn place_key(tool: ToolKey, place: &Place) -> Option<&'static str> {
    match place {
        Place::Branch { parent: Some(_) } => child_key(tool),
        _ => region_at(tool, place).map(|region| region.key),
    }
}

/// Whether a piece written or asked for at `place` would sit on the board.
pub fn holds<P: TreePiece>(tool: ToolKey, pieces: &[P], place: &Place) -> bool {
    root_region(tool, pieces, place).is_some()
}
