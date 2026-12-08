//! A frame board's history: what its versions follow is its question, then its pieces in
//! board order (under the name of each place, as its tool lists them). Adding,
//! linking, moving or taking off a piece keeps the board as it read before as a version, so
//! the Versions place shows how the board grew; a change that leaves the text alone (a link
//! between pieces, a weight, a mode) keeps none.

use super::super::version_stream::{opening_words, snapshot_version};
use super::super::AppState;
use super::missing;
use super::super::alchemy::board_order;
use crate::domain::frames::region_at;
use crate::domain::{Post, PostId};
use crate::error::Result;
use jiff::Timestamp;
use rust_i18n::t;

/// A sealed piece's words never show; this stands for them.
const SEALED: &str = "\u{2026}";

impl AppState {
    /// The frame `frame` as text: its question, then a line per piece in board order.
    pub fn frame_text(&self, frame: &Post) -> String {
        let Some(spec) = frame.kind.frame() else { return frame.content.clone() };
        let tool = spec.tool;
        let mut pieces = self.frame_pieces(&frame.id);
        pieces.sort_by_key(|piece| board_order(tool, &piece.place));
        let (mut text, mut last) = (frame.content.clone(), None);
        for piece in pieces {
            let Some(post) = self.get_post(&piece.id) else { continue };
            let region = region_at(tool, &piece.place);
            if last == Some(region) {
                text.push('\n');
            } else {
                text.push_str("\n\n");
                if let Some(region) = region {
                    let key = format!("frames.tool.{}.place.{}.name", tool.key(), region.key);
                    text.push_str(&format!("{}\n", t!(&key)));
                }
            }
            text.push_str(&format!("- {}", if post.is_locked() { SEALED.to_string() } else { opening_words(&post.content) }));
            last = Some(region);
        }
        text
    }

    /// Runs `change` on the board of `frame`, then keeps the board as it read before as a
    /// version when its text changed.
    pub(super) fn with_frame_version<T>(&mut self, frame: &PostId, change: impl FnOnce(&mut Self) -> Result<T>) -> Result<T> {
        let before = self.get_post(frame).map(|post| self.frame_text(post));
        let out = change(self)?;
        if let Some(before) = before {
            self.keep_frame_version(frame, &before, Timestamp::now())?;
        }
        Ok(out)
    }

    /// Keeps `before` as a version of `frame` when the board reads differently now.
    fn keep_frame_version(&mut self, frame: &PostId, before: &str, now: Timestamp) -> Result<()> {
        let position = self.post_position(frame).ok_or_else(|| missing(frame))?;
        let after = self.frame_text(&self.posts[position]);
        let mut post = self.posts[position].clone();
        let Some(kept) = snapshot_version(&mut post, before, &after, &self.post_revisions(frame), now) else { return Ok(()) };
        if let Some(db) = &self.db {
            db.commit_post_version(post.clone(), kept, None)?;
        }
        self.posts[position] = post;
        self.index.listing_changed(); // the Versions stream lists it
        Ok(())
    }
}
