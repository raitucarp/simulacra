//! Publishing to the feed, pure: a debate becomes one thread (the motion by the user's
//! persona, then one post per turn by its speaker, a long turn continuing in follow-up posts
//! by the same speaker), and an experiment becomes a summary post. Each post replies to the
//! one before, so the thread reads as one continuous line.

use crate::domain::post::MadeWithAi;
use crate::domain::{split_into_thread, NetworkId, Post, PostId, ProfileId};
use crate::error::Result;
use jiff::Timestamp;

/// Milliseconds between consecutive posts of the thread, so reading order survives sorting.
pub const THREAD_SPACING_MS: i64 = 1;

/// One authored text of the thread, before splitting to the post limit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThreadPart {
    pub author: ProfileId,
    pub text: String,
    /// What AI had a hand in it (U-15: a verdict, a compiled summary), kept on each of its posts.
    pub made: Option<MadeWithAi>,
}

/// The parts split to `limit` characters per post, blank ones dropped.
pub fn split_parts(parts: &[ThreadPart], limit: usize) -> Vec<ThreadPart> {
    parts
        .iter()
        .flat_map(|part| split_into_thread(&part.text, limit).into_iter().map(|text| ThreadPart { author: part.author.clone(), text, made: part.made.clone() }))
        .collect()
}

/// The posts of `parts` (already split) in reading order: each replies to the one before,
/// reply counters set, the first created at `start`.
pub fn build_thread(parts: &[ThreadPart], network: &NetworkId, start: Timestamp, mut next_id: impl FnMut() -> PostId) -> Result<Vec<Post>> {
    let mut posts: Vec<Post> = Vec::with_capacity(parts.len());
    for part in parts {
        let parent = posts.last().map(|post| post.id.clone());
        let mut post = Post::create_with_attachments(next_id(), network.clone(), part.author.clone(), &part.text, None, None, parent, None, None)?;
        post.extras.made = part.made.clone().map(Box::new);
        post.created_at = start + jiff::SignedDuration::from_millis(posts.len() as i64 * THREAD_SPACING_MS);
        if let Some(previous) = posts.last_mut() {
            previous.replies_count = 1;
        }
        posts.push(post);
    }
    Ok(posts)
}

/// The parts of `debate`'s thread: `root` (the motion), every turn by its speaker, then
/// `closing` (the verdict, marked as AI).
pub fn debate_parts(debate: &super::debate::Debate, root: ThreadPart, closing: Option<ThreadPart>) -> Vec<ThreadPart> {
    let turns = debate.turns.iter().map(|turn| ThreadPart { author: turn.slot.speaker.clone(), text: turn.text.clone(), made: None });
    std::iter::once(root).chain(turns).chain(closing).collect()
}
