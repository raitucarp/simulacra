//! The cards over the painted board, each at its level of detail: a coloured block far out,
//! then the title, then author, kind badge and a few lines, and close in the whole post.
//! Only cards inside the frame are built.

use super::board::{screen_rect, visible};
use super::events::CardInfo;
use super::frame_node::{board_preview, node_look, NodeLook};
use super::panel::CanvasPanel;
use crate::ui::components::observed;
use crate::domain::canvas::{CanvasItem, Detail};
use crate::theme::{tint_colors, ThemeTokens};
use crate::ui::dev_ids;
use crate::ui::features::mind_graph::viewport::Frame;
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;
use rust_i18n::t;

/// Most title lines a card shows far out (title only) and at a glance (summary); close in, the
/// title wraps as far as the card's height allows.
const FAR_TITLE_LINES: usize = 2;
const SUMMARY_TITLE_LINES: usize = 3;

/// How a card is drawn this frame.
struct CardLook<'a> {
    item: &'a CanvasItem,
    info: Option<&'a CardInfo>,
    rect: (f32, f32, f32, f32),
    detail: Detail,
    selected: bool,
    handle: bool,
    panel: &'a WeakEntity<CanvasPanel>,
}

fn surface(look: &CardLook<'_>, theme: &ThemeTokens) -> (Rgba, Rgba) {
    let tint = look.item.tint.or(look.item.sticky.then_some(crate::domain::post::Tint::Amber));
    let (bg, edge) = tint.map_or((theme.bg_card, theme.border), |tint| {
        let colours = tint_colors(tint, theme);
        (colours.background, colours.border)
    });
    (bg, if look.selected { theme.accent_brand } else { edge })
}

fn byline(info: &CardInfo, theme: &ThemeTokens) -> Div {
    let avatar = info.author.as_ref().map(|profile| crate::ui::components::profile_avatar("canvas", profile, theme.avatar_size_sm, theme));
    let name = div().min_w_0().truncate().text_size(theme.font_size_xs).text_color(theme.text_muted).child(info.author_name.clone());
    let badge = info.badge.map(|key| div().flex_none().px(theme.spacing_xs).rounded(theme.radius_sm).bg(theme.bg_app).text_size(theme.font_size_micro).text_color(theme.text_secondary).child(t!(key).to_string()));
    let name = match info.author.as_ref() { // the name says who it is too, like the avatar
        Some(profile) => crate::ui::components::profile_name_link("canvas-name", profile, name, theme),
        None => name.into_any_element(),
    };
    div().flex().items_center().gap(theme.inline_gap).children(avatar).child(name).children(badge)
}

/// How many lines the title wraps to: as many as fit the card under the byline (at least one),
/// capped by the level of detail.
fn title_lines(look: &CardLook<'_>, theme: &ThemeTokens) -> usize {
    let cap = match look.detail { Detail::Full => usize::MAX, Detail::Summary => SUMMARY_TITLE_LINES, _ => FAR_TITLE_LINES };
    let line = theme.font_size_sm.as_f32() * theme.line_height_body;
    let byline = if look.detail.shows_byline() { theme.avatar_size_sm.as_f32() + theme.spacing_xs.as_f32() } else { 0.0 };
    let room = look.rect.3 - theme.spacing_sm.as_f32() * 2.0 - byline;
    ((room / line).floor().max(1.0) as usize).min(cap)
}

fn content(look: &CardLook<'_>, theme: &ThemeTokens) -> Div {
    let Some(info) = look.info.filter(|_| look.detail.shows_text()) else { return div() };
    let title = div().line_height(relative(theme.line_height_body)).line_clamp(title_lines(look, theme)).text_ellipsis().text_size(theme.font_size_sm).font_weight(FontWeight::SEMIBOLD).text_color(theme.text_primary).child(info.title.clone());
    let body = match look.detail.body_lines() {
        Some(0) => None,
        Some(lines) => Some(div().text_size(theme.font_size_xs).text_color(theme.text_secondary).line_clamp(lines).child(info.body.clone())),
        None => Some(div().text_size(theme.font_size_sm).text_color(theme.text_secondary).child(info.body.clone())),
    };
    let column = div().flex().flex_col().gap(theme.spacing_xs).min_w_0();
    column.when(look.detail.shows_byline(), |d| d.child(byline(info, theme))).child(title).children(body)
}

/// A frame's board preview, or the post's words.
fn body(look: &CardLook<'_>, theme: &ThemeTokens) -> AnyElement {
    match (look.info, node_look(look.info, look.detail)) {
        (Some(info), NodeLook::Board { open }) => board_preview(&look.item.post, info, open, look.rect.2, look.panel, theme).into_any_element(),
        _ => content(look, theme).into_any_element(),
    }
}

fn card(look: CardLook<'_>, theme: &ThemeTokens) -> Stateful<Div> {
    let (x, y, w, h) = look.rect;
    let (bg, edge) = surface(&look, theme);
    let ring = if look.selected { theme.border_width_threadline } else { theme.border_width_hairline };
    let handle = look.handle.then(|| {
        let size = theme.canvas_handle_size;
        div().absolute().right(-size / 2.0).top(px(h / 2.0) - size / 2.0).size(size).rounded(theme.radius_full).bg(theme.accent_brand).border(theme.border_width_hairline).border_color(theme.bg_card)
    });
    div()
        .id(dev_ids::item(dev_ids::CANVAS_CARD, look.item.post.as_str()))
        .absolute()
        .left(px(x))
        .top(px(y))
        .w(px(w))
        .h(px(h))
        .p(theme.spacing_sm)
        .rounded(theme.radius_md)
        .bg(bg)
        .border(ring)
        .border_color(edge)
        .overflow_hidden()
        .when(look.detail.shows_text(), |d| d.shadow_sm())
        .child(body(&look, theme))
        .children(handle)
}

impl CanvasPanel {
    /// The cards inside `frame`, positioned relative to it.
    pub(super) fn render_cards(&self, frame: &Frame, panel: &WeakEntity<Self>) -> Vec<gpui_kit::base::ObservedElement<Stateful<Div>>> {
        let Some(spec) = self.spec() else { return Vec::new() };
        let shown = visible(self.view, frame).inflated(crate::domain::canvas::geometry::GRID);
        spec.items
            .iter()
            .filter(|item| item.rect().overlaps(&shown))
            .map(|item| {
                let (x, y, w, h) = screen_rect(self.view, frame, &item.rect());
                let selected = self.selection.contains(&item.post);
                let handle = selected || self.hovered.as_ref() == Some(&item.post);
                let detail = Detail::at(self.view.zoom, item.collapsed);
                let look = CardLook { item, info: self.data.cards.get(&item.post), rect: (x - frame.x, y - frame.y, w, h), detail, selected, handle, panel };
                observed(card(look, &self.theme)) // the developer API finds `canvas-card:<post>`
            })
            .collect()
    }
}
