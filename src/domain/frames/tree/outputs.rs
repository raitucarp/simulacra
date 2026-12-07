//! What tree pieces can become: a to-do (undated: when to look into a cause is the
//! person's call). Issue-tree branches are questions to look into, fishbone causes and five
//! whys answers are causes to fix, and a first-principles rebuild is a new answer to try.

use crate::domain::frames::{PieceOutput, Place, ToolKey};

const TODO: Option<PieceOutput> = Some(PieceOutput::Todo { due: None });

/// What a piece of a tree tool at `place` can become (`None` for any other tool).
pub fn tree_output(tool: ToolKey, place: &Place) -> Option<PieceOutput> {
    match (tool, place) {
        (ToolKey::IssueTree, Place::Branch { .. }) => TODO,
        (ToolKey::Ishikawa, Place::Lane(_) | Place::Branch { parent: Some(_) }) => TODO,
        (ToolKey::FirstPrinciples, Place::Lane(0) | Place::Step(_)) => TODO,
        _ => None,
    }
}
