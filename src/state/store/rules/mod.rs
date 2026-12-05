//! Rules in the store (if-then posts). Rule posts are kept here, off the timeline (so out of
//! the feed, the post index, Insights and the agents' context), with every run. Store
//! methods note what happens to posts; the shell takes the notes one by one, asks which
//! rules they set off and runs them; the heartbeat runs timed rules.
//!
//! - [`emit`]: the notes; [`facts`]: what conditions see; [`run`]: carrying a rule out;
//! - [`timed`]: rules that wait or keep time; [`settle`]: running what is due; [`undo`]: taking a run back;
//! - [`write`]: saving, editing, switching and deleting rules.

mod emit;
mod facts;
mod run;
mod settle;
mod timed;
mod undo;
mod write;

#[cfg(test)]
mod tests;

pub use run::{RuleOutcome, ShellStep};
pub use timed::DueRule;

use crate::domain::rules::{PostEvent, RuleCause, RuleRun, RuleSpec, RunLog};
use crate::domain::{Post, PostId, ProfileId};
use std::collections::VecDeque;

/// Everything rules keep.
#[derive(Debug, Clone, Default)]
pub struct RuleBook {
    /// The rule posts, newest first.
    posts: Vec<Post>,
    log: RunLog,
    /// Changes not looked at yet, oldest first.
    pending: VecDeque<PostEvent>,
    /// The rule run being carried out: what it changes is noted as its doing.
    cause: Option<RuleCause>,
    /// Replies a rule asked an agent for: the agent, the post and the run's cause.
    asked: Vec<(ProfileId, PostId, RuleCause)>,
    /// Agent replies a rule asked for that wait (quiet hours, no key, every agent busy).
    waiting: Vec<RuleAsk>,
    paused: bool,
}

/// An agent reply a rule asked for that has not started: the agent (or any agent of the
/// post's network), the post and the run's cause.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuleAsk {
    pub agent: Option<ProfileId>,
    pub post: PostId,
    pub cause: RuleCause,
}

impl RuleBook {
    pub(super) fn new(mut posts: Vec<Post>, runs: Vec<RuleRun>) -> Self {
        posts.sort_by_key(|post| std::cmp::Reverse(post.created_at));
        Self { posts, log: RunLog::new(runs), ..Self::default() }
    }

    /// The rule posts, newest first.
    pub fn posts(&self) -> &[Post] {
        &self.posts
    }

    pub fn log(&self) -> &RunLog {
        &self.log
    }

    pub fn get(&self, id: &PostId) -> Option<&Post> {
        self.posts.iter().find(|post| &post.id == id)
    }

    /// Each rule post with its rule, oldest first (the order rules run in).
    pub fn rules(&self) -> impl Iterator<Item = (&Post, &RuleSpec)> {
        self.posts.iter().rev().filter_map(|post| post.kind.rule().map(|spec| (post, spec)))
    }

    /// The rules that watch `post`.
    pub fn watching<'a>(&'a self, post: &'a PostId) -> impl Iterator<Item = &'a Post> + 'a {
        self.rules().filter(move |(_, spec)| spec.scope == crate::domain::rules::RuleScope::Watch(post.clone())).map(|(rule, _)| rule)
    }

    pub fn is_paused(&self) -> bool {
        self.paused
    }

    /// Pauses every rule (or lets them run again); notes waiting are dropped.
    pub fn set_paused(&mut self, paused: bool) {
        self.paused = paused;
        if paused {
            self.pending.clear();
        }
    }

    /// Whether any rule could run (so changes are worth noting).
    pub fn listening(&self) -> bool {
        !self.paused && self.rules().any(|(_, spec)| spec.enabled)
    }

    /// Whether changes wait to be looked at.
    pub fn has_pending(&self) -> bool {
        !self.pending.is_empty()
    }

    /// The oldest change not looked at yet.
    pub fn next_event(&mut self) -> Option<PostEvent> {
        self.pending.pop_front()
    }

    /// Remembers that a rule run asked `agent` to reply to `post`, so the reply is marked as
    /// the rule's and counted in its chain.
    pub fn expect_reply(&mut self, agent: ProfileId, post: PostId, cause: RuleCause) {
        self.asked.push((agent, post, cause));
    }

    /// Keeps `ask` for a later heartbeat.
    pub fn wait_ask(&mut self, ask: RuleAsk) {
        self.waiting.push(ask);
    }

    /// The agent replies waiting to start (taken out: put back what still has to wait).
    pub fn take_waiting(&mut self) -> Vec<RuleAsk> {
        std::mem::take(&mut self.waiting)
    }

    /// The cause of a reply by `agent` to `post`, if a rule asked for it (forgotten then).
    fn claim_reply(&mut self, agent: &ProfileId, post: &PostId) -> Option<RuleCause> {
        let position = self.asked.iter().position(|(a, p, _)| a == agent && p == post)?;
        Some(self.asked.remove(position).2)
    }
}
