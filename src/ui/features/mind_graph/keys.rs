//! P15 (U-26): the Mind Graph from the keyboard. The canvas is a tab stop; the arrows go to
//! the nearest node that way (the best-linked node first), Enter opens it, Escape lets go,
//! Shift and the arrows pan, and Ctrl+= / Ctrl+- / Ctrl+0 zoom in, out and back.

use super::panel::{MindGraphEvent, MindGraphPanel};
use super::viewport::{Viewport, KEY_ZOOM_STEP};
use crate::domain::graph::layout::LayoutPoint;
use crate::ui::keymap::{Dir, ReachKey};
use gpui_kit::{Context, Window};

/// Share of the canvas one Shift+arrow pans.
const PAN_SHARE: f32 = 0.1;
/// How much sideways distance weighs against distance along the arrow, so a node straight
/// ahead wins over a nearer one off to the side.
const SIDEWAYS_WEIGHT: f32 = 2.0;

/// The node to go to from `from` towards `dir` among `points`: the one ahead with the least
/// distance along the arrow plus weighted sideways distance; `None` when nothing lies ahead.
pub(crate) fn nearest_toward(points: &[LayoutPoint], from: usize, dir: Dir) -> Option<usize> {
    let origin = points.get(from)?;
    let (ax, ay) = dir.delta();
    let score = |p: &LayoutPoint| {
        let (dx, dy) = (p.x - origin.x, p.y - origin.y);
        let along = dx * ax as f32 + dy * ay as f32;
        let sideways = (dx * ay as f32 - dy * ax as f32).abs();
        (along > 0.0).then_some(along + sideways * SIDEWAYS_WEIGHT)
    };
    points.iter().enumerate().filter(|(i, _)| *i != from).filter_map(|(i, p)| score(p).map(|s| (i, s))).min_by(|a, b| a.1.total_cmp(&b.1)).map(|(i, _)| i)
}

/// Where the keyboard starts in a graph with nothing chosen: the best-linked node.
pub(crate) fn starting_node(degrees: &[usize]) -> Option<usize> {
    degrees.iter().enumerate().max_by_key(|(i, degree)| (**degree, std::cmp::Reverse(*i))).map(|(i, _)| i)
}

impl MindGraphPanel {
    /// The canvas's keys; any other key goes on to the shell.
    pub(super) fn on_graph_key(&mut self, key: ReachKey, _: &mut Window, cx: &mut Context<Self>) {
        match key {
            ReachKey::Graph(dir) => self.step_toward(dir, cx),
            ReachKey::GraphPan(dir) => self.pan_by(dir),
            ReachKey::GraphOpen if self.selected.is_some() => self.open_selected(cx),
            ReachKey::GraphClear if self.selected.is_some() => self.selected = None,
            ReachKey::ZoomIn => self.zoom_centred(KEY_ZOOM_STEP),
            ReachKey::ZoomOut => self.zoom_centred(KEY_ZOOM_STEP.recip()),
            ReachKey::ZoomReset => self.view = Viewport::default(),
            _ => return cx.propagate(),
        }
        cx.notify();
    }

    /// Chooses the next node towards `dir` (as a click would) and keeps it on screen.
    fn step_toward(&mut self, dir: Dir, cx: &mut Context<Self>) {
        let next = match self.selected_index() {
            Some(at) => nearest_toward(self.scene.layout.positions(), at, dir),
            None => starting_node(&self.scene.degrees),
        };
        let Some(next) = next else { return };
        let node = self.scene.model.nodes()[next].node.clone();
        self.selected = Some(node.clone());
        cx.emit(MindGraphEvent::Select(node));
        self.keep_in_view(next);
    }

    /// Centres the view on node `index` when it lies outside the canvas.
    fn keep_in_view(&mut self, index: usize) {
        let (Some(frame), Some(point)) = (self.frame.get(), self.scene.layout.positions().get(index).copied()) else { return };
        let (x, y) = self.view.to_screen(&frame, self.fit(), point);
        let inside = x >= frame.x && x <= frame.x + frame.width && y >= frame.y && y <= frame.y + frame.height;
        if !inside {
            let centre = (frame.x + frame.width / 2.0, frame.y + frame.height / 2.0);
            self.view.pan = (self.view.pan.0 + centre.0 - x, self.view.pan.1 + centre.1 - y);
        }
    }

    /// Moves the view a tenth of the canvas towards `dir` (what lies that way comes in).
    fn pan_by(&mut self, dir: Dir) {
        let Some(frame) = self.frame.get() else { return };
        let (dx, dy) = dir.delta();
        self.view.pan = (self.view.pan.0 - dx as f32 * frame.width * PAN_SHARE, self.view.pan.1 - dy as f32 * frame.height * PAN_SHARE);
    }

    /// Zooms by `factor` around the middle of the canvas.
    fn zoom_centred(&mut self, factor: f32) {
        let Some(frame) = self.frame.get() else { return };
        let centre = (frame.x + frame.width / 2.0, frame.y + frame.height / 2.0);
        self.view.zoom_at(&frame, self.fit(), centre, factor);
    }
}
