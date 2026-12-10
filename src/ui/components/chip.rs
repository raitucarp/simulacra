//! Selectable choice chip and the wrapping row that lays chips out.

use super::keyboard_stop::KeyboardStop;
use crate::theme::ThemeTokens;
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;
use std::rc::Rc;

/// A pill-shaped selectable option; highlighted in brand accent when selected. A tab stop
/// pressed by click, Enter or Space, announced as a toggle button that is on while selected
/// (callers that group chips as tabs set `Role::Tab` and `aria_selected` over it).
pub fn choice_chip(
    id: impl Into<ElementId>,
    label: &str,
    is_selected: bool,
    theme: &ThemeTokens,
    on_click: impl Fn(&mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let hover_bg = theme.hover_bg;
    let toggled = if is_selected { Toggled::True } else { Toggled::False };
    div()
        .id(id)
        .min_h(theme.hit_target_min)
        .flex()
        .items_center()
        .px(theme.spacing_sm)
        .py(theme.spacing_xs)
        .rounded(theme.radius_md)
        .cursor_pointer()
        .border(theme.border_width_hairline)
        .when(is_selected, |s| {
            s.bg(theme.accent_brand_subtle)
                .border_color(theme.accent_brand)
                .text_color(theme.text_primary)
        })
        .when(!is_selected, |s| {
            s.bg(theme.bg_app)
                .border_color(theme.border_subtle)
                .text_color(theme.text_secondary)
                .hover(move |h| h.bg(hover_bg))
        })
        .pressable(theme, label.to_string(), Rc::new(on_click))
        .aria_toggled(toggled)
        .text_size(theme.font_size_xs)
        .font_weight(if is_selected { FontWeight::SEMIBOLD } else { FontWeight::NORMAL })
        .child(label.to_string())
}

/// Wrapping horizontal row for chips, separated by the extra-small spacing token.
pub fn chip_row(theme: &ThemeTokens) -> Div {
    div().flex().flex_wrap().gap(theme.spacing_xs)
}
