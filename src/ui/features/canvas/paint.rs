//! Painting the board under the cards: the dot grid, the groups' washes, the connections and
//! what a gesture shows (the selection box, the line being drawn, alignment guides). The
//! paint works on a snapshot of the panel, taken each frame.

use super::board::{screen_rect, to_screen};
use super::panel::Gesture;
use crate::domain::canvas::geometry::GRID;
use crate::domain::canvas::layout::Guides;
use crate::domain::canvas::{CanvasSpec, Connection};
use crate::theme::{tint_colors, ThemeTokens};
use crate::ui::features::insights::chart::paint::StrokeBatch;
use crate::ui::features::mind_graph::viewport::{Frame, Viewport};
use gpui_kit::{fill, point, px, size, Bounds, Rgba, Window};

/// Closest the dots of the grid get, in pixels (zoomed out, every fifth line shows).
const MIN_DOT_STEP: f32 = 28.0;
const COARSER: i32 = 5;

/// `colour` with its alpha scaled.
pub(super) fn faded(colour: Rgba, opacity: f32) -> Rgba {
    Rgba { a: colour.a * opacity, ..colour }
}

/// One frame of the board.
pub(super) struct BoardPaint {
    pub spec: CanvasSpec,
    pub links: Vec<Connection>,
    pub view: Viewport,
    pub selected_link: Option<u32>,
    pub gesture: Option<Gesture>,
    pub guides: Guides,
    pub theme: ThemeTokens,
}

impl BoardPaint {
    pub fn paint(&self, frame: &Frame, window: &mut Window) {
        self.paint_grid(frame, window);
        self.paint_groups(frame, window);
        self.paint_links(frame, window);
        self.paint_gesture(frame, window);
    }

    fn paint_grid(&self, frame: &Frame, window: &mut Window) {
        let mut step = GRID;
        while (step as f32 * self.view.zoom) < MIN_DOT_STEP {
            step *= COARSER;
        }
        let shown = super::board::visible(self.view, frame);
        let (dot, colour) = (self.theme.canvas_grid_dot.as_f32(), self.theme.border);
        let (first_x, first_y) = (shown.x.div_euclid(step) * step, shown.y.div_euclid(step) * step);
        for x in (first_x..=shown.right()).step_by(step as usize) {
            for y in (first_y..=shown.bottom()).step_by(step as usize) {
                let (sx, sy) = to_screen(self.view, frame, (x as f32, y as f32));
                window.paint_quad(fill(Bounds::new(point(px(sx), px(sy)), size(px(dot), px(dot))), colour));
            }
        }
    }

    fn paint_groups(&self, frame: &Frame, window: &mut Window) {
        let opacity = self.theme.canvas_group_fill_opacity;
        for group in &self.spec.groups {
            let (x, y, w, h) = screen_rect(self.view, frame, &group.rect);
            let (wash, edge) = group.tint.map_or((self.theme.bg_card, self.theme.border), |tint| {
                let colours = tint_colors(tint, &self.theme);
                (colours.background, colours.border)
            });
            let quad = fill(Bounds::new(point(px(x), px(y)), size(px(w), px(h))), faded(wash, opacity)).corner_radii(self.theme.radius_lg).border_widths(self.theme.border_width_hairline).border_color(edge);
            window.paint_quad(quad);
        }
    }

    fn paint_gesture(&self, frame: &Frame, window: &mut Window) {
        let accent = self.theme.accent_brand;
        match &self.gesture {
            Some(Gesture::Lasso { origin, to }) => {
                let (x, y) = (origin.0.min(to.0), origin.1.min(to.1));
                let bounds = Bounds::new(point(px(x), px(y)), size(px((origin.0 - to.0).abs()), px((origin.1 - to.1).abs())));
                window.paint_quad(fill(bounds, faded(accent, self.theme.canvas_group_fill_opacity)).border_widths(self.theme.border_width_hairline).border_color(accent));
            }
            Some(Gesture::Connect { from, to }) => {
                let Some(item) = self.spec.item(from) else { return };
                let (x, y, w, h) = screen_rect(self.view, frame, &item.rect());
                let mut line = StrokeBatch::new(self.theme.canvas_link_regular, accent);
                line.line((x + w, y + h / 2.0), *to, window);
                line.finish(window);
            }
            _ => self.paint_guides(frame, window),
        }
    }

    fn paint_guides(&self, frame: &Frame, window: &mut Window) {
        let mut lines = StrokeBatch::new(self.theme.border_width_hairline, self.theme.accent_brand);
        if let Some(bx) = self.guides.vertical {
            let (sx, _) = to_screen(self.view, frame, (bx as f32, 0.0));
            lines.line((sx, frame.y), (sx, frame.y + frame.height), window);
        }
        if let Some(by) = self.guides.horizontal {
            let (_, sy) = to_screen(self.view, frame, (0.0, by as f32));
            lines.line((frame.x, sy), (frame.x + frame.width, sy), window);
        }
        lines.finish(window);
    }
}
