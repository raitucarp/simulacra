//! Where things are on screen: zoom to fit or to the selection, what lies under the pointer
//! (a card, its connection handle, a connection) and the screen path of each connection.

use super::board::{board_point, fitted, screen_rect};
use super::link_geometry::{anchor, distance, resolve, route, Pt};
use super::panel::CanvasPanel;
use crate::domain::canvas::{derived_links, BoardRect, CanvasItem, CanvasSpec, Connection};
use crate::domain::PostId;
use crate::ui::features::mind_graph::viewport::{Frame, Viewport};
use gpui_kit::Context;

/// The screen path of `link` on `spec` (`None` when an end is missing).
pub(super) fn link_path(spec: &CanvasSpec, view: Viewport, frame: &Frame, link: &Connection) -> Option<Vec<Pt>> {
    let (a, b) = (spec.item(&link.from.post)?.rect(), spec.item(&link.to.post)?.rect());
    let (side_a, side_b) = (resolve(link.from.side, &a, &b), resolve(link.to.side, &b, &a));
    let (ra, rb) = (screen_rect(view, frame, &a), screen_rect(view, frame, &b));
    Some(route(anchor(ra, side_a), side_a, anchor(rb, side_b), side_b, link.routing))
}

/// Pixels kept between fitted content and the frame's edge.
const FIT_MARGIN: f32 = 48.0;

impl CanvasPanel {
    pub(super) fn frame(&self) -> Option<Frame> {
        self.frame.get()
    }

    /// Shows `bounds` whole.
    pub(super) fn zoom_to(&mut self, bounds: Option<BoardRect>, cx: &mut Context<Self>) {
        if let (Some(frame), Some(bounds)) = (self.frame(), bounds) {
            self.view = fitted(&frame, &bounds, FIT_MARGIN);
            cx.notify();
        }
    }

    pub(super) fn zoom_to_fit(&mut self, cx: &mut Context<Self>) {
        let bounds = self.spec().and_then(|spec| spec.bounds());
        self.zoom_to(bounds, cx);
    }

    pub(super) fn zoom_to_selection(&mut self, cx: &mut Context<Self>) {
        let bounds = self.spec().and_then(|spec| spec.bounds_of(&self.selection));
        self.zoom_to(bounds.or_else(|| self.spec().and_then(|spec| spec.bounds())), cx);
    }

    /// Fits a canvas the first time it is shown (once the frame is known).
    pub(super) fn fit_once(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.canvas_id().cloned() else { return };
        if self.fitted.as_ref() != Some(&id) && self.frame().is_some() {
            self.fitted = Some(id);
            self.zoom_to_fit(cx);
        }
    }

    /// The card under a window position.
    pub(super) fn card_at(&self, pos: Pt) -> Option<PostId> {
        let (frame, spec) = (self.frame()?, self.spec()?);
        spec.post_at(board_point(self.view, &frame, pos)).cloned()
    }

    /// The card whose connection handle (the dot on its right edge) is under `pos`.
    pub(super) fn handle_at(&self, pos: Pt) -> Option<PostId> {
        let (frame, spec) = (self.frame()?, self.spec()?);
        let reach = self.theme.canvas_handle_size.as_f32();
        let shown = |item: &&CanvasItem| self.selection.contains(&item.post) || self.hovered.as_ref() == Some(&item.post);
        spec.items.iter().rev().filter(shown).find(|item| {
            let (x, y, w, h) = screen_rect(self.view, &frame, &item.rect());
            (pos.0 - (x + w)).hypot(pos.1 - (y + h / 2.0)) <= reach
        }).map(|item| item.post.clone())
    }

    /// The stored connections followed by those drawn from post properties.
    pub(super) fn all_links(&self) -> Vec<Connection> {
        let Some(spec) = self.spec() else { return Vec::new() };
        spec.links.iter().cloned().chain(derived_links(spec, &self.data.properties)).collect()
    }

    /// The screen path of `link` (`None` when an end is missing).
    pub(super) fn link_points(&self, link: &Connection, frame: &Frame) -> Option<Vec<Pt>> {
        link_path(self.spec()?, self.view, frame, link)
    }

    /// The stored connection nearest `pos`, within the hit slop.
    pub(super) fn link_at(&self, pos: Pt) -> Option<u32> {
        let frame = self.frame()?;
        let slop = self.theme.canvas_hit_slop.as_f32();
        self.spec()?.links.iter().filter_map(|link| self.link_points(link, &frame).map(|points| (link.id, distance(pos, &points)))).filter(|(_, d)| *d <= slop).min_by(|a, b| a.1.total_cmp(&b.1)).map(|(id, _)| id)
    }

    /// The board point in the middle of the screen.
    pub(super) fn centre_point(&self) -> (i32, i32) {
        self.frame().map_or((0, 0), |frame| board_point(self.view, &frame, (frame.x + frame.width / 2.0, frame.y + frame.height / 2.0)))
    }
}
