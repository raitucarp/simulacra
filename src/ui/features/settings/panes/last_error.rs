//! The Last AI error row (U-13): when the latest model call failed, which provider and model it
//! asked, the plain reason and the provider's own (redacted) message, with Copy to hand it on.

use super::super::props::LastAiErrorView;
use super::common::{section, section_label};
use crate::domain::preferences::ToastKind;
use crate::theme::ThemeTokens;
use crate::ui::components::DevId;
use crate::ui::dev_ids;
use crate::ui::icons::LucideIcon;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::notification::Notification;
use gpui_kit::component::{Icon, Sizable};
use gpui_kit::*;
use rust_i18n::t;

fn copy_button(error: &LastAiErrorView) -> Button {
    let report = error.report();
    Button::new(dev_ids::LAST_AI_ERROR_COPY).ghost().xsmall().icon(Icon::new(LucideIcon::Copy)).label(t!("settings.last_ai_error.copy").to_string()).on_click(move |_, window, cx| {
        cx.write_to_clipboard(ClipboardItem::new_string(report.clone()));
        crate::ui::feedback::show(ToastKind::Confirmation, Notification::info(t!("settings.last_ai_error.copied").to_string()), window, cx);
    })
}

/// The section, when a call has failed this session.
pub(in crate::ui::features::settings) fn render_last_error(theme: &ThemeTokens, error: &LastAiErrorView) -> Div {
    let line = |text: String, color: Rgba| div().min_w_0().text_size(theme.font_size_hint).text_color(color).child(text);
    let head = div()
        .flex()
        .items_center()
        .gap(theme.spacing_xs)
        .child(Icon::new(LucideIcon::CircleAlert).small().text_color(theme.accent_danger_text))
        .child(div().flex_1().min_w_0().font_weight(FontWeight::SEMIBOLD).text_color(theme.text_primary).child(error.reason.clone()))
        .child(copy_button(error));
    let body = div()
        .dev_id(dev_ids::LAST_AI_ERROR)
        .flex()
        .flex_col()
        .gap(theme.spacing_2xs)
        .p(theme.spacing_sm)
        .rounded(theme.radius_md)
        .bg(theme.bg_callout)
        .border(theme.border_width_hairline)
        .border_color(theme.accent_danger)
        .text_size(theme.font_size_xs)
        .child(head)
        .child(line(t!("settings.last_ai_error.when", at = error.at.as_str(), source = error.source.as_str()).to_string(), theme.text_secondary))
        .child(line(error.detail.clone(), theme.text_muted));
    section(section_label(theme, t!("settings.last_ai_error.title").to_string()), body, theme)
}
