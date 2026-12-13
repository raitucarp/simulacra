//! How far each thread in the inspector was read (U-45): a thread opened for the first time
//! starts at its top, and one opened again (by Back, or a click) where it was left.

use crate::domain::PostId;
use gpui_kit::{Pixels, Point, ScrollHandle};

/// Most threads remembered; the one read longest ago goes first.
pub const MAX_THREADS: usize = 50;

/// The scroll of the threads read this session.
#[derive(Debug, Clone, Default)]
pub struct ThreadScroll {
    /// The thread the inspector showed when last drawn.
    shown: Option<PostId>,
    /// Where each thread was read to, the latest last.
    offsets: Vec<(PostId, Point<Pixels>)>,
}

impl ThreadScroll {
    /// Render hook: while `thread` stays, keeps where it is read to; when another opens, puts
    /// `scroll` where that one was left (its top when new).
    pub fn sync(&mut self, thread: Option<&PostId>, scroll: &ScrollHandle) {
        if self.shown.as_ref() == thread {
            if let Some(id) = thread {
                self.remember(id, scroll.offset());
            }
            return;
        }
        if let Some(id) = thread {
            scroll.set_offset(self.offset(id).unwrap_or_default());
        }
        self.shown = thread.cloned();
    }

    /// Where `thread` was read to.
    pub fn offset(&self, thread: &PostId) -> Option<Point<Pixels>> {
        self.offsets.iter().find(|(id, _)| id == thread).map(|(_, offset)| *offset)
    }

    fn remember(&mut self, thread: &PostId, offset: Point<Pixels>) {
        if self.offsets.last().is_some_and(|(id, at)| id == thread && *at == offset) {
            return;
        }
        self.offsets.retain(|(id, _)| id != thread);
        self.offsets.push((thread.clone(), offset));
        if self.offsets.len() > MAX_THREADS {
            self.offsets.remove(0);
        }
    }

    /// Forgets every thread (another network).
    pub fn clear(&mut self) {
        *self = Self::default();
    }
}
