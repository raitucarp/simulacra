//! Layout of the canvas screen: the toolbar, then the shelf beside the board. The board is
//! a painted surface (grid, groups, connections) under the cards and labels, with the type
//! picker, the connection inspector, the outline and the minimap floating over it.

use super::board::board_point;
use super::menus::{board_menu, card_menu};
use super::paint::BoardPaint;
use super::panel::{CanvasPanel, Gesture};
use super::shelf::DraggedPost;
use crate::ui::components::{DevId, KeyboardStop};
use crate::ui::keymap::CANVAS_KEY_CONTEXT;
use crate::ui::dev_ids;
use crate::ui::features::mind_graph::input::xy;
use crate::ui::features::mind_graph::viewport::Frame;
use crate::ui::menus::render_menu;
use gpui_kit::component::menu::ContextMenuExt;
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;
use std::rc::Rc;

/// Name of the canvas view in the dev render counter.
const STATS_NAME: &str = "Canvas";

impl CanvasPanel {
    /// A right press: where it was, and the card under it joins (or becomes) the selection.
    fn on_secondary_press(&mut self, event: &MouseDownEvent, _: &mut Window, cx: &mut Context<Self>) {
        let pos = xy(event.position);
        let Some(frame) = self.frame() else { return };
        self.context_at = board_point(self.view, &frame, pos);
        match self.card_at(pos) {
            Some(post) if !self.selection.contains(&post) => self.selection = vec![post],
            Some(_) => {}
            None => self.selection.clear(),
        }
        cx.notify();
    }

    /// A post dropped from the shelf lands under the pointer.
    fn drop_from_shelf(&mut self, dragged: &DraggedPost, window: &mut Window, cx: &mut Context<Self>) {
        let Some(frame) = self.frame() else { return };
        let at = board_point(self.view, &frame, xy(window.mouse_position()));
        if self.spec().is_some_and(|spec| !spec.holds(&dragged.post)) {
            self.place_at(dragged.post.clone(), at, cx);
        }
    }

    fn surface(&self) -> impl IntoElement {
        let frame_slot = Rc::clone(&self.frame);
        let paint = BoardPaint { spec: self.spec().cloned().unwrap_or_default(), links: self.all_links(), view: self.view, selected_link: self.link, gesture: self.gesture.clone(), guides: self.guides, theme: self.theme.clone() };
        canvas(
            move |bounds, window, _| {
                let frame = Frame::from(bounds);
                if frame_slot.get() != Some(frame) {
                    frame_slot.set(Some(frame));
                    window.refresh();
                }
            },
            move |bounds, (), window, _| paint.paint(&Frame::from(bounds), window),
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full()
    }

    fn render_board(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let frame = self.frame();
        let panel = cx.entity().downgrade();
        let cards = frame.map(|f| self.render_cards(&f, &panel)).unwrap_or_default();
        let (groups, links) = frame.map(|f| (self.render_group_labels(&f), self.render_link_labels(&f))).unwrap_or_default();
        let grabbing = matches!(self.gesture, Some(Gesture::Pan { .. }) | Some(Gesture::Move { moved: true, .. }));
        div()
            .dev_id(dev_ids::CANVAS_BOARD)
            .track_focus(&self.focus)
            .focus_ring(&self.theme) // P15: a tab stop
            .key_context(CANVAS_KEY_CONTEXT)
            .on_action(cx.listener(Self::on_canvas_key))
            .absolute()
            .size_full()
            .overflow_hidden()
            .bg(self.theme.bg_app)
            .map(|d| if grabbing { d.cursor_grabbing() } else if self.hovered.is_some() { d.cursor_pointer() } else { d.cursor_default() })
            .on_mouse_down(MouseButton::Left, cx.listener(Self::on_press))
            .on_mouse_down(MouseButton::Right, cx.listener(Self::on_secondary_press))
            .on_mouse_move(cx.listener(Self::on_move))
            .on_mouse_up(MouseButton::Left, cx.listener(Self::on_release))
            .on_mouse_up_out(MouseButton::Left, cx.listener(Self::on_release_out))
            .on_scroll(cx.listener(Self::on_scroll))
            .on_key_down(cx.listener(Self::on_key))
            .on_drop(cx.listener(Self::drop_from_shelf))
            .child(self.surface())
            .children(groups)
            .children(cards)
            .children(links)
            .context_menu(move |menu, window, cx| {
                let (on_card, frame) = panel.upgrade().map_or((false, false), |entity| (!entity.read(cx).selection.is_empty(), entity.read(cx).frame_selected()));
                let spec = if on_card { card_menu(&panel, frame) } else { board_menu(&panel) };
                render_menu(menu, &spec, window, cx)
            })
    }

    /// The board with what floats over it.
    fn render_stack(&self, cx: &mut Context<Self>) -> Div {
        let frame = self.frame();
        let picker = frame.and_then(|f| self.render_picker(&f, cx));
        div()
            .relative()
            .flex_1()
            .min_w_0()
            .h_full()
            .child(self.render_board(cx))
            .children(self.render_blank_hint())
            .children(self.render_outline(cx))
            .children(self.render_minimap(cx))
            .child(self.render_zoom_pill(cx))
            .children(picker)
            .children(self.render_inspector(cx))
    }
}

impl Render for CanvasPanel {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        crate::ui::render_stats::record(STATS_NAME);
        self.fit_once(cx);
        let body = if self.open().is_some() {
            div().flex_1().min_h_0().w_full().flex().children(self.render_shelf(cx)).child(self.render_stack(cx)).into_any_element()
        } else {
            div().flex_1().min_h_0().w_full().child(self.render_start(cx)).into_any_element()
        };
        div().dev_id(dev_ids::CANVAS).size_full().flex().flex_col().bg(self.theme.bg_app).child(self.render_toolbar(cx)).child(body)
    }
}
