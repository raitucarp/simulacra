//! A frame's pieces: listing them, finding the frame of a piece, moving and removing them,
//! and turning one into a to-do.

use super::super::AppState;
use super::missing;
use crate::domain::frames::{output_of, todo_line, PieceOutput, Place, Slot};
use crate::domain::{Post, PostId};
use crate::error::{AppError, Result};

/// One piece on a board.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Piece {
    pub id: PostId,
    pub place: Place,
    /// An existing post linked in (not written for the frame).
    pub linked: bool,
}

impl AppState {
    /// The pieces of `frame`: the written ones in store order, then the linked ones that
    /// still exist, in the order they were linked.
    pub fn frame_pieces(&self, frame: &PostId) -> Vec<Piece> {
        let Some((_, spec)) = self.frame(frame) else { return Vec::new() };
        let written = self.replies_for_post(frame).into_iter().filter_map(|reply| reply.extras.slot.as_ref().map(|slot| Piece { id: reply.id.clone(), place: slot.place.clone(), linked: false }));
        let linked = spec.links.iter().filter(|link| self.get_post(&link.post).is_some()).map(|link| Piece { id: link.post.clone(), place: link.place.clone(), linked: true });
        written.chain(linked).collect()
    }

    /// The frame `post` is a piece of, and where it sits: the frame it replies to with a
    /// slot, else the newest frame of its network linking it.
    pub fn frame_of_piece(&self, post: &Post) -> Option<(PostId, Place)> {
        if let (Some(slot), Some(parent)) = (&post.extras.slot, &post.reply_to_id) {
            if self.frame(parent).is_some() {
                return Some((parent.clone(), slot.place.clone()));
            }
        }
        let linking = self.posts.iter().filter(|frame| frame.network_id == post.network_id);
        linking.filter_map(|frame| Some((frame, frame.kind.frame()?.link(&post.id)?))).next().map(|(frame, link)| (frame.id.clone(), link.place.clone()))
    }

    /// Moves `piece` of `frame` to `place`.
    pub fn move_piece(&mut self, frame: &PostId, piece: &PostId, place: Place) -> Result<()> {
        if self.is_written_piece(frame, piece) {
            return self.set_slot(piece, Some(Slot::at(place)));
        }
        if self.frame(frame).is_some_and(|(_, spec)| spec.link(piece).is_some()) {
            return self.link_piece(frame, piece, place);
        }
        Err(missing(piece))
    }

    /// Takes `piece` off the board of `frame`: a written piece stays a plain reply, a linked
    /// post loses only its link. Either way its arrows and its spot on a map go with it.
    pub fn remove_piece(&mut self, frame: &PostId, piece: &PostId) -> Result<()> {
        let written = self.is_written_piece(frame, piece);
        self.change_frame(frame, |spec| {
            spec.forget_piece(piece);
            spec.forget_spot(piece);
            if !written {
                spec.links.retain(|link| &link.post != piece);
            }
        })?;
        if written { self.set_slot(piece, None) } else { Ok(()) }
    }

    fn is_written_piece(&self, frame: &PostId, piece: &PostId) -> bool {
        self.get_post(piece).is_some_and(|post| post.reply_to_id.as_ref() == Some(frame) && post.extras.slot.is_some())
    }

    /// Publishes `piece` of `frame` as a to-do of the current profile (due as its place says),
    /// quoting the piece; `Err` when the piece's place makes nothing.
    pub fn piece_to_todo(&mut self, frame: &PostId, piece: &PostId) -> Result<PostId> {
        let tool = self.frame(frame).map(|(_, spec)| spec.tool).ok_or_else(|| missing(frame))?;
        let found = self.frame_pieces(frame).into_iter().find(|found| &found.id == piece).ok_or_else(|| missing(piece))?;
        let Some(PieceOutput::Todo { due }) = output_of(tool, &found.place) else { return Err(AppError::EmptyContent) };
        let post = self.get_post(piece).ok_or_else(|| missing(piece))?;
        if post.is_locked() {
            return Err(AppError::PostLocked);
        }
        let line = todo_line(&post.content, due);
        let author = self.current_profile_or_err()?;
        let todo = Post::create_with_attachments(Self::new_post_id(), self.active_network_id.clone(), author.id, &line, None, None, None, Some(piece.clone()), None)?;
        let id = todo.id.clone();
        self.commit_post(todo)?;
        Ok(id)
    }
}
