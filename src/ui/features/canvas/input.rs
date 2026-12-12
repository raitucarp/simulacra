//! Pointer input on the board, on the Mind Graph's input conventions (click slop, wheel
//! zoom, double click): drag a card (and the rest of the selection) to move it, drag a card's
//! handle onto another to connect them, drag the board to pan, Shift-drag to select a box.

use super::board::{board_point, fit, to_board};
use super::panel::{CanvasPanel, Gesture, Pending};
use crate::domain::canvas::BoardRect;
use crate::ui::features::mind_graph::input::{xy, CLICK_SLOP, DOUBLE_CLICK, SCROLL_LINE_HEIGHT};
use crate::ui::features::mind_graph::viewport::wheel_factor;
use gpui_kit::*;

impl CanvasPanel {
    pub(super) fn on_press(&mut self, event: &MouseDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        window.focus(&self.focus, cx);
        let pos = xy(event.position);
        self.pending = None;
        self.gesture = if let Some(from) = self.handle_at(pos) {
            Some(Gesture::Connect { from, to: pos })
        } else if let Some(post) = self.card_at(pos) {
            self.press_card(post, event.modifiers.shift, pos)
        } else if let Some(id) = self.link_at(pos) {
            self.select_link(id, window, cx);
            None
        } else {
            self.link = None;
            if event.modifiers.shift {
                Some(Gesture::Lasso { origin: pos, to: pos })
            } else {
                self.selection.clear();
                Some(Gesture::Pan { origin: pos, pan: self.view.pan })
            }
        };
        cx.notify();
    }

    /// Selects `post` (Shift adds or removes it) and starts moving the selection.
    fn press_card(&mut self, post: crate::domain::PostId, shift: bool, pos: (f32, f32)) -> Option<Gesture> {
        self.link = None;
        match (shift, self.selection.contains(&post)) {
            (true, true) => self.selection.retain(|p| p != &post),
            (true, false) => self.selection.push(post),
            (false, false) => self.selection = vec![post],
            (false, true) => {}
        }
        let (spec, frame) = (self.spec()?, self.frame()?);
        let start = self.selection.iter().filter_map(|p| spec.item(p).map(|item| (p.clone(), (item.x, item.y)))).collect();
        Some(Gesture::Move { origin: to_board(self.view, &frame, pos), start, moved: false })
    }

    pub(super) fn on_move(&mut self, event: &MouseMoveEvent, _: &mut Window, cx: &mut Context<Self>) {
        let pos = xy(event.position);
        if event.pressed_button != Some(MouseButton::Left) {
            let hovered = self.card_at(pos);
            if hovered != self.hovered {
                self.hovered = hovered;
                cx.notify();
            }
            return;
        }
        match self.gesture.clone() {
            Some(Gesture::Pan { origin, pan }) => self.view.pan = (pan.0 + pos.0 - origin.0, pan.1 + pos.1 - origin.1),
            Some(Gesture::Move { origin, start, moved }) => self.drag_cards(origin, start, moved, pos),
            Some(Gesture::Lasso { origin, .. }) => self.gesture = Some(Gesture::Lasso { origin, to: pos }),
            Some(Gesture::Connect { from, .. }) => self.gesture = Some(Gesture::Connect { from, to: pos }),
            None => return,
        }
        cx.notify();
    }

    /// Moves the dragged cards with the pointer, showing the guides of the first one.
    fn drag_cards(&mut self, origin: (f32, f32), start: Vec<(crate::domain::PostId, (i32, i32))>, moved: bool, pos: (f32, f32)) {
        let Some(frame) = self.frame() else { return };
        let now = to_board(self.view, &frame, pos);
        let (dx, dy) = ((now.0 - origin.0).round() as i32, (now.1 - origin.1).round() as i32);
        let moved = moved || (dx as f32 * self.view.zoom).hypot(dy as f32 * self.view.zoom) > CLICK_SLOP;
        if let Some(canvas) = self.data.canvas.as_mut().filter(|_| moved) {
            for (post, (x, y)) in &start {
                if let Some(item) = canvas.spec.item_mut(post) {
                    (item.x, item.y) = (x + dx, y + dy);
                }
            }
        }
        self.guides = self.settled(&start).map(|(_, guides)| guides).unwrap_or_default();
        self.gesture = Some(Gesture::Move { origin, start, moved });
    }

    /// Where the first dragged card lands (lined up or on the grid) and its guides.
    fn settled(&self, start: &[(crate::domain::PostId, (i32, i32))]) -> Option<((i32, i32), crate::domain::canvas::layout::Guides)> {
        let spec = self.spec()?;
        let lead = spec.item(&start.first()?.0)?.rect();
        let others: Vec<BoardRect> = spec.items.iter().filter(|item| !start.iter().any(|(p, _)| p == &item.post)).map(|item| item.rect()).collect();
        let reach = (self.theme.canvas_snap_reach.as_f32() / self.view.zoom).round() as i32;
        let grid = if self.aids.snap { crate::domain::canvas::geometry::GRID } else { 1 };
        let reach = if self.aids.snap { reach } else { 0 };
        Some(crate::domain::canvas::layout::settle(&lead, &others, reach, grid))
    }

    pub(super) fn on_release(&mut self, event: &MouseUpEvent, _: &mut Window, cx: &mut Context<Self>) {
        let pos = xy(event.position);
        match self.gesture.take() {
            Some(Gesture::Move { start, moved: true, .. }) => self.drop_cards(&start, cx),
            Some(Gesture::Move { .. }) if event.click_count >= DOUBLE_CLICK => {
                if let Some(post) = self.card_at(pos) {
                    cx.emit(super::frame_node::open_event(&self.data, post));
                }
            }
            Some(Gesture::Lasso { origin, to }) => self.select_box(origin, to),
            Some(Gesture::Connect { from, to }) => {
                if let Some(target) = self.card_at(to).filter(|target| target != &from) {
                    self.pending = Some(Pending { from, to: target, at: to });
                }
            }
            _ => {}
        }
        self.guides = Default::default();
        cx.notify();
    }

    /// Lines the dragged cards up (or snaps them) and keeps the board.
    fn drop_cards(&mut self, start: &[(crate::domain::PostId, (i32, i32))], cx: &mut Context<Self>) {
        let Some(((x, y), _)) = self.settled(start) else { return };
        let Some(lead) = start.first().and_then(|(post, _)| self.spec()?.item(post)).map(|item| (item.x, item.y)) else { return };
        let shift = (x - lead.0, y - lead.1);
        let posts: Vec<_> = start.iter().map(|(post, _)| post.clone()).collect();
        self.edit_dragged(start, cx, |spec| spec.shift(&posts, shift));
    }

    fn select_box(&mut self, a: (f32, f32), b: (f32, f32)) {
        let (Some(frame), Some(spec)) = (self.frame(), self.spec()) else { return };
        let area = BoardRect::spanning(board_point(self.view, &frame, a), board_point(self.view, &frame, b));
        for post in spec.posts_in(&area) {
            if !self.selection.contains(&post) {
                self.selection.push(post);
            }
        }
    }

    pub(super) fn on_release_out(&mut self, _: &MouseUpEvent, _: &mut Window, cx: &mut Context<Self>) {
        self.gesture = None;
        self.guides = Default::default();
        cx.notify();
    }

    pub(super) fn on_scroll(&mut self, event: &ScrollEvent, _: &mut Window, cx: &mut Context<Self>) {
        let Some(frame) = self.frame() else { return };
        let delta = event.delta.pixel_delta(px(SCROLL_LINE_HEIGHT)).y.as_f32();
        self.view.zoom_at(&frame, fit(&frame), xy(event.position), wheel_factor(delta));
        cx.notify();
    }
}
