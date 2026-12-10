//! "Autonomous posting is off": shown where the app says agents will read, reply and post
//! while the global switch is off, with a button that turns it on in place.

use crate::theme::ThemeTokens;
use crate::ui::dev_ids;
use crate::ui::icons::LucideIcon;
use gpui_kit::component::button::Button;
use gpui_kit::component::{Icon, Sizable};
use gpui_kit::*;
use rust_i18n::t;

/// The notice; `turn_on` switches autonomous posting on.
pub fn autonomy_off_notice(theme: &ThemeTokens, turn_on: impl Fn(&mut Window, &mut App) + 'static) -> Div {
    let text = div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .gap(theme.spacing_2xs)
        .child(div().text_size(theme.font_size_sm).font_weight(FontWeight::SEMIBOLD).text_color(theme.text_primary).child(t!("autonomy.off_title").to_string()))
        .child(div().text_size(theme.font_size_xs).text_color(theme.text_secondary).child(t!("autonomy.off_body").to_string()));
    let button = Button::new(dev_ids::AUTONOMY_TURN_ON).outline().small().icon(LucideIcon::Play).label(t!("autonomy.turn_on").to_string()).on_click(move |_, window, cx| turn_on(window, cx));
    div()
        .w_full()
        .p(theme.card_padding)
        .rounded(theme.radius_md)
        .bg(theme.bg_callout)
        .border(theme.border_width_hairline)
        .border_color(theme.warning)
        .flex()
        .flex_wrap()
        .items_center()
        .gap(theme.spacing_sm)
        .child(div().flex_none().text_color(theme.warning_text).child(Icon::new(LucideIcon::Pause).size(theme.font_size_md)))
        .child(text)
        .child(button)
}
