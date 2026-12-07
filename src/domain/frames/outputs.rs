//! What a piece can turn into once the frame has done its work: a to-do with a due day (so
//! the due reminder picks it up). The to-do is a new post in the to-do syntax, quoting the
//! piece.
//!
//! To add a tool's outputs: an arm in [`output_of`] for its places.

use super::place::{Place, Quadrant};
use super::tool::ToolKey;

/// What a piece can become.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PieceOutput {
    /// A to-do, due on this phrase of the to-do syntax (`today`, `next week`), or undated.
    Todo { due: Option<&'static str> },
    /// A reply drafted from every step of the frame (see [`super::steps::draft_of`]), opened in
    /// the composer to read over before it is posted.
    Reply,
}

/// What a piece of `tool` at `place` can become, if anything.
pub fn output_of(tool: ToolKey, place: &Place) -> Option<PieceOutput> {
    match (tool, place) {
        (ToolKey::Eisenhower, Place::Quadrant(Quadrant::TopLeft)) => Some(PieceOutput::Todo { due: Some("today") }),
        (ToolKey::Eisenhower, Place::Quadrant(Quadrant::TopRight)) => Some(PieceOutput::Todo { due: Some("next-week") }),
        // The blue hat steers: its next step is a to-do; so is a decision matrix's option, once chosen.
        (ToolKey::SixHats, Place::Lane(5)) => Some(PieceOutput::Todo { due: None }),
        (ToolKey::DecisionMatrix, Place::Cell { row: 1.., col: 0 }) => Some(PieceOutput::Todo { due: None }),
        (ToolKey::LadderOfInference, Place::Rung(0)) | (ToolKey::AbstractionLadder, Place::Rung(4)) => Some(PieceOutput::Todo { due: None }),
        (_, Place::Step(_)) => super::steps::output_of(tool, place),
        _ => None,
    }
}

/// `text` as one to-do line of the to-do syntax: one line, any box it already had dropped,
/// then its due phrase.
pub fn todo_line(text: &str, due: Option<&str>) -> String {
    let line = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let line = ["[ ]", "[x]", "[X]", "- [ ]"].iter().find_map(|mark| line.strip_prefix(mark)).unwrap_or(&line).trim();
    match due {
        Some(due) => format!("[ ] {line} ^{due}"),
        None => format!("[ ] {line}"),
    }
}
