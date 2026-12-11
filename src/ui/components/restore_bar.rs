//! "Unsent reply · 10:42 · Restore · Discard" (U-02): a quiet row offering a draft that was
//! kept for this place. Nothing waits on it: writing goes on beside it, and it stays until
//! the user picks Restore or Discard.

use crate::theme::ThemeTokens;
use crate::ui::icons::LucideIcon;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::{Icon, Sizable};
use gpui_kit::*;
use rust_i18n::t;
use std::rc::Rc;

/// An action of the row.
pub type RestoreAction = Rc<dyn Fn(&mut Window, &mut App) + 'static>;

/// What the row says and does.
#[derive(Clone)]
pub struct RestoreBar {
    /// What was kept ("Unsent reply").
    pub what: String,
    /// When it was saved, as a post's time reads ("10:42", "Yesterday 10:42").
    pub when: String,
    /// The ids of the row, its Restore and its Discard button.
    pub ids: (&'static str, &'static str, &'static str),
    pub on_restore: RestoreAction,
    pub on_discard: RestoreAction,
}

/// The row.
pub fn restore_bar(bar: RestoreBar, theme: &ThemeTokens) -> Stateful<Div> {
    let RestoreBar { what, when, ids: (row_id, restore_id, discard_id), on_restore, on_discard } = bar;
    let text = div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_wrap()
        .items_center()
        .gap_x(theme.spacing_xs)
        .child(div().text_size(theme.font_size_sm).font_weight(FontWeight::SEMIBOLD).text_color(theme.text_primary).child(what))
        .child(div().text_size(theme.font_size_xs).text_color(theme.text_secondary).child(when));
    let restore = Button::new(restore_id).outline().small().icon(LucideIcon::RotateCcw).label(t!("drafts.restore").to_string()).on_click(move |_, window, cx| on_restore(window, cx));
    let discard = Button::new(discard_id).ghost().small().label(t!("drafts.discard").to_string()).on_click(move |_, window, cx| on_discard(window, cx));
    div()
        .id(row_id)
        .w_full()
        .px(theme.card_padding)
        .py(theme.spacing_xs)
        .rounded(theme.radius_md)
        .bg(theme.bg_callout)
        .border(theme.border_width_hairline)
        .border_color(theme.border_subtle)
        .flex()
        .flex_wrap()
        .items_center()
        .gap(theme.spacing_sm)
        .child(div().flex_none().text_color(theme.accent_brand_text).child(Icon::new(LucideIcon::RotateCcwClock).size(theme.font_size_md)))
        .child(text)
        .child(div().flex_none().flex().items_center().gap(theme.spacing_2xs).child(restore).child(discard))
}
