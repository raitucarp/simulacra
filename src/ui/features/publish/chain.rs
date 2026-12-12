//! The Chain: the publication's entries in order, each nested by its depth. Rows drag to
//! reorder (with what is nested under them), or move with Move up / Move down and Alt+↑ / ↓; shelf posts drop in before a row or at the end.
//! Under the rows: Add separator, and an interlude written in place.

use super::chain_row::{render_row, DraggedEntry};
use super::shelf::DraggedPost;
use super::{send, ArrangeView, ChainEvent, PublishAction, PublishEvent};
use crate::ui::components::DevId;
use crate::theme::ThemeTokens;
use crate::ui::components::{art_state, ArtState};
use crate::ui::dev_ids;
use crate::ui::icons::LucideIcon;
use crate::ui::illustration::{EmptyKey, Illustration};
use gpui_kit::component::button::Button;
use gpui_kit::component::input::Input;
use gpui_kit::component::Sizable;
use gpui_kit::*;
use rust_i18n::t;

/// What a drop at `at` does: a dragged entry moves there, a shelf post (or block) goes in.
pub(super) fn drop_target(element: Stateful<Div>, at: usize, on_event: &PublishAction, theme: &ThemeTokens) -> Stateful<Div> {
    let (moving, adding, tint) = (on_event.clone(), on_event.clone(), theme.accent_brand_subtle);
    element
        .drag_over::<DraggedEntry>(move |row, _, _, _| row.bg(tint))
        .drag_over::<DraggedPost>(move |row, _, _, _| row.bg(tint))
        .on_drop(move |dragged: &DraggedEntry, window, cx| moving(PublishEvent::Chain(ChainEvent::Move { from: dragged.index, to: at }), window, cx))
        .on_drop(move |dragged: &DraggedPost, window, cx| {
            let event = match &dragged.post {
                Some(post) => ChainEvent::DropPost { post: post.clone(), at },
                None => ChainEvent::AddAll,
            };
            adding(PublishEvent::Chain(event), window, cx)
        })
}

fn footer(view: &ArrangeView<'_>, on_event: &PublishAction, theme: &ThemeTokens) -> Div {
    let separator = Button::new(dev_ids::PUBLISH_ADD_SEPARATOR).outline().small().icon(LucideIcon::Minus.icon()).label(t!("publish.chain.add_separator").to_string()).on_click({
        let send = send(on_event, PublishEvent::Chain(ChainEvent::AddSeparator));
        move |_, window, cx| send(window, cx)
    });
    let interlude = Button::new(dev_ids::PUBLISH_ADD_INTERLUDE).outline().small().icon(LucideIcon::Feather.icon()).label(t!("publish.chain.add_interlude").to_string()).on_click({
        let send = send(on_event, PublishEvent::Chain(ChainEvent::AddInterlude));
        move |_, window, cx| send(window, cx)
    });
    let field = div().flex_1().min_w_0().child(Input::new(&view.interlude).small());
    div().w_full().flex().items_center().gap(theme.control_gap).pt(theme.spacing_sm).child(separator).child(field).child(interlude)
}

/// The Chain pane.
pub(super) fn render_chain(view: &ArrangeView<'_>, on_event: &PublishAction, theme: &ThemeTokens) -> impl IntoElement {
    let head = div().flex().items_center().gap(theme.control_gap).child(div().flex_1().text_size(theme.font_size_xs).font_weight(FontWeight::SEMIBOLD).text_color(theme.text_secondary).child(t!("publish.chain.title").to_string())).child(div().text_size(theme.font_size_2xs).text_color(theme.text_muted).child(t!("publish.chain.hint").to_string()));
    let body = if view.rows.is_empty() {
        let empty = ArtState::titled(Illustration::empty(EmptyKey::ChainEmpty), t!("publish.chain.empty.title").to_string(), t!("publish.chain.empty.hint").to_string());
        drop_target(div().id("publish-chain-empty").w_full().rounded(theme.radius_md).child(art_state(empty, theme).py(theme.section_gap)), 0, on_event, theme).into_any_element()
    } else {
        let depths: Vec<u8> = view.rows.iter().map(|row| row.depth).collect();
        let rows = view.rows.iter().map(|row| render_row(row, crate::domain::publish::chain_steps::step_targets(&depths, row.index), on_event, theme));
        let end = drop_target(div().id("publish-chain-end").w_full().h(theme.publish_indent).rounded(theme.radius_sm), view.rows.len(), on_event, theme);
        div().flex().flex_col().gap(theme.spacing_3xs).children(rows).child(end).into_any_element()
    };
    let list = div().dev_id(dev_ids::PUBLISH_CHAIN).flex_1().min_h_0().overflow_y_scroll().child(body);
    div().size_full().p(theme.spacing_sm).flex().flex_col().gap(theme.spacing_sm).child(head).child(list).child(footer(view, on_event, theme))
}
