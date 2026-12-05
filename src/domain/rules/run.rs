//! What rules did: one record per run, with what it did, what it skipped and how to take it
//! back. The records are a rule's history (shown as quiet replies under the rule) and also
//! its memory: the hourly limit, the last run of a timed rule and the posts a waiting rule
//! already ran for are all read from them. Field names are persisted: never rename one.

use super::event::Happening;
use super::spec::{RuleAction, RuleLimits};
use crate::domain::post::garden::Maturity;
use crate::domain::symbols::EntryState;
use crate::domain::PostId;
use jiff::{SignedDuration, Timestamp};
use serde::{Deserialize, Serialize};

const HOUR: SignedDuration = SignedDuration::from_secs(3_600);

/// One step that takes back part of a run.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UndoStep {
    /// Delete a post the rule wrote.
    Delete(PostId),
    /// Put a post's text back (a new version).
    Text { post: PostId, text: String },
    State { post: PostId, state: EntryState },
    Garden { post: PostId, stage: Option<Maturity> },
    LeaveSeries(PostId),
    Unarchive(PostId),
    /// Open an answered question again.
    Reopen(PostId),
    Unfile { post: PostId, collection: String },
}

/// One run of one rule.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RuleRun {
    pub id: String,
    pub rule: PostId,
    /// The post it ran for (none for a timed rule without one).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub post: Option<PostId>,
    pub at: Timestamp,
    pub happening: Happening,
    pub done: Vec<RuleAction>,
    /// Actions that could not be carried out (no post, no agent, the post is gone…).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub skipped: Vec<RuleAction>,
    /// How to take the run back, in the order to apply.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub undo: Vec<UndoStep>,
    #[serde(default)]
    pub undone: bool,
}

impl RuleRun {
    /// Whether there is anything left to take back.
    pub fn can_undo(&self) -> bool {
        !self.undone && !self.undo.is_empty()
    }
}

/// Every run, oldest first.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RunLog {
    runs: Vec<RuleRun>,
}

impl RunLog {
    pub fn new(mut runs: Vec<RuleRun>) -> Self {
        runs.sort_by_key(|run| run.at);
        Self { runs }
    }

    pub fn push(&mut self, run: RuleRun) {
        self.runs.push(run);
    }

    pub fn all(&self) -> &[RuleRun] {
        &self.runs
    }

    pub fn get_mut(&mut self, id: &str) -> Option<&mut RuleRun> {
        self.runs.iter_mut().find(|run| run.id == id)
    }

    /// The runs of `rule`, newest first.
    pub fn of_rule<'a>(&'a self, rule: &'a PostId) -> impl Iterator<Item = &'a RuleRun> + 'a {
        self.runs.iter().rev().filter(move |run| &run.rule == rule)
    }

    /// When `rule` last ran.
    pub fn last_run(&self, rule: &PostId) -> Option<Timestamp> {
        self.of_rule(rule).next().map(|run| run.at)
    }

    /// Whether `rule` already ran for `post`.
    pub fn ran_on(&self, rule: &PostId, post: &PostId) -> bool {
        self.of_rule(rule).any(|run| run.post.as_ref() == Some(post))
    }

    /// Whether `rule` has runs left in the hour before `now`.
    pub fn allows(&self, rule: &PostId, limits: RuleLimits, now: Timestamp) -> bool {
        let since = now.saturating_sub(HOUR).unwrap_or(now);
        self.of_rule(rule).take_while(|run| run.at > since).count() < usize::from(limits.per_hour)
    }

    /// Forgets every run of `rule` (the rule was deleted).
    pub fn forget(&mut self, rule: &PostId) {
        self.runs.retain(|run| &run.rule != rule);
    }
}
