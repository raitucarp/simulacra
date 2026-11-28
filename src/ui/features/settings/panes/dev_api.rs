//! Settings › Advanced › Developer API status (WS1): a pill saying whether the server runs, and
//! the line naming its addresses, why it did not start, or that this build has no API.

use super::super::props::DevApiView;
use super::common::muted_note;
use crate::theme::ThemeTokens;
use crate::ui::icons::LucideIcon;
use gpui_kit::component::Icon;
use gpui_kit::{div, Div, FontWeight, ParentElement, Styled};
use rust_i18n::t;

/// The status pill and its detail line.
pub(in crate::ui::features::settings) fn render_dev_api_status(theme: &ThemeTokens, view: &DevApiView) -> Div {
    let (bg, border, fg, icon, label) = if view.running {
        (theme.accent_success_subtle, theme.accent_success_border, theme.accent_success, LucideIcon::Activity, t!("devapi.status.on"))
    } else {
        (theme.hover_bg, theme.border, theme.text_muted, LucideIcon::Clock, t!("devapi.status.off"))
    };
    let pill = div()
        .flex()
        .items_center()
        .gap(theme.spacing_xs_plus)
        .px(theme.spacing_sm)
        .py(theme.spacing_2xs)
        .rounded(theme.radius_full)
        .bg(bg)
        .border(theme.border_width_hairline)
        .border_color(border)
        .child(Icon::new(icon).size(theme.icon_size_xs).text_color(fg))
        .child(div().text_size(theme.font_size_hint).font_weight(FontWeight::MEDIUM).text_color(fg).child(label.to_string()));
    div()
        .w_full()
        .py(theme.spacing_sm)
        .flex()
        .flex_col()
        .items_start()
        .gap(theme.spacing_xs)
        .child(pill)
        .child(muted_note(theme, view.line.clone()))
}
