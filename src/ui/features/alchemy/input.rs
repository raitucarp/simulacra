//! Pointer input on the bench: drag from an output to link (from a linked input to unhook),
//! drag nodes to move them, drag on empty bench to box-select (Alt or the middle button
//! pans), pull a link's knot into a reroute dot, wheel to zoom, right-click for menus.

use super::geometry::{boxed, hit, to_bench, Hit, Sizes};
use super::panel::{AlchemyPanel, Gesture};
use crate::ui::features::mind_graph::input::xy;
use crate::ui::features::mind_graph::viewport::wheel_factor;
use gpui_kit::*;

/// Pixel height of one wheel "line" for line-based scroll deltas.
const SCROLL_LINE_HEIGHT: f32 = 20.0;

impl AlchemyPanel {
    fn bench(&self, pos: (f32, f32)) -> Option<(f32, f32)> {
        self.frame().map(|frame| to_bench(self.view, &frame, pos))
    }

    pub(super) fn on_press(&mut self, event: &MouseDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        self.focus.focus(window, cx);
        self.close_menu(cx);
        let pos = xy(event.position);
        self.pointer = pos;
        let Some(point) = self.bench(pos) else { return };
        let found = hit(&self.spec, point, &Sizes::of(&self.theme));
        self.gesture = self.start(found, point, pos, event.modifiers, cx);
        cx.notify();
    }

    fn start(&mut self, found: Hit, point: (f32, f32), pos: (f32, f32), modifiers: Modifiers, cx: &mut Context<Self>) -> Option<Gesture> {
        let shift = modifiers.shift;
        match found {
            Hit::Socket { pin, output: true } => Some(Gesture::Link { from: pin, at: pos }),
            Hit::Socket { pin, output: false } => self.spec.link_into(pin.node, pin.port).map(|link| link.from).map(|from| {
                self.spec.unlink(pin);
                self.changed(cx);
                Gesture::Link { from, at: pos }
            }),
            Hit::Reroute(to, index) => Some(Gesture::Reroute { to, index }),
            Hit::Knot(to) => {
                self.spec.reroute(to, (point.0 as i32, point.1 as i32));
                let index = self.spec.links.iter().find(|l| l.to == to).and_then(|l| l.via.iter().position(|d| *d == (point.0 as i32, point.1 as i32)));
                index.map(|index| Gesture::Reroute { to, index })
            }
            Hit::Node(id) => {
                if shift && !self.selected.remove(&id) {
                    self.selected.insert(id);
                } else if !self.selected.contains(&id) {
                    self.selected = [id].into();
                }
                Some(Gesture::Move { last: point, moved: false })
            }
            Hit::Empty if modifiers.alt => Some(Gesture::Pan { origin: pos, pan: self.view.pan }),
            Hit::Empty => {
                if !shift {
                    self.selected.clear();
                }
                Some(Gesture::Select { origin: pos, at: pos })
            }
        }
    }

    pub(super) fn on_press_middle(&mut self, event: &MouseDownEvent, _: &mut Window, _: &mut Context<Self>) {
        self.gesture = Some(Gesture::Pan { origin: xy(event.position), pan: self.view.pan });
    }

    pub(super) fn on_move(&mut self, event: &MouseMoveEvent, _: &mut Window, cx: &mut Context<Self>) {
        let pos = xy(event.position);
        self.pointer = pos;
        let Some(gesture) = self.gesture else { return };
        if event.pressed_button.is_none() {
            self.gesture = None;
            return cx.notify();
        }
        let point = self.bench(pos).unwrap_or_default();
        self.gesture = Some(match gesture {
            Gesture::Pan { origin, pan } => {
                self.view.pan = (pan.0 + pos.0 - origin.0, pan.1 + pos.1 - origin.1);
                gesture
            }
            Gesture::Move { last, moved } => {
                let delta = ((point.0 - last.0).trunc(), (point.1 - last.1).trunc());
                let ids: Vec<_> = self.selected.iter().copied().collect();
                self.spec.shift(&ids, (delta.0 as i32, delta.1 as i32));
                Gesture::Move { last: (last.0 + delta.0, last.1 + delta.1), moved: moved || delta != (0.0, 0.0) }
            }
            Gesture::Link { from, .. } => Gesture::Link { from, at: pos },
            Gesture::Select { origin, .. } => Gesture::Select { origin, at: pos },
            Gesture::Reroute { to, index } => {
                if let Some(dot) = self.spec.links.iter_mut().find(|l| l.to == to).and_then(|l| l.via.get_mut(index)) {
                    *dot = (point.0 as i32, point.1 as i32);
                }
                gesture
            }
        });
        cx.notify();
    }

    pub(super) fn on_release(&mut self, event: &MouseUpEvent, _: &mut Window, cx: &mut Context<Self>) {
        let Some(gesture) = self.gesture.take() else { return };
        let pos = xy(event.position);
        let sizes = Sizes::of(&self.theme);
        match gesture {
            Gesture::Link { from, .. } => {
                if let Some(Hit::Socket { pin, output: false }) = self.bench(pos).map(|point| hit(&self.spec, point, &sizes)) {
                    self.link(from, pin, cx);
                }
            }
            Gesture::Select { origin, at } => {
                if let (Some(a), Some(b)) = (self.bench(origin), self.bench(at)) {
                    self.selected.extend(boxed(&self.spec, a, b, &sizes));
                }
            }
            Gesture::Move { moved: true, .. } | Gesture::Reroute { .. } => self.changed(cx),
            Gesture::Move { .. } | Gesture::Pan { .. } => {}
        }
        cx.notify();
    }

    pub(super) fn on_scroll(&mut self, event: &ScrollEvent, _: &mut Window, cx: &mut Context<Self>) {
        let Some(frame) = self.frame() else { return };
        let delta = event.delta.pixel_delta(px(SCROLL_LINE_HEIGHT)).y.as_f32();
        self.view.zoom_at(&frame, super::geometry::fit(&frame), xy(event.position), wheel_factor(delta));
        cx.notify();
    }

    /// A right press opens the node's menu over a node, else the Add menu.
    pub(super) fn on_secondary_press(&mut self, event: &MouseDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let pos = xy(event.position);
        self.pointer = pos;
        let Some(point) = self.bench(pos) else { return };
        match hit(&self.spec, point, &Sizes::of(&self.theme)) {
            Hit::Node(id) => {
                if !self.selected.contains(&id) {
                    self.selected = [id].into();
                }
                self.open_node_menu(pos, window, cx);
            }
            _ => self.open_add(pos, window, cx),
        }
    }
}
