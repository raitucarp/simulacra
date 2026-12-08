//! Carrying a rule out. What the store can do happens here, at once, each change noted as
//! the run's doing; what only the shell can do (asking an agent, filing in a collection,
//! notifying) is handed back. An action that cannot be carried out (no post, a post of an
//! agent, a task that cannot move that way) is kept as skipped; the others still run.

use super::super::AppState;
use crate::domain::rules::template::{fill, TemplateWords};
use crate::domain::rules::{Happening, PostEvent, Rule, RuleAction, RuleCause, RuleRun, UndoStep};
use crate::domain::{Post, PostId, ProfileId};
use crate::error::{AppError, Result};
use jiff::Timestamp;
use uuid::Uuid;

/// What only the shell can do for a run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ShellStep {
    /// Ask `agent` (or any agent of the post's network) to reply to `post`.
    AskAgent { agent: Option<ProfileId>, post: PostId },
    File { post: PostId, collection: String },
    Notify { text: String },
}

/// A run carried out in the store, and what the shell still has to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuleOutcome {
    pub run: String,
    pub rule: PostId,
    pub cause: RuleCause,
    pub shell: Vec<ShellStep>,
}

impl AppState {
    /// The rules `event` sets off, oldest rule first; `collections` names the collections the
    /// post is filed in.
    pub fn rules_for(&self, event: &PostEvent, collections: Vec<String>) -> Vec<PostId> {
        let Some(post) = self.get_post(&event.post) else { return Vec::new() };
        let facts = self.rule_facts(post, collections);
        let fires = |(rule, spec): &(&Post, &_)| Rule { id: &rule.id, network: &rule.network_id, written: rule.created_at, spec }.fires(event, &facts, &self.rules.log);
        self.rules.rules().filter(fires).map(|(rule, _)| rule.id.clone()).collect()
    }

    /// Carries out `rule` for `post` (none for a timed rule without one), set off by
    /// `happening` with `cause`. `None` when the rule is gone, paused or out of runs.
    pub fn run_rule(&mut self, rule: &PostId, post: Option<&PostId>, happening: Happening, cause: RuleCause, now: Timestamp) -> Option<RuleOutcome> {
        let rule_post = self.rules.get(rule)?.clone();
        let spec = rule_post.kind.rule()?.clone();
        let reading = Rule { id: rule, network: &rule_post.network_id, written: rule_post.created_at, spec: &spec };
        if self.rules.paused || !reading.may_run(&self.rules.log, now) {
            return None;
        }
        let target = post.and_then(|id| self.get_post(id)).cloned();
        let words = self.template_words(target.as_ref());
        let mut run = RuleRun { id: format!("run_{}", Uuid::new_v4().simple()), rule: rule.clone(), post: target.as_ref().map(|p| p.id.clone()), at: now, happening, done: Vec::new(), skipped: Vec::new(), undo: Vec::new(), undone: false };
        self.rules.cause = Some(cause.clone());
        let mut shell = Vec::new();
        for action in &spec.then {
            match self.apply_rule_action(action, &rule_post, target.as_ref(), &words, now, &mut run.undo) {
                Ok(step) => {
                    shell.extend(step);
                    run.done.push(action.clone());
                }
                Err(_) => run.skipped.push(action.clone()),
            }
        }
        self.rules.cause = None;
        let outcome = RuleOutcome { run: run.id.clone(), rule: rule.clone(), cause, shell };
        self.keep_rule_run(run);
        Some(outcome)
    }

    /// Saves `run` and adds it to the log (or replaces it there).
    pub(super) fn keep_rule_run(&mut self, run: RuleRun) {
        if let Some(db) = self.db.as_ref() {
            let _ = db.save_rule_run(run.clone());
        }
        match self.rules.log.get_mut(&run.id) {
            Some(kept) => *kept = run,
            None => self.rules.log.push(run),
        }
    }

    /// Adds `step` to the start of run `id`'s undo steps (the shell filed something).
    pub fn add_rule_undo(&mut self, id: &str, step: UndoStep) {
        let Some(mut run) = self.rules.log.get_mut(id).cloned() else { return };
        run.undo.insert(0, step);
        self.keep_rule_run(run);
    }

    fn apply_rule_action(&mut self, action: &RuleAction, rule: &Post, target: Option<&Post>, words: &TemplateWords, now: Timestamp, undo: &mut Vec<UndoStep>) -> Result<Option<ShellStep>> {
        let post = || target.map(|p| p.id.clone()).ok_or(AppError::EmptyContent);
        let step = match action {
            RuleAction::AskAgent { agent } => ShellStep::AskAgent { agent: agent.clone(), post: post()? },
            RuleAction::File { collection } => ShellStep::File { post: post()?, collection: fill(collection, words) },
            RuleAction::Notify { text } => ShellStep::Notify { text: fill(text, words) },
            RuleAction::NewPost { text } => return self.write_for_rule(rule, None, &fill(text, words)).map(|id| undo.insert(0, UndoStep::Delete(id))).map(|_| None),
            RuleAction::Reply { text } => return self.write_for_rule(rule, Some(post()?), &fill(text, words)).map(|id| undo.insert(0, UndoStep::Delete(id))).map(|_| None),
            RuleAction::SetReminder { days } => return self.write_for_rule(rule, Some(post()?), &reminder(words, *days)).map(|id| undo.insert(0, UndoStep::Delete(id))).map(|_| None),
            store_action => return self.change_for_rule(store_action, target.ok_or(AppError::EmptyContent)?, now, undo).map(|_| None),
        };
        Ok(Some(step))
    }

    /// A post the rule writes, by the rule's author in the rule's network, marked as the rule's.
    fn write_for_rule(&mut self, rule: &Post, reply_to: Option<PostId>, text: &str) -> Result<PostId> {
        let id = Self::new_post_id();
        let mut post = Post::create_with_attachments(id.clone(), rule.network_id.clone(), rule.author_id.clone(), text, None, None, reply_to, None, None)?;
        post.extras.by_rule = Some(rule.id.clone());
        self.commit_post(post)?;
        Ok(id)
    }

    /// Changes `target` as `action` says, keeping how to take the change back.
    fn change_for_rule(&mut self, action: &RuleAction, target: &Post, now: Timestamp, undo: &mut Vec<UndoStep>) -> Result<()> {
        let id = target.id.clone();
        let step = match action {
            RuleAction::AddTag { tag } => self.tag_for_rule(target, tag, now)?,
            RuleAction::SetState { state } => self.set_entry_state(&id, *state, now).map(|_| target.extras.symbols.state.map(|before| UndoStep::State { post: id.clone(), state: before }))?,
            RuleAction::MarkAnswered => self.resolve_question(&id, None, now).map(|_| Some(UndoStep::Reopen(id.clone())))?,
            RuleAction::SetGarden { stage } => self.set_garden(&id, Some(*stage), now)?.then(|| UndoStep::Garden { post: id.clone(), stage: target.extras.garden.map(|g| g.maturity) }),
            RuleAction::AddToSeries { series } if target.extras.series.is_none() => self.add_to_series(&id, series, None).map(|_| Some(UndoStep::LeaveSeries(id.clone())))?,
            RuleAction::Archive => self.set_archived(&id, true)?.then(|| UndoStep::Unarchive(id.clone())),
            _ => None,
        };
        undo.splice(0..0, step);
        Ok(())
    }

    /// Adds `#tag` to the end of `target`'s text as a new version (nothing when it has it).
    fn tag_for_rule(&mut self, target: &Post, tag: &str, now: Timestamp) -> Result<Option<UndoStep>> {
        let tag = crate::domain::rules::plain_tag(tag);
        if tag.is_empty() || Post::parse_hashtags(&target.content).iter().any(|t| crate::domain::rules::plain_tag(t) == tag) {
            return Ok(None);
        }
        let edit = super::super::PostEdit::text(format!("{} #{tag}", target.content.trim_end()));
        let changed = self.edit_post_version(&target.id, &edit, now)?;
        Ok(changed.map(|_| UndoStep::Text { post: target.id.clone(), text: target.content.clone() }))
    }
}

/// A reminder's to-do: the post's first line, due `days` days after the run (a `^` in the
/// line is left out, so it cannot read as another due day).
fn reminder(words: &TemplateWords, days: u32) -> String {
    let title = words.title.replace('^', "");
    let title = if title.trim().is_empty() { "…" } else { title.trim() };
    format!("[ ] {title} ^+{days}d")
}
