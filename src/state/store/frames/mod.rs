//! Frames in the store. A frame is a post of the frame kind in the active network; a piece is
//! a reply to it holding a [`Slot`], or an existing post linked in through the frame's spec
//! (a link: the post is neither copied nor changed). Pieces stay off the timeline, collapsed
//! under their frame. Moving a piece changes its place; removing a written piece takes it off
//! the board (it stays a reply), removing a linked one drops the link. Everything persists
//! through the posts table: the spec in `kind_json`, the slot in `extras`. Each change of the
//! pieces keeps a version of the board ([`history`]).

mod history;
mod links;
mod listing;
mod pieces;
mod steps;
#[cfg(test)]
mod steps_tests;
mod table;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_table;
#[cfg(test)]
#[path = "tests/links.rs"]
mod tests_links;
#[cfg(test)]
#[path = "tests/listing.rs"]
mod tests_listing;
#[cfg(test)]
mod tests_tree;

pub use listing::FrameListing;

use super::{require_persona, AppState};
use crate::domain::frames::{FrameSpec, Place, Slot, ToolKey};
use crate::domain::post::PostKind;
use crate::domain::{Post, PostId};
use crate::error::{AppError, Result};

fn missing(id: &PostId) -> AppError {
    AppError::DatabaseError(format!("frame '{id}' not found"))
}

impl AppState {
    /// Starts a `tool` frame asking `question` (one sentence), about the post `about` if any
    /// (the frame quotes it). A locked post is never framed.
    pub fn start_frame(&mut self, tool: ToolKey, question: &str, about: Option<PostId>) -> Result<PostId> {
        if about.as_ref().and_then(|id| self.get_post(id)).is_some_and(Post::is_locked) {
            return Err(AppError::PostLocked); // X2: a sealed post is never sent to a tool
        }
        let author = self.current_profile_or_err()?;
        require_persona(&author)?;
        let id = Self::new_post_id();
        let mut post = Post::create_with_attachments(id.clone(), self.active_network_id.clone(), author.id, question, None, None, None, about.clone(), None)?;
        post.kind = PostKind::Frame(Box::new(FrameSpec::new(tool, about)));
        self.commit_post(post)?;
        Ok(id)
    }

    /// The frame post `id` and its spec.
    pub fn frame(&self, id: &PostId) -> Option<(&Post, &FrameSpec)> {
        self.get_post(id).and_then(|post| post.kind.frame().map(|spec| (post, spec)))
    }

    /// The active network's frames, newest first.
    pub fn frames(&self) -> impl Iterator<Item = &Post> {
        self.current_network_posts().filter(|post| post.kind.frame().is_some())
    }

    /// Writes `text` as the current profile's piece of `frame` at `place`.
    pub fn add_piece(&mut self, frame: &PostId, place: Place, text: &str) -> Result<PostId> {
        self.with_frame_version(frame, |state| state.write_piece(frame, place, text))
    }

    fn write_piece(&mut self, frame: &PostId, place: Place, text: &str) -> Result<PostId> {
        let (post, _) = self.frame(frame).ok_or_else(|| missing(frame))?;
        let network = post.network_id.clone();
        let author = self.current_profile_or_err()?;
        let mut reply = Post::create_reply(Self::new_post_id(), network, author.id, text, frame.clone(), None, None)?;
        reply.extras.slot = Some(Slot::at(place));
        let id = reply.id.clone();
        self.commit_post(reply)?;
        Ok(id)
    }

    /// Links the existing post `post` into `frame` at `place` (once; linking it again moves it).
    pub fn link_piece(&mut self, frame: &PostId, post: &PostId, place: Place) -> Result<()> {
        self.with_frame_version(frame, |state| state.put_link(frame, post, place))
    }

    fn put_link(&mut self, frame: &PostId, post: &PostId, place: Place) -> Result<()> {
        if frame == post || self.get_post(post).is_none() {
            return Err(AppError::DatabaseError(format!("post '{post}' cannot be linked")));
        }
        self.change_frame(frame, |spec| match spec.links.iter_mut().find(|link| &link.post == post) {
            Some(link) => link.place = place,
            None => spec.links.push(crate::domain::frames::FrameLink { post: post.clone(), place }),
        })?;
        self.index.listing_changed(); // a canvas previews how many pieces a frame holds
        Ok(())
    }

    /// Shows `mode` on the board of `frame` (First principles or its Five whys); each mode
    /// keeps its own pieces.
    pub fn set_frame_mode(&mut self, frame: &PostId, mode: &str) -> Result<()> {
        self.change_frame(frame, |spec| spec.set_setting(crate::domain::frames::MODE, &mode))
    }

    /// Changes the spec of `frame` with `change` and saves it in place (the piece changes
    /// wrap it in [`AppState::with_frame_version`], which keeps the board as it read).
    fn change_frame<T>(&mut self, frame: &PostId, change: impl FnOnce(&mut FrameSpec) -> T) -> Result<T> {
        let position = self.post_position(frame).ok_or_else(|| missing(frame))?;
        let PostKind::Frame(spec) = &mut self.posts[position].kind else { return Err(missing(frame)) };
        let out = change(spec);
        if let Some(db) = &self.db {
            db.save_post(&self.posts[position])?;
        }
        Ok(out)
    }

    /// Sets (or clears) the slot of the written piece `piece` and saves it.
    fn set_slot(&mut self, piece: &PostId, slot: Option<Slot>) -> Result<()> {
        let position = self.post_position(piece).ok_or_else(|| missing(piece))?;
        self.posts[position].extras.slot = slot;
        match &self.db {
            Some(db) => db.save_post(&self.posts[position]),
            None => Ok(()),
        }
    }
}
