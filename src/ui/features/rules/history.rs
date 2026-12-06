//! "History": every run of every rule, newest first: when, which rule, on which post, what it
//! did, and Undo while there is something to take back.

use super::{send, RulesAction, RulesEvent, RulesView};
use crate::domain::PostId;
use crate::theme::ThemeTokens;
use crate::ui::components::{art_state, ArtState, DevId};
use crate::ui::dev_ids;
use crate::ui::icons::LucideIcon;
use crate::ui::illustration::{EmptyKey, Illustration};
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::Sizable;
use gpui_kit::component::Icon;
use gpui_kit::*;
use jiff::Timestamp;
use rust_i18n::t;

/// One run as the history shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunRow {
    pub id: String,
    pub at: Timestamp,
    /// The rule's sentence.
    pub rule: String,
    /// The post it ran on and its first line.
    pub post: Option<(PostId, String)>,
    /// What it did, in words.
    pub done: Vec<String>,
    pub skipped: usize,
    pub can_undo: bool,
    pub undone: bool,
}

pub(super) fn post_line(row: &RunRow, on_event: &RulesAction, theme: &ThemeTokens) -> Option<Stateful<Div>> {
    let (id, first) = row.post.clone()?;
    let (open, hover) = (send(on_event, RulesEvent::OpenPost(id)), theme.text_secondary);
    let line = div().id(SharedString::from(format!("rule-run-post-{}", row.id))).truncate().cursor_pointer().text_size(theme.font_size_xs).text_color(theme.text_muted).hover(move |style| style.text_color(hover));
    Some(line.child(t!("rules.run_on", post = first).to_string()).on_click(move |_, window, cx| open(window, cx)))
}

pub(super) fn undo_button(row: &RunRow, on_event: &RulesAction, theme: &ThemeTokens) -> AnyElement {
    if row.undone {
        return div().text_size(theme.font_size_xs).text_color(theme.text_muted).child(t!("rules.undone").to_string()).into_any_element();
    }
    if !row.can_undo {
        return div().into_any_element();
    }
    let undo = send(on_event, RulesEvent::Undo(row.id.clone()));
    Button::new(SharedString::from(format!("rule-run-undo-{}", row.id))).ghost().small().icon(Icon::new(LucideIcon::Undo2)).label(t!("rules.undo").to_string()).on_click(move |_, window, cx| undo(window, cx)).into_any_element()
}

/// What a run did, in words, with how many actions could not be done.
pub(super) fn did_words(row: &RunRow) -> String {
    let did = row.done.join(&t!("rules.then_join"));
    if row.skipped == 0 {
        return did;
    }
    t!("rules.run_skipped", done = did, count = row.skipped).to_string()
}

fn run_row(row: &RunRow, view: &RulesView<'_>, theme: &ThemeTokens) -> impl IntoElement {
    let when = div().flex_none().w(theme.rule_run_time_width).text_size(theme.font_size_xs).text_color(theme.text_muted).child(crate::ui::format::date_time(row.at));
    let rule = div().text_size(theme.font_size_sm).text_color(theme.text_primary).child(row.rule.clone());
    let done = div().text_size(theme.font_size_xs).text_color(theme.text_secondary).child(did_words(row));
    let text = div().flex_1().min_w_0().flex().flex_col().gap(theme.spacing_3xs).child(rule).child(done).children(post_line(row, &view.on_event, theme));
    div()
        .dev_id(dev_ids::item(dev_ids::RULE_RUN, &row.id))
        .w_full()
        .py(theme.spacing_xs)
        .border_b(theme.border_width_hairline)
        .border_color(theme.border_subtle)
        .flex()
        .items_start()
        .gap(theme.control_gap)
        .child(when)
        .child(text)
        .child(undo_button(row, &view.on_event, theme))
}

/// Every run, or a picture saying no rule has run yet.
pub(super) fn render_history(view: &RulesView<'_>, theme: &ThemeTokens) -> Div {
    if view.runs.is_empty() {
        let empty = ArtState::titled(Illustration::empty(EmptyKey::NoRuleRuns), t!("rules.history_empty.title").to_string(), t!("rules.history_empty.hint").to_string());
        return art_state(empty, theme).py(theme.section_gap);
    }
    div().flex().flex_col().children(view.runs.iter().map(|row| run_row(row, view, theme)))
}
