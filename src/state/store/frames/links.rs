//! The links between a frame's pieces: drawing one, flipping its sign, naming its relation,
//! taking it away, keeping or dropping the link an agent suggested with its piece, and where
//! a piece sits on a concept map. All of it is saved in the frame's spec.

use super::super::AppState;
use super::missing;
use crate::domain::canvas::LinkKind;
use crate::domain::frames::{link_style, Slot, Spot};
use crate::domain::PostId;
use crate::error::{AppError, Result};

impl AppState {
    /// Whether `post` is a piece of `frame`.
    fn holds_piece(&self, frame: &PostId, post: &PostId) -> bool {
        self.frame_pieces(frame).iter().any(|piece| &piece.id == post)
    }

    /// Draws a link from `from` to `to` on `frame`, in its tool's style; `Ok(None)` when it is
    /// already drawn or joins a piece to itself.
    pub fn connect_pieces(&mut self, frame: &PostId, from: &PostId, to: &PostId) -> Result<Option<u32>> {
        let tool = self.frame(frame).map(|(_, spec)| spec.tool).ok_or_else(|| missing(frame))?;
        let style = link_style(tool).ok_or(AppError::EmptyContent)?;
        if !self.holds_piece(frame, from) || !self.holds_piece(frame, to) {
            return Err(missing(if self.holds_piece(frame, from) { to } else { from }));
        }
        self.change_frame(frame, |spec| spec.connect(from, to, style))
    }

    /// Flips the sign of link `id` of `frame`.
    pub fn flip_link(&mut self, frame: &PostId, id: u32) -> Result<()> {
        self.change_frame(frame, |spec| spec.flip_sign(id)).map(drop)
    }

    /// Names link `id` of `frame` by `kind` (with `label`, its words, for `Custom`).
    pub fn relabel_link(&mut self, frame: &PostId, id: u32, kind: LinkKind, label: &str) -> Result<()> {
        self.change_frame(frame, |spec| spec.relabel(id, kind, label)).map(drop)
    }

    /// Takes link `id` of `frame` away.
    pub fn unlink_pieces(&mut self, frame: &PostId, id: u32) -> Result<()> {
        self.change_frame(frame, |spec| spec.disconnect(id)).map(drop)
    }

    /// Draws the link suggested with `piece` (when its other end is still on the board) and
    /// clears the suggestion; `Ok(None)` when there was none or it was already drawn.
    pub fn keep_suggestion(&mut self, frame: &PostId, piece: &PostId) -> Result<Option<u32>> {
        let suggestion = self.get_post(piece).and_then(|post| post.extras.slot.as_ref()?.suggests.clone());
        let Some(suggestion) = suggestion else { return Ok(None) };
        let id = match self.holds_piece(frame, &suggestion.other) {
            true => self.change_frame(frame, |spec| spec.connect_as(suggestion.link(piece)))?,
            false => None,
        };
        self.drop_suggestion(piece)?;
        Ok(id)
    }

    /// Drops the link suggested with `piece`.
    pub fn drop_suggestion(&mut self, piece: &PostId) -> Result<()> {
        let place = self.get_post(piece).and_then(|post| post.extras.slot.as_ref()).map(|slot| slot.place.clone()).ok_or_else(|| missing(piece))?;
        self.set_slot(piece, Some(Slot::at(place)))
    }

    /// Puts `piece` of `frame` at `spot` of its concept map.
    pub fn place_on_map(&mut self, frame: &PostId, piece: &PostId, spot: Spot) -> Result<()> {
        if !self.holds_piece(frame, piece) {
            return Err(missing(piece));
        }
        self.change_frame(frame, |spec| spec.set_spot(piece, spot))
    }
}
