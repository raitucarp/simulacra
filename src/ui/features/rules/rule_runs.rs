//! One rule's own runs, as quiet replies under the rule: collapsed behind its run count until
//! opened, then each run with when, what it did, the post it ran on and Undo while there is
//! something to take back.

use super::history::{did_words, post_line, undo_button};
use super::list::RuleRow;
use super::{send, RulesAction, RulesEvent, RunRow};
use crate::theme::ThemeTokens;
use crate::ui::components::{observed, DevId};
use crate::ui::dev_ids;
use crate::ui::icons::LucideIcon;
use gpui_kit::component::Icon;
use gpui_kit::*;

/// "Last ran … · 3 runs" with a chevron: a click opens or folds the rule's runs.
pub(super) fn runs_toggle(row: &RuleRow, status: String, on_event: &RulesAction, theme: &ThemeTokens) -> AnyElement {
    let text = div().text_size(theme.font_size_xs).text_color(theme.text_muted).child(status);
    if row.runs == 0 {
        return text.into_any_element();
    }
    let chevron = if row.shown { LucideIcon::ChevronDown } else { LucideIcon::ChevronRight };
    let (toggle, hover) = (send(on_event, RulesEvent::ShowRuns(row.id.clone())), theme.text_secondary);
    let line = div()
        .id(dev_ids::item(dev_ids::RULE_RUNS_TOGGLE, row.id.as_str()))
        .flex()
        .items_center()
        .gap(theme.spacing_3xs)
        .cursor_pointer()
        .hover(move |style| style.text_color(hover))
        .child(Icon::new(chevron).size(theme.icon_size_xs).text_color(theme.text_muted))
        .child(text)
        .on_click(move |_, window, cx| toggle(window, cx));
    observed(line).into_any_element()
}

/// One run as a quiet reply: smaller, muted, without the rule's sentence (it is just above).
fn quiet_run(run: &RunRow, on_event: &RulesAction, theme: &ThemeTokens) -> impl IntoElement {
    let when = div().text_size(theme.font_size_2xs).text_color(theme.text_muted).child(crate::ui::format::date_time(run.at));
    let did = div().text_size(theme.font_size_xs).text_color(theme.text_secondary).child(did_words(run));
    let text = div().flex_1().min_w_0().flex().flex_col().gap(theme.spacing_3xs).child(when).child(did).children(post_line(run, on_event, theme));
    div().dev_id(dev_ids::item(dev_ids::RULE_RUN, &run.id)).w_full().py(theme.spacing_2xs).flex().items_start().gap(theme.control_gap).child(text).child(undo_button(run, on_event, theme))
}

/// The rule's runs under it, newest first, while they are shown.
pub(super) fn render_rule_runs(row: &RuleRow, on_event: &RulesAction, theme: &ThemeTokens) -> Option<impl IntoElement> {
    if !row.shown || row.own_runs.is_empty() {
        return None;
    }
    let more = (row.runs > row.own_runs.len()).then(|| div().text_size(theme.font_size_2xs).text_color(theme.text_muted).child(crate::i18n::t_count("rules.runs_more", row.runs - row.own_runs.len())));
    let replies = row.own_runs.iter().map(|run| quiet_run(run, on_event, theme));
    let thread = div()
        .dev_id(dev_ids::item(dev_ids::RULE_OWN_RUNS, row.id.as_str()))
        .mt(theme.spacing_xs)
        .ml(theme.spacing_xs)
        .pl(theme.spacing_sm)
        .border_l(theme.border_width_threadline)
        .border_color(theme.border_subtle)
        .flex()
        .flex_col()
        .children(replies)
        .children(more);
    Some(thread)
}
