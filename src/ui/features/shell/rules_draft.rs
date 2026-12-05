//! The rule being written (if-then posts): the chosen kinds and values, a field for each
//! choice that takes typed words, and the rule they make together.

use super::view::AppView;
use crate::domain::rules::{RuleAction, RuleSpec};
use crate::domain::PostId;
use crate::ui::features::rules::choices::{action_text, condition_text, trigger_text, with_action_text, with_condition_text, with_trigger_text};
use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::*;
use rust_i18n::t;

/// The editor's state.
pub struct RuleDraft {
    /// The rule post being changed (none for a new rule).
    pub editing: Option<PostId>,
    pub spec: RuleSpec,
    pub when_field: Entity<InputState>,
    pub condition_fields: Vec<Entity<InputState>>,
    pub action_fields: Vec<Entity<InputState>>,
    /// What Try it found, in words.
    pub tried: Option<Vec<String>>,
    /// The rule as typed, or the key of what is missing (kept fresh as it changes).
    pub preview: Result<RuleSpec, &'static str>,
    subscriptions: Vec<Subscription>,
}

/// A field showing `text`, re-rendering the editor as it is typed in.
fn field(text: Option<String>, window: &mut Window, cx: &mut Context<AppView>) -> (Entity<InputState>, Subscription) {
    let placeholder = t!("rules.editor.field_hint").to_string();
    let input = cx.new(|cx| InputState::new(window, cx).placeholder(placeholder));
    if let Some(text) = text {
        input.update(cx, |input, cx| input.set_value(text, window, cx));
    }
    let subscription = cx.subscribe_in(&input, window, |this: &mut AppView, _, event: &InputEvent, _, cx| {
        if matches!(event, InputEvent::Change) {
            this.refresh_rule_preview(cx);
            cx.notify();
        }
    });
    (input, subscription)
}

fn value(input: &Entity<InputState>, cx: &App) -> String {
    input.read(cx).value().to_string()
}

impl RuleDraft {
    pub fn new(spec: RuleSpec, editing: Option<PostId>, window: &mut Window, cx: &mut Context<AppView>) -> Self {
        let mut subscriptions = Vec::new();
        let mut make = |text: Option<String>, window: &mut Window, cx: &mut Context<AppView>| {
            let (input, subscription) = field(text, window, cx);
            subscriptions.push(subscription);
            input
        };
        let when_field = make(trigger_text(&spec.when), window, cx);
        let condition_fields = spec.conditions.iter().map(|c| make(condition_text(c), window, cx)).collect();
        let action_fields = spec.then.iter().map(|a| make(action_text(a), window, cx)).collect();
        let mut draft = Self { editing, spec, when_field, condition_fields, action_fields, tried: None, preview: Err(""), subscriptions };
        draft.refresh(cx);
        draft
    }

    /// Reads the fields again into the preview.
    pub fn refresh(&mut self, cx: &App) {
        self.preview = self.effective(cx);
    }

    /// Puts `text` in the field `input` (when the choice takes words).
    pub fn reset_field(&mut self, input: &Entity<InputState>, text: Option<String>, window: &mut Window, cx: &mut Context<AppView>) {
        input.update(cx, |input, cx| input.set_value(text.unwrap_or_default(), window, cx));
    }

    /// A field for a new line.
    pub fn new_field(&mut self, text: Option<String>, window: &mut Window, cx: &mut Context<AppView>) -> Entity<InputState> {
        let (input, subscription) = field(text, window, cx);
        self.subscriptions.push(subscription);
        input
    }

    /// The rule as typed, or the key of what is missing.
    pub fn effective(&self, cx: &App) -> Result<RuleSpec, &'static str> {
        let mut spec = self.spec.clone();
        spec.when = with_trigger_text(&spec.when, &value(&self.when_field, cx)).ok_or("rules.problem.when")?;
        for (condition, input) in spec.conditions.iter_mut().zip(&self.condition_fields) {
            *condition = with_condition_text(condition, &value(input, cx)).ok_or("rules.problem.condition")?;
        }
        for (action, input) in spec.then.iter_mut().zip(&self.action_fields) {
            *action = with_action_text(action, &value(input, cx)).ok_or("rules.problem.action")?;
        }
        if spec.then.is_empty() {
            return Err("rules.problem.no_action");
        }
        Ok(spec)
    }
}

/// A new rule's first action.
pub fn first_action() -> RuleAction {
    RuleAction::Notify { text: String::new() }
}
