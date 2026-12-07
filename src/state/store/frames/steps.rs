//! Frames whose places are steps taken in order: what each piece says, for an agent filling
//! the next step, and the reply a situation–behaviour–impact frame drafts from its steps.

use super::super::AppState;
use super::missing;
use crate::domain::frames::{draft_of, output_of, PieceOutput, Place};
use crate::domain::PostId;
use crate::error::{AppError, Result};

impl AppState {
    /// Every piece of `frame` that still exists, as its place and its text.
    pub fn frame_piece_texts(&self, frame: &PostId) -> Vec<(Place, String)> {
        self.frame_pieces(frame).into_iter().filter_map(|piece| Some((piece.place, self.get_post(&piece.id)?.content.clone()))).collect()
    }

    /// The reply `piece` of `frame` drafts (its place must draft one): the post it answers
    /// (the post the frame is about, else the frame) and the text, every step in order.
    pub fn piece_draft(&self, frame: &PostId, piece: &PostId) -> Result<(PostId, String)> {
        let (post, spec) = self.frame(frame).ok_or_else(|| missing(frame))?;
        let texts = self.frame_piece_texts(frame);
        let place = self.frame_pieces(frame).into_iter().find(|found| &found.id == piece).map(|found| found.place).ok_or_else(|| missing(piece))?;
        if output_of(spec.tool, &place) != Some(PieceOutput::Reply) {
            return Err(AppError::EmptyContent);
        }
        let text = draft_of(spec.tool, &texts).ok_or(AppError::EmptyContent)?;
        let about = spec.about.clone().filter(|about| self.get_post(about).is_some());
        Ok((about.unwrap_or_else(|| post.id.clone()), text))
    }
}
