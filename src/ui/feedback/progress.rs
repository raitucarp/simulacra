//! The pill of a background job (U-12, U-10): what runs ("Backing up your vault") with a thin
//! bar of how far it is, so long work never freezes the window or runs unseen. It is a status,
//! not a control: screen readers hear its text, and nothing in it takes focus.

use crate::theme::{Gradient, ThemeTokens};
use crate::ui::atoms::ElevationExt;
use crate::ui::components::{progress_line, DevId};
use crate::ui::icons::LucideIcon;
use crate::ui::motion::PulseExt;
use gpui_kit::component::Icon;
use gpui_kit::*;
use rust_i18n::t;

const PILL_ID: &str = crate::ui::dev_ids::JOB_PILL;
const BAR_ID: &str = "job-pill-bar";
const PERCENT: f32 = 100.0;

/// What one pill shows.
pub(crate) struct JobPill {
    /// Tells pills apart (`job-pill-<key>`).
    pub key: u64,
    pub title: String,
    /// Done of the whole, from 0 to 1.
    pub fraction: f32,
}

/// The pill.
pub(crate) fn job_pill(pill: JobPill, theme: &ThemeTokens) -> impl IntoElement {
    let percent = t!("jobs.percent", percent = (pill.fraction * PERCENT).round() as u32).to_string();
    let icon = div().flex_none().child(Icon::new(LucideIcon::RefreshCw).size(theme.icon_size_sm).text_color(theme.accent_brand)).pulse((PILL_ID, pill.key as usize));
    let text = div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .gap(theme.spacing_3xs)
        .child(div().flex().justify_between().gap(theme.inline_gap).text_size(theme.font_size_xs).child(div().min_w_0().truncate().text_color(theme.text_primary).child(pill.title)).child(div().flex_none().text_color(theme.text_secondary).child(percent)))
        .child(progress_line((BAR_ID, pill.key as usize), pill.fraction, Gradient::Brand, theme).h(theme.similarity_bar_height));
    div()
        .w(theme.indexing_indicator_width)
        .flex()
        .items_center()
        .gap(theme.inline_gap)
        .px(theme.card_padding)
        .py(theme.spacing_sm)
        .rounded(theme.radius_lg)
        .bg(theme.bg_elevated)
        .border(theme.border_width_hairline)
        .border_color(theme.border)
        .elevation_shadow(theme)
        .child(icon)
        .child(text)
        .dev_id(format!("{PILL_ID}-{}", pill.key))
}
