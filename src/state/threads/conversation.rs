//! Conversation view of a selected post: its ancestor chain, the post, and its whole reply tree
//! (U-48: every depth is fetched and counted; the limits only decide how much is shown).

use crate::domain::{Post, PostId};
use crate::state::AppState;
use std::cmp::Reverse;
use std::collections::HashSet;

/// How many replies a conversation shows before "show more".
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReplyLimits {
    /// Direct replies of the focused post.
    pub direct: usize,
    /// Replies shown under each direct reply, at any depth, in reading order.
    pub nested: usize,
    /// Reply rows shown in all (the window a long thread pages through).
    pub rows: usize,
}

impl ReplyLimits {
    /// Shows every reply at every depth.
    pub const UNLIMITED: Self = Self { direct: usize::MAX, nested: usize::MAX, rows: usize::MAX };
}

/// One reply in reading order: depth first, each level oldest first.
#[derive(Debug, Clone, PartialEq)]
pub struct ReplyRow<'a> {
    pub post: &'a Post,
    /// 1 for a direct reply of the focused post, 2 for a reply to one, and so on.
    pub depth: usize,
    /// The post it answers.
    pub parent: &'a Post,
}

/// Ancestors (root first) → focused post → its replies in reading order.
#[derive(Debug, Clone, PartialEq)]
pub struct Conversation<'a> {
    pub ancestors: Vec<&'a Post>,
    /// Whether the chain above starts with a reply to a post no longer here (deleted or trashed).
    pub parent_missing: bool,
    pub focused: &'a Post,
    pub rows: Vec<ReplyRow<'a>>,
    /// Number of direct replies, shown or not.
    pub direct_total: usize,
    /// Replies at every depth, shown or not.
    pub total: usize,
    /// Replies at every depth left out by the limits.
    pub hidden: usize,
}

impl<'a> Conversation<'a> {
    /// Every reply shown, in reading order.
    pub fn replies(&self) -> impl Iterator<Item = &'a Post> + '_ {
        self.rows.iter().map(|row| row.post)
    }
}

/// Builds the conversation around `focused`, capping replies to `limits`.
pub fn build_conversation<'a>(state: &'a AppState, focused: &'a Post, limits: ReplyLimits) -> Conversation<'a> {
    let direct = chronological_replies(state, &focused.id);
    let direct_total = direct.len();
    let mut walk = Walk { state, rows: Vec::new(), seen: HashSet::from([&focused.id]), budget: limits.rows };
    for reply in direct.into_iter().take(limits.direct) {
        if walk.push(reply, focused, 1) {
            walk.descend(reply, limits.nested);
        }
    }
    let total = count_replies(state, focused);
    let (ancestors, parent_missing) = ancestors(state, focused);
    Conversation { ancestors, parent_missing, focused, hidden: total.saturating_sub(walk.rows.len()), rows: walk.rows, direct_total, total }
}

/// The rows gathered so far, the posts already placed (a cycle stops there) and the rows left.
struct Walk<'a> {
    state: &'a AppState,
    rows: Vec<ReplyRow<'a>>,
    seen: HashSet<&'a PostId>,
    budget: usize,
}

impl<'a> Walk<'a> {
    /// Places `post` unless the window is full or it was placed already.
    fn push(&mut self, post: &'a Post, parent: &'a Post, depth: usize) -> bool {
        if self.budget == 0 || !self.seen.insert(&post.id) {
            return false;
        }
        self.budget -= 1;
        self.rows.push(ReplyRow { post, depth, parent });
        true
    }

    /// Up to `quota` replies under `branch`, depth first (a stack, so a long chain cannot overflow).
    fn descend(&mut self, branch: &'a Post, quota: usize) {
        let mut left = quota;
        let mut stack = self.children(branch, 2);
        while let Some((post, parent, depth)) = stack.pop() {
            if left == 0 || self.budget == 0 {
                return;
            }
            if self.push(post, parent, depth) {
                left -= 1;
                stack.extend(self.children(post, depth + 1));
            }
        }
    }

    /// The replies of `parent`, newest first, so the stack pops the oldest first.
    fn children(&self, parent: &'a Post, depth: usize) -> Vec<(&'a Post, &'a Post, usize)> {
        chronological_replies(self.state, &parent.id).into_iter().rev().map(|post| (post, parent, depth)).collect()
    }
}

/// Every reply under `root`, at any depth (each post counted once).
fn count_replies(state: &AppState, root: &Post) -> usize {
    let mut seen: HashSet<&PostId> = HashSet::from([&root.id]);
    let mut stack = vec![root];
    while let Some(post) = stack.pop() {
        stack.extend(state.replies_for_post(&post.id).into_iter().filter(|reply| seen.insert(&reply.id)));
    }
    seen.len() - 1
}

/// The reply chain above `focused`, root first (stops at missing parents and cycles), and
/// whether it stopped at a parent that is no longer here.
fn ancestors<'a>(state: &'a AppState, focused: &'a Post) -> (Vec<&'a Post>, bool) {
    let mut seen: HashSet<&PostId> = HashSet::from([&focused.id]);
    let mut chain: Vec<&'a Post> = Vec::new();
    let mut missing = false;
    let mut parent_id = focused.reply_to_id.as_ref();
    while let Some(id) = parent_id {
        let Some(parent) = state.get_post(id) else { missing = true; break };
        if !seen.insert(&parent.id) {
            break;
        }
        chain.push(parent);
        parent_id = parent.reply_to_id.as_ref();
    }
    chain.reverse();
    (chain, missing)
}

/// Direct replies of `id`, oldest first (ties: earlier insertion first).
fn chronological_replies<'a>(state: &'a AppState, id: &PostId) -> Vec<&'a Post> {
    let mut replies = state.replies_for_post(id);
    replies.sort_by_key(|post| {
        let store_idx = state.post_position(&post.id).unwrap_or_default();
        (post.created_at, Reverse(store_idx))
    });
    replies
}
