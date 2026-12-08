//! The rest of the Rules screen's work (if-then posts): the editor's action lines, Try it, a
//! rule's switch, deleting, undoing a run, and pausing every rule.

use super::rules_draft::RuleDraft;
use super::view::AppView;
use crate::domain::rules::{title_of, RuleScope, Trigger, UndoStep};
use crate::domain::preferences::ToastKind;
use crate::domain::PostId;
use crate::ui::features::rules::choices::{action_text, same_kind};
use crate::ui::features::rules::sentence::{action, names_of};
use crate::ui::features::rules::DraftEvent;
use gpui_kit::component::notification::Notification;
use gpui_kit::*;
use jiff::Timestamp;
use rust_i18n::t;

/// Applies a change to the "Then" lines.
pub(super) fn change_actions(draft: &mut RuleDraft, event: DraftEvent, window: &mut Window, cx: &mut Context<AppView>) {
    match event {
        DraftEvent::AddAction(added) => {
            let field = draft.new_field(action_text(&added), window, cx);
            draft.action_fields.push(field);
            draft.spec.then.push(added);
        }
        DraftEvent::Action(index, changed) => {
            if let (Some(current), Some(field)) = (draft.spec.then.get(index), draft.action_fields.get(index).cloned()) {
                if !same_kind(current, &changed) {
                    draft.reset_field(&field, action_text(&changed), window, cx);
                }
                draft.spec.then[index] = changed;
            }
        }
        DraftEvent::RemoveAction(index) if index < draft.spec.then.len() && draft.spec.then.len() > 1 => {
            draft.spec.then.remove(index);
            draft.action_fields.remove(index);
        }
        _ => {}
    }
}

impl AppView {
    /// What the rule would do now: on the post it watches, or on the newest post it fits.
    pub(super) fn try_rule(&self, draft: &RuleDraft) -> Vec<String> {
        let Ok(spec) = &draft.preview else { return vec![t!("rules.try.incomplete").to_string()] };
        let (filed, now) = (self.filed_names(), Timestamp::now());
        let fits = |post: &&crate::domain::Post| self.state.rule_facts(post, filed.get(&post.id).cloned().unwrap_or_default()).meets_all(&spec.conditions, now);
        let target = match &spec.scope {
            RuleScope::Watch(id) => self.state.get_post(id),
            RuleScope::Matching => self.state.posts.iter().filter(|post| post.reply_to_id.is_none()).filter(fits).max_by_key(|post| post.created_at),
        };
        let names = names_of(&self.state);
        let mut lines = match (target, &spec.when) {
            (_, Trigger::At { .. }) => vec![t!("rules.try.timed").to_string()],
            (Some(post), _) => vec![t!("rules.try.on", post = title_of(&post.content)).to_string()],
            (None, _) => return vec![t!("rules.try.none").to_string()],
        };
        lines.extend(spec.then.iter().map(|then| format!("· {}", action(&names, then))));
        lines
    }

    pub(super) fn toggle_rule(&mut self, id: &PostId, window: &mut Window, cx: &mut Context<Self>) {
        let Some(enabled) = self.state.rules.get(id).and_then(|post| post.kind.rule().map(|spec| spec.enabled)) else { return };
        if let Err(error) = self.state.set_rule_enabled(id, !enabled) {
            self.toast(ToastKind::RuleRan, Notification::error(error.to_string()), window, cx);
        }
    }

    /// From a post's menu: pauses every rule watching `post`, or turns them all back on.
    pub(super) fn rules_on_post(&mut self, post: &PostId, enabled: bool, window: &mut Window, cx: &mut Context<Self>) {
        let note = match self.state.set_rules_on_post(post, enabled) {
            Ok(count) => Notification::info(crate::i18n::t_count(if enabled { "rules.resumed_on_post" } else { "rules.paused_on_post" }, count)),
            Err(error) => Notification::error(error.to_string()),
        };
        self.toast(ToastKind::RuleRan, note, window, cx);
    }

    pub(super) fn remove_rule(&mut self, id: &PostId, window: &mut Window, cx: &mut Context<Self>) {
        match self.state.delete_rule(id) {
            Ok(()) => self.toast(ToastKind::RuleRan, Notification::info(t!("rules.deleted").to_string()), window, cx),
            Err(error) => self.toast(ToastKind::RuleRan, Notification::error(error.to_string()), window, cx),
        }
    }

    /// Takes back one run; a collection entry it made is removed here.
    pub(crate) fn undo_rule_run_now(&mut self, run: &str, window: &mut Window, cx: &mut Context<Self>) {
        match self.state.undo_rule_run(run, Timestamp::now()) {
            Ok(steps) => {
                for step in steps {
                    if let UndoStep::Unfile { post, collection } = step {
                        self.unfile_for_rule(&post, &collection, cx);
                    }
                }
                self.toast(ToastKind::RuleRan, Notification::info(t!("rules.undone_toast").to_string()), window, cx);
            }
            Err(error) => self.toast(ToastKind::RuleRan, Notification::error(error.to_string()), window, cx),
        }
        cx.notify();
    }

    /// Pauses every rule, or lets them run again (kept in the preferences).
    pub(super) fn toggle_rules_pause(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let mut prefs = self.state.preferences().clone();
        prefs.agents.rules_paused = !prefs.agents.rules_paused;
        let key = if prefs.agents.rules_paused { "rules.paused_toast" } else { "rules.resumed_toast" };
        self.state.update_preferences(prefs);
        self.state.rules.set_paused(self.state.preferences().agents.rules_paused);
        self.toast(ToastKind::RuleRan, Notification::info(t!(key).to_string()), window, cx);
        cx.notify();
    }
}
