//! The fixed places of each ready tool's board. Shapes whose places grow with the pieces
//! (tree branches, table cells, loop nodes) list only their fixed ones here (or none). A
//! table lists one region per kind of cell (the first of each), and [`region_at`] reads any
//! cell as its kind.
//!
//! To add a tool's places: write a `static` list below and return it from [`regions`].

use super::place::{Place, Quadrant, Region};
use super::grid_tools;
use super::levels::places as levels;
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
        ToolKey::ConnectionCircles | ToolKey::BalancingLoop | ToolKey::ReinforcingLoop | ToolKey::ConceptMap => super::system_tools::regions(tool),
        ToolKey::ImpactEffort => &grid_tools::IMPACT_EFFORT,
        ToolKey::HardChoice => &grid_tools::HARD_CHOICE,
        ToolKey::SpeedOrQuality => &grid_tools::SPEED_OR_QUALITY,
        ToolKey::Cynefin => &grid_tools::CYNEFIN,
        ToolKey::LadderOfInference => &levels::LADDER_OF_INFERENCE,
        ToolKey::AbstractionLadder => &levels::ABSTRACTION_LADDER,
        ToolKey::Iceberg => &levels::ICEBERG,
        ToolKey::MintoPyramid => &levels::MINTO_PYRAMID,
        ToolKey::SecondOrder => &levels::SECOND_ORDER,
        ToolKey::ProductiveThinking | ToolKey::Inversion | ToolKey::Sbi | ToolKey::OodaLoop | ToolKey::ConflictResolution => super::steps::regions(tool),
        _ => super::tree::regions::tree_regions(tool),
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
