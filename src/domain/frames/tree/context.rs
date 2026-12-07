//! What an agent is told about the pieces around the one it writes: the path from the
//! question down to the piece it goes under (a tree), the pieces already in the place (so
//! branches do not overlap and causes are not repeated), and the step before (a chain such
//! as five whys, one why at a time). Any tool's place gets the pieces beside it.

use super::{ancestors, children, parent_of, TreePiece};
use crate::domain::frames::Place;
use crate::domain::PostId;

/// Most pieces quoted from beside the place.
const MOST_BESIDE: usize = 12;

/// The pieces around a place, as their first lines.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FillContext {
    /// The pieces above the place, from the top down to the one it goes under.
    pub above: Vec<String>,
    /// The pieces already in the place.
    pub beside: Vec<String>,
    /// The pieces of the step before it.
    pub before: Vec<String>,
}

fn quoted(texts: &[String]) -> String {
    texts.iter().map(|text| format!("\"{}\"", text.trim())).collect::<Vec<_>>().join("; ")
}

impl FillContext {
    /// The sentences added to the agent's prompt (empty, or starting with a space).
    pub fn lines(&self) -> String {
        let mut out = String::new();
        if let Some(parent) = self.above.last() {
            out.push_str(&format!(" It goes under \"{}\" (the path from the question: {}).", parent.trim(), quoted(&self.above)));
        }
        if !self.before.is_empty() {
            out.push_str(&format!(" The step before says: {}.", quoted(&self.before)));
        }
        if !self.beside.is_empty() {
            out.push_str(&format!(" Already there, so do not repeat or overlap them: {}.", quoted(&self.beside)));
        }
        out
    }
}

/// The context of `place` among `pieces`, each read by `text` (its first line).
pub fn fill_context<P: TreePiece>(place: &Place, pieces: &[P], text: impl Fn(&PostId) -> Option<String>) -> FillContext {
    let texts = |found: Vec<&P>| found.into_iter().filter_map(|piece| text(piece.tree_id())).collect::<Vec<_>>();
    let mut above = texts(ancestors(pieces, place));
    above.reverse();
    let beside_pieces: Vec<&P> = match parent_of(place) {
        Some(parent) => children(pieces, parent).collect(),
        None => pieces.iter().filter(|piece| piece.tree_place() == place).collect(),
    };
    let mut beside = texts(beside_pieces);
    beside.truncate(MOST_BESIDE);
    let before = match place {
        Place::Step(step) if *step > 0 => texts(pieces.iter().filter(|piece| piece.tree_place() == &Place::Step(step - 1)).collect()),
        _ => Vec::new(),
    };
    FillContext { above, beside, before }
}
