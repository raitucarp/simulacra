//! The footer: how changes are saved (every pane as you make them, the AI pane a moment after
//! the typing stops, U-03) and Close.

use super::super::callbacks::SettingsActions;
use super::super::consts::CANCEL_BUTTON_ID;
use crate::theme::ThemeTokens;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::*;
use rust_i18n::t;

/// The footer bar; `ai_saving` while a change to the AI pane waits its moment to be saved.
pub(in crate::ui::features::settings) fn render_footer(theme: &ThemeTokens, actions: &SettingsActions, ai_saving: bool) -> Div {
    let on_close = actions.on_close.clone();
    let note = if ai_saving { t!("prefs.ui.ai_saving") } else { t!("prefs.ui.autosaved") }.to_string();
    div()
        .flex_none()
        .h(theme.modal_footer_height)
        .px(theme.panel_padding)
        .border_t(theme.border_width_hairline)
        .border_color(theme.border)
        .bg(theme.bg_elevated)
        .flex()
        .items_center()
        .gap(theme.control_gap)
        .child(div().flex_1().min_w_0().truncate().text_size(theme.font_size_hint).text_color(theme.text_muted).child(note))
        .child(Button::new(CANCEL_BUTTON_ID).ghost().label(t!("prefs.ui.close").to_string()).on_click(move |_, window, cx| on_close(window, cx)))
}
