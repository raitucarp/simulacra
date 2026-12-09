//! The rule editor: a sentence of chips (When · If · Then), the sentence it reads as, Try it
//! (what the rule would do on the latest post it fits) and Save.

use super::editor_rows::{action_line, add_chip, condition_line, render_line, when_line};
use super::menus::{action_menu, condition_menu};
use super::{send, DraftEvent, RulesAction, RulesEvent};
use crate::domain::rules::RuleSpec;
use crate::domain::ProfileId;
use crate::theme::ThemeTokens;
use crate::ui::components::DevId;
use crate::ui::dev_ids;
use crate::ui::features::guides::{coach_mark, CoachMark};
use crate::ui::icons::LucideIcon;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::base::Disableable;
use gpui_kit::component::Sizable;
use gpui_kit::component::input::InputState;
use gpui_kit::component::Icon;
use gpui_kit::*;
use jiff::Timestamp;
use rust_i18n::t;

/// The rule being written, as the editor shows it.
pub struct DraftView<'a> {
    pub editing: bool,
    /// The chosen kinds and listed values (typed words are in the fields).
    pub spec: &'a RuleSpec,
    pub when_field: &'a Entity<InputState>,
    pub condition_fields: &'a [Entity<InputState>],
    pub action_fields: &'a [Entity<InputState>],
    /// The rule as a sentence, or what is still missing.
    pub preview: Result<String, String>,
    /// What Try it found.
    pub tried: Option<&'a [String]>,
    /// The agents of the network, and their names in the same order.
    pub agents: Vec<ProfileId>,
    pub agent_names: Vec<String>,
    /// The first line of the post a rule on one post watches.
    pub watched: Option<String>,
    pub now: Timestamp,
}

impl DraftView<'_> {
    /// Agents named as the network knows them.
    pub fn names(&self) -> impl Fn(&ProfileId) -> String + '_ {
        |id| self.agents.iter().position(|agent| agent == id).and_then(|n| self.agent_names.get(n).cloned()).unwrap_or_else(|| id.to_string())
    }

    pub fn agent_ids(&self) -> &[ProfileId] {
        &self.agents
    }
}

fn section(key: &str, theme: &ThemeTokens) -> Div {
    div().pt(theme.spacing_xs).text_size(theme.font_size_xs).font_weight(FontWeight::SEMIBOLD).text_color(theme.text_muted).child(t!(key).to_string())
}

fn preview(draft: &DraftView<'_>, theme: &ThemeTokens) -> Div {
    let (text, color) = match &draft.preview {
        Ok(sentence) => (sentence.clone(), theme.text_primary),
        Err(missing) => (missing.clone(), theme.warning),
    };
    let label = div().text_size(theme.font_size_xs).text_color(theme.text_muted).child(t!("rules.editor.reads").to_string());
    let body = div().text_size(theme.font_size_sm).text_color(color).child(text);
    let tried = draft.tried.map(|lines| div().pt(theme.spacing_xs).flex().flex_col().gap(theme.spacing_3xs).children(lines.iter().map(|line| div().text_size(theme.font_size_xs).text_color(theme.text_secondary).child(line.clone()))));
    div().p(theme.card_padding).rounded(theme.radius_sm).bg(theme.accent_brand_subtle).flex().flex_col().gap(theme.spacing_3xs).child(label).child(body).children(tried)
}

fn footer(draft: &DraftView<'_>, on_event: &RulesAction, theme: &ThemeTokens) -> Div {
    let click = |event: DraftEvent| {
        let send = send(on_event, RulesEvent::Draft(event));
        move |_: &ClickEvent, window: &mut Window, cx: &mut App| send(window, cx)
    };
    let try_it = Button::new(dev_ids::RULE_TRY).outline().small().icon(Icon::new(LucideIcon::FlaskConical)).label(t!("rules.editor.try").to_string()).on_click(click(DraftEvent::Try));
    let cancel = Button::new(dev_ids::RULE_CANCEL).ghost().small().label(t!("rules.editor.cancel").to_string()).on_click(click(DraftEvent::Cancel));
    let save = Button::new(dev_ids::RULE_SAVE).primary().small().label(t!("rules.editor.save").to_string()).disabled(draft.preview.is_err()).on_click(click(DraftEvent::Save));
    let right = div().ml_auto().flex().items_center().gap(theme.control_gap).child(cancel).child(save);
    div().pt(theme.spacing_xs).flex().items_center().gap(theme.control_gap).child(try_it).children(coach_mark(CoachMark::RuleTry, theme)).child(right)
}

/// The editor card.
pub(super) fn render_editor(draft: &DraftView<'_>, on_event: &RulesAction, theme: &ThemeTokens) -> impl IntoElement {
    let title_key = if draft.editing { "rules.editor.edit_title" } else { "rules.editor.new_title" };
    let title = div().text_size(theme.font_size_lg).font_weight(FontWeight::SEMIBOLD).text_color(theme.text_primary).child(t!(title_key).to_string());
    let header = div().flex().items_center().gap(theme.control_gap).child(title).children(coach_mark(CoachMark::RuleSentence, theme));
    let watched = draft.watched.as_ref().map(|first| div().text_size(theme.font_size_xs).text_color(theme.text_muted).truncate().child(t!("rules.on_post", post = first).to_string()));
    let conditions = (0..draft.spec.conditions.len()).map(|n| render_line(condition_line(draft, n, on_event), on_event, theme));
    let add_condition = add_chip("rule-add-if", t!("rules.editor.add_condition").to_string(), condition_menu(None, DraftEvent::AddCondition, on_event));
    let actions = (0..draft.spec.then.len()).map(|n| render_line(action_line(draft, n, on_event), on_event, theme));
    let add_action = add_chip("rule-add-then", t!("rules.editor.add_action").to_string(), action_menu(None, DraftEvent::AddAction, on_event));
    div()
        .dev_id(dev_ids::RULE_EDITOR)
        .w_full()
        .p(theme.card_padding)
        .rounded(theme.radius_md)
        .bg(theme.bg_card)
        .border(theme.border_width_hairline)
        .border_color(theme.border_subtle)
        .flex()
        .flex_col()
        .gap(theme.spacing_xs)
        .child(header)
        .children(watched)
        .child(section("rules.editor.when", theme))
        .child(render_line(when_line(draft, on_event), on_event, theme))
        .child(section("rules.editor.if", theme))
        .children(conditions)
        .child(add_condition)
        .child(section("rules.editor.then", theme))
        .children(actions)
        .child(add_action)
        .child(preview(draft, theme))
        .child(footer(draft, on_event, theme))
}
