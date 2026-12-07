//! The fixed places of each ready tool's board. Shapes whose places grow with the pieces
//! (tree branches, table cells, loop nodes) list only their fixed ones here (or none). A
//! table lists one region per kind of cell (the first of each), and [`region_at`] reads any
//! cell as its kind.
//!
//! To add a tool's places: write a `static` list below and return it from [`regions`].

use super::place::{Place, Quadrant, Region};
use super::tool::{Shape, ToolKey};

/// Eisenhower: urgent on the left, important on top.
static EISENHOWER: [Region; 4] = [
    Region::new(Place::Quadrant(Quadrant::TopLeft), "do"),
    Region::new(Place::Quadrant(Quadrant::TopRight), "schedule"),
    Region::new(Place::Quadrant(Quadrant::BottomLeft), "delegate"),
    Region::new(Place::Quadrant(Quadrant::BottomRight), "drop"),
];

/// The fixed places of `tool`'s board, in reading order (none for a tool not built yet).
pub fn regions(tool: ToolKey) -> &'static [Region] {
    match tool {
        ToolKey::Eisenhower => &EISENHOWER,
        ToolKey::SixHats => &super::views_tools::SIX_HATS_PLACES,
        ToolKey::DecisionMatrix => &super::views_tools::DECISION_MATRIX_PLACES,
        ToolKey::ZwickyBox => &super::views_tools::ZWICKY_BOX_PLACES,
        _ => &[],
    }
}

/// The region of `tool` at `place`, if it is one of its fixed places; on a table, any cell
/// reads as the region of its kind (a row head, a column head, an inner cell).
pub fn region_at(tool: ToolKey, place: &Place) -> Option<&'static Region> {
    let place = match (tool.shape(), place) {
        (Shape::Table, Place::Cell { row, col }) => Place::Cell { row: (*row).min(1), col: (*col).min(1) },
        _ => place.clone(),
    };
    regions(tool).iter().find(|region| region.place == place)
}

/// The places a piece of `tool` may be moved to, in reading order (none on a table, whose
/// cells are placed by where they are written).
pub fn move_targets(tool: ToolKey) -> impl Iterator<Item = &'static Region> {
    let movable = tool.shape() != Shape::Table;
    regions(tool).iter().filter(move |_| movable)
}
