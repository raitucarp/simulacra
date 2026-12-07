//! The pictures of Frames: each tool's card, and the picture of each place of a board (a
//! quadrant, a hat, a Cynefin domain), with the empty-slot picture where a place has none.

use crate::domain::frames::{region_at, Place, ToolKey};
use crate::theme::ThemeTokens;
use crate::ui::illustration::{FrameArt, FramePartArt, Illustration};
use gpui_kit::Pixels;

/// The card picture of `tool`.
pub fn tool_art(tool: ToolKey) -> FrameArt {
    FrameArt::of_tool(tool.key()).unwrap_or(FrameArt::Eisenhower)
}

/// The picture of `place` on a `tool` board: `<tool>_<region>` (the Eisenhower quadrants,
/// the hard-choice and impact–effort quadrants, the Cynefin domains, the fishbone bones, the
/// steps of the step-flow tools), `hat_<region>` for the six hats, one picture for every why
/// of five whys, else none.
pub fn region_art(tool: ToolKey, place: &Place) -> Option<FramePartArt> {
    let region = region_at(tool, place)?;
    match tool {
        ToolKey::SixHats => FramePartArt::from_key(&format!("hat_{}", region.key)),
        ToolKey::FirstPrinciples if region.key.starts_with("why_") => Some(FramePartArt::FirstPrinciplesWhy), // the five whys share one
        _ => FramePartArt::from_key(&format!("{}_{}", tool.key(), region.key)),
    }
}

/// A tool card picture `width` wide.
pub fn tool_picture(tool: ToolKey, width: Pixels) -> Illustration {
    Illustration::asset(tool_art(tool).path(), FrameArt::KIND).width(width)
}

/// A place picture `width` wide (the empty-slot picture when the place has none).
pub fn place_picture(tool: ToolKey, place: &Place, width: Pixels) -> Illustration {
    let art = region_art(tool, place).unwrap_or(FramePartArt::SlotEmpty);
    Illustration::asset(art.path(), FramePartArt::KIND).width(width)
}

/// The empty-slot picture of a slot with no piece yet.
pub fn empty_slot_picture(theme: &ThemeTokens) -> Illustration {
    Illustration::asset(FramePartArt::SlotEmpty.path(), FramePartArt::KIND).width(theme.frame_slot_art_width)
}
