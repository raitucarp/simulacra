//! A table board's numbers and picks: changing a weight, a score or a Zwicky pick (kept in the
//! frame's spec, no new version), and publishing the combination picked on a Zwicky box as a
//! post of its own, quoting the frame.

use super::super::AppState;
use super::missing;
use crate::domain::frames::{combination, combination_text, Place, TableEdit};
use crate::domain::{Post, PostId};
use crate::error::{AppError, Result};

impl AppState {
    /// Changes the numbers or picks of the table `frame` with `edit`, and saves it.
    pub fn edit_table(&mut self, frame: &PostId, edit: &TableEdit) -> Result<()> {
        self.change_frame(frame, |spec| edit.apply(spec))
    }

    /// The text of the combination picked on `frame`, if one value is picked anywhere.
    pub fn frame_combination(&self, frame: &PostId) -> Option<String> {
        let (_, spec) = self.frame(frame)?;
        let pieces = self.frame_pieces(frame);
        let posts: Vec<(&PostId, &Place, &str)> = pieces.iter().filter_map(|piece| Some((&piece.id, &piece.place, self.get_post(&piece.id)?.content.as_str()))).collect();
        combination_text(&combination(spec, &posts))
    }

    /// Publishes the combination picked on `frame` as a new post of the current profile,
    /// quoting the frame; `Err` when nothing is picked.
    pub fn save_combination(&mut self, frame: &PostId) -> Result<PostId> {
        let text = self.frame_combination(frame).ok_or(AppError::EmptyContent)?;
        if self.frame(frame).ok_or_else(|| missing(frame))?.0.is_locked() {
            return Err(AppError::PostLocked);
        }
        let author = self.current_profile_or_err()?;
        let post = Post::create_with_attachments(Self::new_post_id(), self.active_network_id.clone(), author.id, &text, None, None, None, Some(frame.clone()), None)?;
        let id = post.id.clone();
        self.commit_post(post)?;
        Ok(id)
    }
}
