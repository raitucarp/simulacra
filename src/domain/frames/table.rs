//! Tables (decision matrix, Zwicky box): pieces sit in cells, row 0 holding the column heads
//! and column 0 the row heads, so writing a head adds its row or column. The numbers and
//! picks a table keeps (weights, scores, the Zwicky picks) live in the frame's data and
//! change through a [`TableEdit`].

use super::place::Place;
use super::spec::FrameSpec;
use super::tool::ToolKey;
use crate::domain::PostId;
use std::collections::BTreeMap;

/// The settings a table keeps in the frame's data (names are persisted: never rename one).
pub const WEIGHTS: &str = "weights";
pub const SCORES: &str = "scores";
pub const PICKS: &str = "picks";

/// How far a table has grown: its last row and column with any piece.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TableSize {
    pub rows: u8,
    pub cols: u8,
}

impl TableSize {
    /// The size the cells among `places` reach.
    pub fn of<'a>(places: impl IntoIterator<Item = &'a Place>) -> Self {
        places.into_iter().fold(Self::default(), |size, place| match place {
            Place::Cell { row, col } => Self { rows: size.rows.max(*row), cols: size.cols.max(*col) },
            _ => size,
        })
    }

    /// The first row under the last one (where a new row head goes); saturates.
    pub fn next_row(self) -> u8 {
        self.rows.saturating_add(1)
    }

    /// The first column after the last one; saturates.
    pub fn next_col(self) -> u8 {
        self.cols.saturating_add(1)
    }
}

/// The next free row of column `col` among `places` (values stack under their head).
pub fn next_row_in(col: u8, places: &[Place]) -> u8 {
    places.iter().filter_map(|place| match place {
        Place::Cell { row, col: at } if *at == col && *row > 0 => Some(*row),
        _ => None,
    }).max().unwrap_or(0).saturating_add(1)
}

/// The scores key of a cell (`"row,col"`).
pub fn cell_key(row: u8, col: u8) -> String {
    format!("{row},{col}")
}

/// One change of a table's numbers or picks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TableEdit {
    /// How much criterion `col` matters (1–5).
    Weight { col: u8, weight: u8 },
    /// The score of a cell (1–5), or back to what its first piece says.
    Score { row: u8, col: u8, score: Option<u8> },
    /// The value picked in column `col` of a Zwicky box, or none.
    Pick { col: u8, piece: Option<PostId> },
}

impl TableEdit {
    /// Applies the edit to `spec`'s data, clamping numbers to 1–5.
    pub fn apply(&self, spec: &mut FrameSpec) {
        match self {
            Self::Weight { col, weight } => update(spec, WEIGHTS, |map: &mut BTreeMap<u8, u8>| {
                map.insert(*col, (*weight).clamp(1, super::matrix::TOP));
            }),
            Self::Score { row, col, score } => update(spec, SCORES, |map: &mut BTreeMap<String, u8>| match score {
                Some(score) => {
                    map.insert(cell_key(*row, *col), (*score).clamp(1, super::matrix::TOP));
                }
                None => {
                    map.remove(&cell_key(*row, *col));
                }
            }),
            Self::Pick { col, piece } => update(spec, PICKS, |map: &mut BTreeMap<u8, PostId>| match piece {
                Some(piece) => {
                    map.insert(*col, piece.clone());
                }
                None => {
                    map.remove(col);
                }
            }),
        }
    }
}

fn update<T: Default + serde::Serialize + serde::de::DeserializeOwned>(spec: &mut FrameSpec, name: &str, change: impl FnOnce(&mut T)) {
    let mut value: T = spec.setting(name).unwrap_or_default();
    change(&mut value);
    spec.set_setting(name, &value);
}

/// The places "Ask agents to fill in" asks for on a `tool` board whose pieces sit at
/// `filled`: every fixed place, except on tables, where it is each empty score of the
/// matrix (or the next value under each Zwicky part), then one new row and one new column.
pub fn places_to_fill(tool: ToolKey, filled: &[Place]) -> Vec<Place> {
    let size = TableSize::of(filled);
    let has = |row: u8, col: u8| filled.contains(&Place::Cell { row, col });
    let heads = |col: bool| (1..=if col { size.cols } else { size.rows }).filter(move |at| if col { has(0, *at) } else { has(*at, 0) });
    match tool {
        ToolKey::DecisionMatrix => {
            let cells = heads(false).flat_map(|row| heads(true).filter(move |col| !has(row, *col)).map(move |col| Place::Cell { row, col }));
            cells.chain([Place::Cell { row: size.next_row(), col: 0 }, Place::Cell { row: 0, col: size.next_col() }]).collect()
        }
        ToolKey::ZwickyBox => heads(true).map(|col| Place::Cell { row: next_row_in(col, filled), col }).chain([Place::Cell { row: 0, col: size.next_col() }]).collect(),
        _ => super::regions(tool).iter().map(|region| region.place.clone()).collect(),
    }
}
