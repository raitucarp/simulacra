//! Callouts: a tinted note with the icon and color of its tone.

use super::blocks::stack;
use super::ctx::BlockCtx;
use crate::docs::{Block, CalloutKind};
use crate::theme::ThemeTokens;
use crate::ui::icons::LucideIcon;
use gpui_kit::component::Icon;
use gpui_kit::*;

/// The icon and color of `kind`.
fn tone(kind: CalloutKind, theme: &ThemeTokens) -> (LucideIcon, Rgba) {
    match kind {
        CalloutKind::Info => (LucideIcon::Info, theme.info),
        CalloutKind::Warn => (LucideIcon::CircleAlert, theme.warning),
        CalloutKind::Error => (LucideIcon::CircleX, theme.accent_danger),
        CalloutKind::Success => (LucideIcon::CircleCheck, theme.accent_success),
        CalloutKind::Idea => (LucideIcon::Lightbulb, theme.accent_brand_text),
    }
}

/// One callout.
pub(super) fn callout(kind: CalloutKind, title: Option<&str>, blocks: &[Block], ctx: &BlockCtx<'_>) -> Div {
    let theme = ctx.theme;
    let (icon, color) = tone(kind, theme);
    let title = title.map(|title| div().text_size(theme.font_size_md).font_weight(FontWeight::SEMIBOLD).text_color(theme.text_primary).child(title.to_string()));
    let body = div().flex_1().min_w_0().flex().flex_col().gap(theme.spacing_2xs).children(title).child(stack(blocks, ctx));
    div()
        .w_full()
        .p(theme.card_padding)
        .flex()
        .items_start()
        .gap(theme.spacing_sm)
        .rounded(theme.radius_md)
        .bg(theme.bg_card)
        .border(theme.border_width_hairline)
        .border_color(theme.border_subtle)
        .border_l(theme.border_width_threadline)
        .child(div().flex_none().pt(theme.spacing_2xs).text_color(color).child(Icon::new(icon).size(theme.icon_size_2xl)))
        .child(body)
}
