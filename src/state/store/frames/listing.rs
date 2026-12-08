//! The Frames screen's list: every frame of the active network with its tool, its question,
//! how many pieces it holds and when it last changed (the frame or its newest written piece),
//! the latest change first.

use super::super::AppState;
use crate::domain::frames::ToolKey;
use crate::domain::rules::title_of;
use crate::domain::PostId;
use jiff::Timestamp;

/// One frame as the Frames screen lists it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FrameListing {
    pub id: PostId,
    pub tool: ToolKey,
    /// The first line of the frame: its question.
    pub question: String,
    pub pieces: usize,
    /// When the frame was started or a piece was last written on it.
    pub changed: Timestamp,
}

impl AppState {
    /// The active network's frames, the one changed last first.
    pub fn frame_listings(&self) -> Vec<FrameListing> {
        let mut rows: Vec<FrameListing> = self
            .frames()
            .filter_map(|post| {
                let tool = post.kind.frame()?.tool;
                let pieces = self.frame_pieces(&post.id);
                let written = pieces.iter().filter(|piece| !piece.linked).filter_map(|piece| self.get_post(&piece.id)).map(|piece| piece.created_at);
                let changed = written.fold(post.created_at, Timestamp::max);
                Some(FrameListing { id: post.id.clone(), tool, question: title_of(&post.content), pieces: pieces.len(), changed })
            })
            .collect();
        rows.sort_by(|a, b| b.changed.cmp(&a.changed).then_with(|| a.id.as_str().cmp(b.id.as_str())));
        rows
    }
}
