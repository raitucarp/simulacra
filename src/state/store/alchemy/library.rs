//! A snapshot of the active network's readable posts for the bench: their text, author,
//! thread and tags, plus the collections the shell files posts in and each frame's pieces.
//! The editor runs graphs over it off the store, so taking it is the only time the bench
//! reads the state.

use super::super::AppState;
use super::FramePieces;
use crate::domain::alchemy::Library;
use crate::domain::post::HASHTAG_SIGIL;
use crate::domain::{Post, PostId};
use std::collections::HashMap;

/// One readable post.
#[derive(Debug, Clone)]
struct Entry {
    id: PostId,
    author_id: String,
    author: String,
    text: String,
    reply_to: Option<PostId>,
}

/// The posts and collections a graph can read.
#[derive(Debug, Clone, Default)]
pub struct AlchemyLibrary {
    /// Newest first, as the store keeps them.
    entries: Vec<Entry>,
    index: HashMap<PostId, usize>,
    collections: HashMap<String, Vec<PostId>>,
    frames: HashMap<PostId, FramePieces>,
}

impl AppState {
    /// The bench's view of the active network: every unlocked post that is not itself a tool
    /// (a rule or a graph), with `collections` (id → filed posts) from the shell and `frames`
    /// (frame → its pieces, from [`AppState::alchemy_frames`]).
    pub fn alchemy_library(&self, collections: HashMap<String, Vec<PostId>>, frames: HashMap<PostId, FramePieces>) -> AlchemyLibrary {
        let readable = |post: &&Post| !post.is_locked() && post.kind.rule().is_none() && post.kind.alchemy().is_none();
        let entries: Vec<Entry> = self
            .current_network_posts()
            .filter(readable)
            .map(|post| {
                let author = self.author_of(post);
                Entry { id: post.id.clone(), author_id: author.id.to_string(), author: author.name.clone(), text: post.content.clone(), reply_to: post.reply_to_id.clone() }
            })
            .collect();
        let index = entries.iter().enumerate().map(|(at, entry)| (entry.id.clone(), at)).collect();
        AlchemyLibrary { entries, index, collections, frames }
    }
}

impl AlchemyLibrary {
    fn entry(&self, id: &PostId) -> Option<&Entry> {
        self.index.get(id).and_then(|at| self.entries.get(*at))
    }

    /// The thread's root: `id`, or the post it replies to, up to the top.
    fn root_of(&self, id: &PostId) -> Option<PostId> {
        let mut at = self.entry(id)?;
        while let Some(parent) = at.reply_to.as_ref().and_then(|parent| self.entry(parent)) {
            at = parent;
        }
        Some(at.id.clone())
    }

    fn ids(&self, keep: impl Fn(&Entry) -> bool) -> Vec<PostId> {
        self.entries.iter().rev().filter(|entry| keep(entry)).map(|entry| entry.id.clone()).collect()
    }

    /// Up to `limit` posts whose text holds `query`, newest first, with their text.
    pub fn find(&self, query: &str, limit: usize) -> Vec<(PostId, String)> {
        let query = query.trim().to_lowercase();
        self.entries.iter().filter(|entry| entry.text.to_lowercase().contains(&query)).take(limit).map(|entry| (entry.id.clone(), entry.text.clone())).collect()
    }

    /// How many posts the snapshot holds.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

impl Library for AlchemyLibrary {
    fn post_text(&self, id: &PostId) -> Option<String> {
        self.entry(id).map(|entry| entry.text.clone())
    }

    fn speaker(&self, id: &PostId) -> Option<String> {
        self.entry(id).map(|entry| entry.author.clone())
    }

    /// The thread, root first, each post followed by its replies (oldest first).
    fn thread(&self, root: &PostId) -> Vec<PostId> {
        let Some(root) = self.root_of(root) else { return Vec::new() };
        let (mut out, mut stack) = (Vec::new(), vec![root]);
        while let Some(id) = stack.pop() {
            let replies = self.ids(|entry| entry.reply_to.as_ref() == Some(&id));
            out.push(id);
            stack.extend(replies.into_iter().rev());
        }
        out
    }

    fn collection(&self, id: &str) -> Vec<PostId> {
        self.collections.get(id).map(|ids| ids.iter().filter(|id| self.index.contains_key(*id)).cloned().collect()).unwrap_or_default()
    }

    fn frame(&self, id: &PostId) -> Vec<PostId> {
        self.frames.get(id).map(|pieces| pieces.iter().map(|(piece, _)| piece).filter(|piece| self.index.contains_key(*piece)).cloned().collect()).unwrap_or_default()
    }

    fn piece_place(&self, frame: &PostId, piece: &PostId) -> Option<String> {
        self.frames.get(frame)?.iter().find(|(id, _)| id == piece)?.1.clone()
    }

    fn search(&self, query: &str) -> Vec<PostId> {
        let query = query.to_lowercase();
        self.ids(|entry| entry.text.to_lowercase().contains(&query))
    }

    fn tagged(&self, tag: &str) -> Vec<PostId> {
        let tag = format!("{HASHTAG_SIGIL}{}", tag.to_lowercase());
        self.ids(|entry| entry.text.to_lowercase().split(|c: char| c.is_whitespace() || ",.;:!?".contains(c)).any(|word| word == tag))
    }

    fn by_agent(&self, profile: &str) -> Vec<PostId> {
        self.ids(|entry| entry.author_id == profile)
    }

    fn corpus(&self) -> Vec<PostId> {
        self.ids(|_| true)
    }
}
