//! What the bench paints under its nodes: the grid, the links (bezier curves in their
//! socket's colour, through reroute dots, a knot in the middle of each), the link being
//! dragged, the box being selected, and the minimap in the corner.

use super::geometry::{knot, link_ends, socket_at, to_screen, Sizes};
use super::icons::socket_color;
use super::panel::Gesture;
use crate::domain::alchemy::{AlchemySpec, Pin};
use crate::theme::ThemeTokens;
use crate::ui::features::insights::chart::paint::{dot, to_point};
use crate::ui::features::mind_graph::viewport::{Frame, Viewport};
use gpui_kit::*;

/// Grid steps closer than this many pixels are skipped (too dense to read).
const MIN_GRID_PIXELS: f32 = 8.0;
/// How far a link's curve leaves its socket sideways, in bench units, at least.
const LINK_REACH: f32 = 48.0;
const HALF: f32 = 2.0;

/// One frame of the bench.
pub struct BenchPainter<'a> {
    pub spec: &'a AlchemySpec,
    pub view: Viewport,
    pub frame: Frame,
    pub theme: &'a ThemeTokens,
    pub gesture: Option<Gesture>,
}

fn faded(color: Rgba, opacity: f32) -> Rgba {
    Rgba { a: color.a * opacity, ..color }
}

impl BenchPainter<'_> {
    fn screen(&self, point: (f32, f32)) -> (f32, f32) {
        to_screen(self.view, &self.frame, point)
    }

    pub fn paint(&self, window: &mut Window) {
        self.paint_grid(window);
        self.paint_links(window);
        self.paint_gesture(window);
        super::minimap::paint_minimap(self, window);
    }

    fn paint_grid(&self, window: &mut Window) {
        let step = self.theme.alchemy_grid_step.as_f32() * self.view.zoom;
        if step < MIN_GRID_PIXELS {
            return;
        }
        let origin = self.screen((0.0, 0.0));
        let (start_x, start_y) = (self.frame.x + (origin.0 - self.frame.x).rem_euclid(step), self.frame.y + (origin.1 - self.frame.y).rem_euclid(step));
        let (colour, radius) = (self.theme.border_subtle, self.theme.border_width_threadline.as_f32());
        let mut y = start_y;
        while y < self.frame.y + self.frame.height {
            let mut x = start_x;
            while x < self.frame.x + self.frame.width {
                dot(window, (x, y), radius, colour, None);
                x += step;
            }
            y += step;
        }
    }

    /// A horizontal-tangent bezier from `a` to `b` (window pixels).
    fn curve(&self, builder: &mut PathBuilder, a: (f32, f32), b: (f32, f32)) {
        let reach = ((b.0 - a.0).abs() / HALF).max(LINK_REACH * self.view.zoom);
        builder.move_to(to_point(a));
        builder.cubic_bezier_to(to_point(b), to_point((a.0 + reach, a.1)), to_point((b.0 - reach, b.1)));
    }

    fn stroke(&self, points: &[(f32, f32)], colour: Rgba, window: &mut Window) {
        let mut builder = PathBuilder::stroke(px(self.theme.alchemy_link_width.as_f32() * self.view.zoom.max(HALF.recip())));
        for pair in points.windows(2) {
            self.curve(&mut builder, pair[0], pair[1]);
        }
        if let Ok(path) = builder.build() {
            window.paint_path(path, colour);
        }
    }

    fn paint_links(&self, window: &mut Window) {
        let sizes = Sizes::of(self.theme);
        let dot_radius = self.theme.alchemy_reroute_size.as_f32() * self.view.zoom / HALF;
        for link in &self.spec.links {
            let Some((from, to)) = link_ends(self.spec, link.from, link.to, &sizes) else { continue };
            let mut colour = self.socket_colour(link.from);
            if self.spec.node(link.from.node).is_some_and(|n| n.muted) {
                colour = faded(colour, self.theme.graph_dim_opacity);
            }
            let mut points: Vec<(f32, f32)> = vec![self.screen(from)];
            points.extend(link.via.iter().map(|dot| self.screen((dot.0 as f32, dot.1 as f32))));
            points.push(self.screen(to));
            self.stroke(&points, colour, window);
            for via in &points[1..points.len() - 1] {
                dot(window, *via, dot_radius, colour, Some((self.theme.border_width_hairline, self.theme.bg_card)));
            }
            let last = link.via.last().map(|d| (d.0 as f32, d.1 as f32)).unwrap_or(from);
            dot(window, self.screen(knot(last, to)), dot_radius / HALF, faded(colour, self.theme.graph_dim_opacity), None);
        }
    }

    fn socket_colour(&self, pin: Pin) -> Rgba {
        let ty = self.spec.node(pin.node).and_then(|n| n.kind.outputs().get(usize::from(pin.port))).map(|port| port.ty);
        ty.map_or(self.theme.graph_edge, |ty| socket_color(ty, self.theme))
    }

    fn paint_gesture(&self, window: &mut Window) {
        match self.gesture {
            Some(Gesture::Link { from, at }) => {
                let Some(node) = self.spec.node(from.node) else { return };
                let start = self.screen(socket_at(node, from.port, true, &Sizes::of(self.theme)));
                self.stroke(&[start, at], self.socket_colour(from), window);
            }
            Some(Gesture::Select { origin, at }) => {
                let (x, y) = (origin.0.min(at.0), origin.1.min(at.1));
                let bounds = Bounds::new(point(px(x), px(y)), size(px((origin.0 - at.0).abs()), px((origin.1 - at.1).abs())));
                window.paint_quad(fill(bounds, faded(self.theme.selection, self.theme.graph_dim_opacity)).border_widths(self.theme.border_width_hairline).border_color(self.theme.accent_brand));
            }
            _ => {}
        }
    }
}
