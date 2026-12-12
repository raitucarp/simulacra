//! The usage meter under the budget rows (P12, U-20): what was spent on AI today, against the
//! daily caps, and this month, then each agent's (and the tools') share this month. Counts
//! are the app's own estimates: requests sent, and tokens counted from the text's length.

use super::super::props::UsageView;
use super::common::muted_note;
use crate::theme::{Gradient, ThemeTokens};
use crate::ui::components::{progress_line, DevId};
use crate::ui::dev_ids;
use gpui_kit::{div, Div, FontWeight, IntoElement, ParentElement, Styled};
use rust_i18n::t;

fn line(theme: &ThemeTokens, label: String, value: &str) -> Div {
    div()
        .w_full()
        .flex()
        .justify_between()
        .gap(theme.spacing_sm)
        .text_size(theme.font_size_sm)
        .child(div().min_w_0().truncate().text_color(theme.text_secondary).child(label))
        .child(div().flex_none().font_weight(FontWeight::MEDIUM).text_color(theme.text_primary).child(value.to_string()))
}

/// Today, this month and each source's spend this month, with a note on how it is counted.
pub(in crate::ui::features::settings) fn render_usage(theme: &ThemeTokens, usage: &UsageView) -> impl IntoElement {
    let meter = usage.today_share.map(|share| progress_line(dev_ids::item(dev_ids::SETTINGS_USAGE, "today"), share, Gradient::Brand, theme));
    let sources = usage.sources.iter().map(|(name, value)| line(theme, name.clone(), value));
    let by_source = (!usage.sources.is_empty()).then(|| muted_note(theme, t!("spend.usage.by_source").to_string()));
    div()
        .w_full()
        .py(theme.spacing_sm)
        .flex()
        .flex_col()
        .gap(theme.spacing_xs)
        .child(line(theme, t!("spend.usage.today").to_string(), &usage.today))
        .children(meter)
        .child(line(theme, t!("spend.usage.month").to_string(), &usage.month))
        .children(by_source)
        .children(sources)
        .child(muted_note(theme, t!("spend.usage.note").to_string()))
        .dev_id(dev_ids::SETTINGS_USAGE)
}
