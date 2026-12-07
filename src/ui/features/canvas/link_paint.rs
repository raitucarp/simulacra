//! Painting connections: each in its type's colour, thickness and dash pattern, with
//! arrowheads for its direction; the selected one in the accent colour.

use super::link_geometry::{arrow_head, dashes, Pt};
use super::paint::BoardPaint;
use super::view_ops::link_path;
use crate::domain::canvas::{Connection, Dash, Direction, Weight};
use crate::theme::{tint_colors, ThemeTokens};
use crate::ui::features::insights::chart::paint::{polygon, StrokeBatch};
use crate::ui::features::mind_graph::viewport::Frame;
use gpui_kit::{Pixels, Rgba, Window};

/// Gap of a dashed line as a share of its dash; dots are as long as the line is thick and
/// spaced by twice that.
const DASH_GAP: f32 = 0.75;
const DOT_GAP: f32 = 2.0;

/// The colour of a connection.
pub(super) fn link_colour(link: &Connection, selected: bool, theme: &ThemeTokens) -> Rgba {
    if selected {
        return theme.accent_brand;
    }
    link.style.tint.map_or(theme.text_muted, |tint| tint_colors(tint, theme).border)
}

/// The thickness of a connection.
pub(super) fn link_width(link: &Connection, selected: bool, theme: &ThemeTokens) -> Pixels {
    let base = match link.style.weight {
        Weight::Thin => theme.canvas_link_thin,
        Weight::Regular => theme.canvas_link_regular,
        Weight::Bold => theme.canvas_link_bold,
    };
    if selected { base + theme.border_width_hairline } else { base }
}

/// The dash and gap lengths (0 for a solid line).
fn pattern(dash: Dash, width: f32, theme: &ThemeTokens) -> (f32, f32) {
    let length = theme.canvas_dash_length.as_f32();
    match dash {
        Dash::Solid => (0.0, 0.0),
        Dash::Dashed => (length, length * DASH_GAP),
        Dash::Dotted => (width, width * DOT_GAP),
    }
}

impl BoardPaint {
    pub(super) fn paint_links(&self, frame: &Frame, window: &mut Window) {
        for link in &self.links {
            if let Some(points) = link_path(&self.spec, self.view, frame, link) {
                self.paint_link(link, &points, window);
            }
        }
    }

    fn paint_link(&self, link: &Connection, points: &[Pt], window: &mut Window) {
        let selected = self.selected_link == Some(link.id);
        let (colour, width) = (link_colour(link, selected, &self.theme), link_width(link, selected, &self.theme));
        let (on, off) = pattern(link.style.dash, width.as_f32(), &self.theme);
        let mut stroke = StrokeBatch::new(width, colour);
        for (a, b) in dashes(points, on, off) {
            stroke.line(a, b, window);
        }
        stroke.finish(window);
        let size = self.theme.canvas_arrow_size.as_f32();
        if link.direction != Direction::None {
            if let Some(head) = arrow_head(points, size) {
                polygon(window, &head, colour);
            }
        }
        if link.direction == Direction::Both {
            let back: Vec<Pt> = points.iter().rev().copied().collect();
            if let Some(head) = arrow_head(&back, size) {
                polygon(window, &head, colour);
            }
        }
    }
}
