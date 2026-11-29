//! Link cards.

use super::ctx::BlockCtx;
use super::text::rich_text;
use crate::docs::Card;
use crate::theme::ThemeTokens;
use crate::ui::features::docs::actions::DocsAction;
use crate::ui::features::forge::widgets::focus_ring_shadow;
use crate::ui::icons::LucideIcon;
use gpui_kit::component::Icon;
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

const CARD_ID: &str = "docs-card";
const COLUMNS: u16 = 2;

/// Cards in two columns (one on a narrow screen).
pub(super) fn cards(cards: &[Card], ctx: &BlockCtx<'_>) -> Div {
    let columns = if ctx.compact { 1 } else { COLUMNS };
    div().w_full().grid().grid_cols(columns).gap(ctx.theme.spacing_sm_plus).children(cards.iter().map(|card| link_card(card, ctx)))
}

fn title_row(title: &str, linked: bool, theme: &ThemeTokens) -> Div {
    let arrow = linked.then(|| Icon::new(LucideIcon::ArrowRight).size(theme.icon_size_sm).text_color(theme.text_muted));
    let title = div().flex_1().min_w_0().text_size(theme.font_size_base).font_weight(FontWeight::SEMIBOLD).text_color(theme.text_primary).child(title.to_string());
    div().flex().items_center().gap(theme.inline_gap).child(title).children(arrow)
}

fn link_card(card: &Card, ctx: &BlockCtx<'_>) -> Stateful<Div> {
    let theme = ctx.theme;
    let number = card.link.as_ref().map(|link| link.number);
    let focused = number.is_some() && number == ctx.link_cursor;
    let (hover_bg, hover_edge, send) = (theme.hover_bg, theme.border_strong, ctx.send.clone());
    let description = (!card.description.is_empty()).then(|| div().text_color(theme.text_muted).line_height(relative(theme.line_height_body)).child(rich_text(&card.description, theme.font_size_sm, ctx)));
    div()
        .id(ctx.id(CARD_ID))
        .min_w_0()
        .p(theme.card_padding)
        .flex()
        .flex_col()
        .gap(theme.spacing_2xs)
        .rounded(theme.radius_md)
        .border(theme.border_width_hairline)
        .border_color(if focused { theme.focus_ring } else { theme.border_subtle })
        .when(focused, |card| card.shadow(focus_ring_shadow(theme)))
        .bg(theme.bg_card)
        .child(title_row(&card.title, number.is_some(), theme))
        .children(description)
        .when_some(number, |card, number| {
            card.role(Role::Link).cursor_pointer().hover(move |style| style.bg(hover_bg).border_color(hover_edge)).on_click(move |_, window, cx| send(DocsAction::FollowLink(number), window, cx))
        })
}
