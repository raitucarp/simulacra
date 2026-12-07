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
    if let (Place::Step(_), true) = (place, super::steps::is_ordered(tool)) {
        return super::steps::output_of(tool, place);
    }
    // Undated to-dos: the blue hat's next step, and a decision matrix's option once chosen.
    if let (ToolKey::LadderOfInference, Place::Rung(0)) | (ToolKey::AbstractionLadder, Place::Rung(4)) | (ToolKey::SixHats, Place::Lane(5)) | (ToolKey::DecisionMatrix, Place::Cell { row: 1.., col: 0 }) = (tool, place) {
        return Some(PieceOutput::Todo { due: None });
    }
    let Place::Quadrant(quadrant) = place else { return super::tree::outputs::tree_output(tool, place) };
    let due = |due| Some(PieceOutput::Todo { due: Some(due) });
    use Quadrant::{BottomLeft as BL, BottomRight as BR, TopLeft as TL, TopRight as TR};
    match (tool, quadrant) {
        (ToolKey::Eisenhower, TL) => due("today"),
        (ToolKey::Eisenhower, TR) => due("next-week"),
        // Impact–effort: quick wins now, big bets planned, fill-ins whenever there is time.
        (ToolKey::ImpactEffort, TL) => due("today"),
        (ToolKey::ImpactEffort, TR) => due("next-week"),
        (ToolKey::ImpactEffort, BL) => Some(PieceOutput::Todo { due: None }),
        // Hard choice: the two that matter little are decided at once.
        (ToolKey::HardChoice, BL | BR) => due("today"),
        // Speed or quality: ship and try today, give the one-way door a check tomorrow.
        (ToolKey::SpeedOrQuality, BL | TL) => due("today"),
        (ToolKey::SpeedOrQuality, BR) => due("tomorrow"),
        // Cynefin: apply the best practice, or act now to steady the chaos.
        (ToolKey::Cynefin, BL | BR) => due("today"),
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
