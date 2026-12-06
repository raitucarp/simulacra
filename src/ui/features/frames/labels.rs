//! The words of Frames: each tool's name and blurb, its families, its places and the axes of
//! its grid, all from the locale files (`frames.*`).

use crate::domain::frames::{region_at, Family, Place, ToolKey};
use crate::ui::features::data::tr;

/// A tool's name ("Eisenhower matrix").
pub fn tool_name(tool: ToolKey) -> String {
    tr(&format!("frames.tool.{}.name", tool.key()))
}

/// What a tool is for, in one line.
pub fn tool_blurb(tool: ToolKey) -> String {
    tr(&format!("frames.tool.{}.blurb", tool.key()))
}

/// A family's name ("Decide", "See the system").
pub fn family_name(family: Family) -> String {
    tr(&format!("frames.family.{}", family.key()))
}

/// The name of `tool`'s region `key` ("Do it").
pub fn region_name(tool: ToolKey, key: &str) -> String {
    tr(&format!("frames.tool.{}.place.{key}.name", tool.key()))
}

/// What `tool`'s region `key` holds ("Urgent and important").
pub fn region_hint(tool: ToolKey, key: &str) -> String {
    tr(&format!("frames.tool.{}.place.{key}.hint", tool.key()))
}

/// The name of `place` on a `tool` board ("Not placed yet" for a place that is no region).
pub fn place_name(tool: ToolKey, place: &Place) -> String {
    match region_at(tool, place) {
        Some(region) => region_name(tool, region.key),
        None => tr("frames.board.tray"),
    }
}

/// One end of a grid's axis: `x_lo`, `x_hi` (columns, left to right), `y_hi`, `y_lo` (rows,
/// top to bottom).
pub fn axis(tool: ToolKey, end: &str) -> String {
    tr(&format!("frames.tool.{}.axis.{end}", tool.key()))
}

/// "1 piece" / "3 pieces".
pub fn piece_count(count: usize) -> String {
    crate::i18n::t_count("frames.board.pieces", count)
}
