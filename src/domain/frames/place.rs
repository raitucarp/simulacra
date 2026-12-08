//! Where a piece sits on its frame's board. A written piece keeps its [`Slot`] in its extras;
//! a linked post keeps its place in the frame's [`FrameLink`](super::FrameLink). Variant and
//! field names are persisted: never rename one. A place this version cannot read loads as
//! [`Place::Unplaced`], so the piece stays on the board, in the tray.

use crate::domain::PostId;
use serde::{Deserialize, Serialize};

/// A quadrant of a two-by-two grid (and the centre some grids add, as Cynefin's confusion).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Quadrant {
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
    Centre,
}

impl Quadrant {
    pub const CORNERS: [Self; 4] = [Self::TopLeft, Self::TopRight, Self::BottomLeft, Self::BottomRight];
}

/// Where a piece sits.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Place {
    /// Grid2x2: one quadrant.
    Quadrant(Quadrant),
    /// Levels: a rung or level, counted from the first the tool lists.
    Rung(u8),
    /// Perspectives: one lane (a hat, a side).
    Lane(u8),
    /// Steps: one step, in order.
    Step(u8),
    /// Tree: under the root (`None`) or under another piece.
    Branch { parent: Option<PostId> },
    /// Table: one cell (row 0 holds the column heads, column 0 the row heads).
    Cell { row: u8, col: u8 },
    /// LoopMap: a node (its links live in the frame's data).
    Node,
    /// On the board but in no slot yet (also every place this version cannot read).
    #[default]
    Unplaced,
}

/// The place a written piece holds (stored in the post's extras), and on a map-shaped board
/// the link its agent suggested, until it is kept or dropped.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Slot {
    #[serde(deserialize_with = "lenient_place")]
    pub place: Place,
    #[serde(skip_serializing_if = "Option::is_none", deserialize_with = "lenient_suggestion")]
    pub suggests: Option<super::suggest::LinkSuggestion>,
}

impl Slot {
    pub fn at(place: Place) -> Self {
        Self { place, suggests: None }
    }
}

/// A suggestion, or none when it does not read.
fn lenient_suggestion<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<Option<super::suggest::LinkSuggestion>, D::Error> {
    Ok(serde_json::from_value(serde_json::Value::deserialize(deserializer)?).ok())
}

/// A fixed place of a tool's board: where it sits and the key of its words (locale
/// `frames.tool.<tool>.place.<key>.name` / `.hint`) and of its picture.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Region {
    pub place: Place,
    pub key: &'static str,
}

impl Region {
    pub const fn new(place: Place, key: &'static str) -> Self {
        Self { place, key }
    }
}

/// A place, or [`Place::Unplaced`] when it does not read (written by a newer version).
pub(super) fn lenient_place<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<Place, D::Error> {
    let value = serde_json::Value::deserialize(deserializer)?;
    Ok(serde_json::from_value(value).unwrap_or_default())
}
