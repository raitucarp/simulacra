//! The frames a graph can read: each frame of the active network with its let named = pieces.into_iter().map(|piece| (name(tool, &piece.place), piece)).map(|(place, piece)| (piece.id, place)).collect();s in the order
//! its board lists its places, each with its place's name (the shell names them, in the
//! user's language).

use super::super::AppState;
use crate::domain::frames::{region_at, regions, Place, ToolKey};
use crate::domain::PostId;
use std::collections::HashMap;

/// A frame's pieces in board order, each with the name of its place (if it has one).
pub type FramePieces = Vec<(PostId, Option<String>)>;

/// Where `place` comes on `tool`'s board: its region's position, then (on a table) its row and
/// column; a place that is no region (the tray, a branch, a map node) comes last.
fn board_order(tool: ToolKey, place: &Place) -> (usize, u8, u8) {
    let region = region_at(tool, place).and_then(|found| regions(tool).iter().position(|region| region == found)).unwrap_or(usize::MAX);
    match place {
        Place::Cell { row, col } => (region, *row, *col),
        _ => (region, 0, 0),
    }
}

impl AppState {
    /// Every frame of the network with its pieces in board order (pieces of one place keep the
    /// order the board shows them in), each named by `name`.
    pub fn alchemy_frames(&self, name: impl Fn(ToolKey, &Place) -> Option<String>) -> HashMap<PostId, FramePieces> {
        let frames = self.frames().filter_map(|post| Some((post.id.clone(), post.kind.frame()?.tool)));
        frames
            .map(|(id, tool)| {
                let mut pieces = self.frame_pieces(&id);
                pieces.sort_by_key(|piece| board_order(tool, &piece.place));
                let named = pieces.into_iter().map(|piece| {
                    let place = name(tool, &piece.place);
                    (piece.id, place)
                });
                (id, named.collect())
            })
            .collect()
    }
}
