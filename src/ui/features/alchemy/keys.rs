//! The bench's keys and menus: Shift+A opens the Add menu at the pointer, Delete (or X)
//! deletes, M mutes, B bypasses, Ctrl+D duplicates, Ctrl+G groups, Home fits the view,
//! Escape closes the menu or clears the selection.

use super::add_menu::{add_spec, node_spec, Addable};
use super::geometry::to_bench;
use super::panel::AlchemyPanel;
use crate::domain::alchemy::NodeKind;
use gpui_kit::*;
use std::rc::Rc;

impl AlchemyPanel {
    pub(super) fn on_key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let keys = &event.keystroke;
        let (ctrl, shift) = (keys.modifiers.control || keys.modifiers.platform, keys.modifiers.shift);
        match keys.key.as_str() {
            "a" if shift && !ctrl => self.open_add(self.pointer, window, cx),
            "escape" => {
                if self.adding.is_some() || self.menu.is_open() {
                    self.close_menu(cx);
                } else {
                    self.selected.clear();
                    cx.notify();
                }
            }
            "delete" | "backspace" | "x" if !ctrl && self.adding.is_none() => self.delete_selected(cx),
            "m" if !ctrl && self.adding.is_none() => self.toggle_selected(false, cx),
            "b" if !ctrl && self.adding.is_none() => self.toggle_selected(true, cx),
            "d" if ctrl => self.duplicate_selected(cx),
            "g" if ctrl => self.group_selected(cx),
            "home" => self.fit_view(cx),
            _ => return,
        }
        cx.stop_propagation();
    }

    /// Opens the Add menu at window point `pos`; picked nodes land there.
    pub(super) fn open_add(&mut self, pos: (f32, f32), window: &mut Window, cx: &mut Context<Self>) {
        let Some(frame) = self.frame() else { return };
        self.adding = Some(to_bench(self.view, &frame, pos));
        self.menu_at = Some(pos);
        self.search.update(cx, |input, cx| input.set_value("", window, cx));
        let panel = cx.entity().downgrade();
        let pick: Rc<dyn Fn(Addable, &mut Window, &mut App)> = Rc::new(move |what, _, cx| {
            let _ = panel.update(cx, |this, cx| this.pick(what, cx));
        });
        self.menu.open(add_spec(pick), window, cx, |this, _, cx| {
            this.menu.close();
            cx.notify();
        });
        self.search.focus_handle(cx).focus(window, cx);
        cx.notify();
    }

    /// Opens the selection's menu at window point `pos`.
    pub(super) fn open_node_menu(&mut self, pos: (f32, f32), window: &mut Window, cx: &mut Context<Self>) {
        self.adding = None;
        self.menu_at = Some(pos);
        self.menu.open(node_spec(cx.entity().downgrade()), window, cx, |this, _, cx| {
            this.menu.close();
            cx.notify();
        });
        cx.notify();
    }

    /// Adds what the Add menu or its search picked.
    pub(super) fn pick(&mut self, what: Addable, cx: &mut Context<Self>) {
        let at = self.adding.unwrap_or_default();
        self.close_menu(cx);
        match what {
            Addable::Kind(kind) => self.add_node(kind, None, at, cx),
            Addable::Operator(key) => self.add_node(NodeKind::Transmute, Some(key), at, cx),
        }
    }

    pub(super) fn close_menu(&mut self, cx: &mut Context<Self>) {
        self.menu.close();
        (self.adding, self.menu_at) = (None, None);
        cx.notify();
    }

    /// Frames every node.
    pub(super) fn fit_view(&mut self, cx: &mut Context<Self>) {
        let (Some(frame), Some(first)) = (self.frame(), self.spec.nodes.first()) else { return };
        let sizes = super::geometry::Sizes::of(&self.theme);
        let (lo, hi) = self.spec.nodes.iter().map(|n| super::geometry::node_box(n, &sizes)).fold(((first.at.0 as f32, first.at.1 as f32), (first.at.0 as f32, first.at.1 as f32)), |(lo, hi), ((x, y), (w, h))| ((lo.0.min(x), lo.1.min(y)), (hi.0.max(x + w), hi.1.max(y + h))));
        let margin = self.theme.spacing_xl.as_f32() * 2.0;
        let zoom = ((frame.width - margin) / (hi.0 - lo.0).max(1.0)).min((frame.height - margin) / (hi.1 - lo.1).max(1.0));
        self.view.zoom = zoom.clamp(crate::ui::features::mind_graph::viewport::ZOOM_MIN, 1.0);
        let centre = ((lo.0 + hi.0) / 2.0, (lo.1 + hi.1) / 2.0);
        self.view.pan = (0.0, 0.0);
        let at = super::geometry::to_screen(self.view, &frame, centre);
        self.view.pan = (frame.x + frame.width / 2.0 - at.0, frame.y + frame.height / 2.0 - at.1);
        cx.notify();
    }
}
