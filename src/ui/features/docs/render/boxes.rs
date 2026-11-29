//! The boxes painted behind text: labels, inline code and key caps, and the ring around the
//! link the keyboard is on. A range that wraps gets one box per line.

use crate::docs::rich::BoxKind;
use crate::theme::ThemeTokens;
use gpui_kit::*;
use std::ops::Range;

/// Height of a box next to its text size.
const BOX_HEIGHT: f32 = 1.46;

/// How boxes are painted.
#[derive(Clone)]
pub(super) struct BoxLook {
    height: Pixels,
    radius: Pixels,
    line: Pixels,
    ring_width: Pixels,
    fills: [Rgba; 3],
    edges: [Rgba; 3],
    ring: Rgba,
}

impl BoxLook {
    /// The look of boxes in text of `size`.
    pub fn of(size: Pixels, theme: &ThemeTokens) -> Self {
        Self {
            height: size * BOX_HEIGHT,
            radius: theme.radius_xs,
            line: theme.border_width_hairline,
            ring_width: theme.focus_ring_width,
            fills: [theme.bg_code, theme.hover_bg, theme.bg_card],
            edges: [theme.bg_transparent, theme.border, theme.border_strong],
            ring: theme.focus_ring,
        }
    }

    fn slot(kind: BoxKind) -> usize {
        match kind {
            BoxKind::Code => 0,
            BoxKind::Label => 1,
            BoxKind::Key => 2,
        }
    }
}

/// Paints `boxes` of `text` as `layout` laid it out, and the ring around `focused`.
pub(super) fn paint_boxes(layout: &TextLayout, text: &str, boxes: &[(Range<usize>, BoxKind)], focused: Option<&Range<usize>>, look: &BoxLook, window: &mut Window) {
    for (range, kind) in boxes {
        let slot = BoxLook::slot(*kind);
        for bounds in line_bounds(layout, text, range, look.height) {
            window.paint_quad(quad(bounds, look.radius, look.fills[slot], look.line, look.edges[slot], BorderStyle::default()));
        }
    }
    for bounds in focused.into_iter().flat_map(|range| line_bounds(layout, text, range, look.height)) {
        window.paint_quad(quad(bounds.dilate(look.ring_width), look.radius, transparent_black(), look.ring_width, look.ring, BorderStyle::default()));
    }
}

/// The part of each line `range` covers, as tall as a box and centred on the line.
fn line_bounds(layout: &TextLayout, text: &str, range: &Range<usize>, height: Pixels) -> Vec<Bounds<Pixels>> {
    let (Some(start), Some(end)) = (layout.position_for_index(range.start), layout.position_for_index(range.end)) else { return Vec::new() };
    let inset = (layout.line_height() - height) / 2.0;
    let line = |left: Pixels, right: Pixels, top: Pixels| Bounds::new(point(left, top + inset), size((right - left).max(Pixels::ZERO), height));
    if start.y == end.y {
        return vec![line(start.x, end.x, start.y)];
    }
    let mut lines: Vec<(Pixels, Pixels, Pixels)> = Vec::new();
    for (at, c) in text[range.clone()].char_indices() {
        let index = range.start + at;
        let Some(position) = glyph_start(layout, text, index) else { continue };
        let right = position.x + advance(layout, text, index, index + c.len_utf8());
        match lines.last_mut() {
            Some((_, last, top)) if *top == position.y => *last = right,
            _ => lines.push((position.x, right, position.y)),
        }
    }
    lines.into_iter().map(|(left, right, top)| line(left, right, top)).collect()
}

/// Where the character at `index` is painted. A wrap leaves the position of its first character
/// at the end of the line above; the character after it tells the line it is on.
fn glyph_start(layout: &TextLayout, text: &str, index: usize) -> Option<Point<Pixels>> {
    let own = layout.position_for_index(index)?;
    let next = index + text[index..].chars().next().map_or(0, char::len_utf8);
    match layout.position_for_index(next) {
        Some(after) if after.y > own.y => Some(point(layout.bounds().left(), after.y)),
        _ => Some(own),
    }
}

/// How wide the characters from `start` to `end` are, unwrapped.
fn advance(layout: &TextLayout, text: &str, start: usize, end: usize) -> Pixels {
    let Some(line) = layout.line_layout_for_index(start) else { return Pixels::ZERO };
    let line_start = text[..start].rfind('\n').map_or(0, |at| at + 1);
    let x = |index: usize| line.unwrapped_layout.x_for_index((index - line_start).min(line.len()));
    x(end) - x(start)
}
