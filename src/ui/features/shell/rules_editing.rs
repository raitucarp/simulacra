//! Writing and changing rules from the Rules screen (if-then posts): a new rule (on one post
//! or on any post), a recipe, an edit; the chips' changes; Try it and Save.

use super::rules_draft::{first_action, RuleDraft};
use super::view::AppView;
use crate::domain::preferences::ToastKind;
use crate::domain::rules::{RecipeKey, RuleLimits, RuleScope, RuleSpec, Trigger};
use crate::domain::PostId;
use crate::state::NavigationTab;
use crate::ui::features::rules::choices::{condition_text, same_kind, trigger_text};
use crate::ui::features::rules::sentence::{names_of, sentence};
use crate::ui::features::rules::DraftEvent;
use gpui_kit::component::notification::Notification;
use gpui_kit::*;
use jiff::Timestamp;
use rust_i18n::t;

impl AppView {
    fn open_draft(&mut self, spec: RuleSpec, editing: Option<PostId>, window: &mut Window, cx: &mut Context<Self>) {
        self.rules.draft = Some(RuleDraft::new(spec, editing, window, cx));
        if self.state.active_tab != NavigationTab::Rules {
            self.select_nav(NavigationTab::Rules, window, cx);
        }
        cx.notify();
    }

    /// The editor for a new rule: on `watch` alone, or on any post.
    pub(super) fn new_rule(&mut self, watch: Option<PostId>, window: &mut Window, cx: &mut Context<Self>) {
        let (scope, when) = match watch {
            Some(post) => (RuleScope::Watch(post), Trigger::Replied { by: crate::domain::rules::Actor::AnyAgent }),
            None => (RuleScope::Matching, Trigger::Written),
        };
        let spec = RuleSpec { scope, when, conditions: Vec::new(), then: vec![first_action()], enabled: true, limits: RuleLimits::default(), recipe: None };
        self.open_draft(spec, None, window, cx);
    }

    /// From a post's menu: a new rule watching `post`, or the rule `rule` that watches it.
    pub(super) fn rule_for_post(&mut self, post: PostId, rule: Option<PostId>, window: &mut Window, cx: &mut Context<Self>) {
        match rule {
            Some(rule) => self.edit_rule(&rule, window, cx),
            None => self.new_rule(Some(post), window, cx),
        }
    }

    pub(super) fn rule_from_recipe(&mut self, key: RecipeKey, window: &mut Window, cx: &mut Context<Self>) {
        let words = |word: &str| crate::ui::features::data::tr(&format!("rules.recipe.{}.{word}", key.key()));
        let spec = key.spec(&words, Timestamp::now(), &jiff::tz::TimeZone::system());
        self.open_draft(spec, None, window, cx);
    }

    pub(super) fn edit_rule(&mut self, id: &PostId, window: &mut Window, cx: &mut Context<Self>) {
        let Some(spec) = self.state.rules.get(id).and_then(|post| post.kind.rule().cloned()) else { return };
        self.open_draft(spec, Some(id.clone()), window, cx);
    }

    /// Reads the editor's fields again (as they are typed in).
    pub(super) fn refresh_rule_preview(&mut self, cx: &App) {
        if let Some(draft) = self.rules.draft.as_mut() {
            draft.refresh(cx);
        }
    }

    pub(super) fn on_draft_event(&mut self, event: DraftEvent, window: &mut Window, cx: &mut Context<Self>) {
        let Some(mut draft) = self.rules.draft.take() else { return };
        match event {
            DraftEvent::Try => draft.tried = Some(self.try_rule(&draft)),
            DraftEvent::Save => return self.save_draft(draft, window, cx),
            DraftEvent::Cancel => return cx.notify(),
            other => change_draft(&mut draft, other, window, cx),
        }
        draft.refresh(cx);
        self.rules.draft = Some(draft);
    }

    fn save_draft(&mut self, draft: RuleDraft, window: &mut Window, cx: &mut Context<Self>) {
        let Ok(spec) = draft.effective(cx) else {
            self.rules.draft = Some(draft);
            return;
        };
        let words = sentence(&names_of(&self.state), &spec);
        let saved = match &draft.editing {
            Some(id) => self.state.update_rule(id, spec, &words, Timestamp::now()),
            None => self.state.save_rule(spec, &words).map(|_| ()),
        };
        match saved {
            Ok(()) => self.rules.tab = crate::ui::features::rules::RulesTab::Mine,
            Err(error) => {
                self.toast(ToastKind::RuleRan, Notification::error(t!("rules.save_failed", error = error.to_string()).to_string()), window, cx);
                self.rules.draft = Some(draft);
            }
        }
    }
}

/// Applies a chip's change to the draft; a new kind starts its field afresh.
fn change_draft(draft: &mut RuleDraft, event: DraftEvent, window: &mut Window, cx: &mut Context<AppView>) {
    draft.tried = None;
    match event {
        DraftEvent::When(when) => {
            if !same_kind(&draft.spec.when, &when) {
                draft.reset_field(&draft.when_field.clone(), trigger_text(&when), window, cx);
            }
            draft.spec.when = when;
        }
        DraftEvent::AddCondition(condition) => {
            let field = draft.new_field(condition_text(&condition), window, cx);
            draft.condition_fields.push(field);
            draft.spec.conditions.push(condition);
        }
        DraftEvent::Condition(index, condition) => {
            if let (Some(current), Some(field)) = (draft.spec.conditions.get(index), draft.condition_fields.get(index).cloned()) {
                if !same_kind(current, &condition) {
                    draft.reset_field(&field, condition_text(&condition), window, cx);
                }
                draft.spec.conditions[index] = condition;
            }
        }
        DraftEvent::RemoveCondition(index) if index < draft.spec.conditions.len() => {
            draft.spec.conditions.remove(index);
            draft.condition_fields.remove(index);
        }
        other => super::rules_actions::change_actions(draft, other, window, cx),
    }
}
