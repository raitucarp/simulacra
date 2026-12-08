//! The minimap: the whole graph shrunk into the canvas's lower right corner, each node in its
//! family's colour, with the part the canvas shows outlined.

use super::geometry::{node_box, to_bench, Sizes};
use super::icons::family_color;
use super::paint::BenchPainter;
use gpui_kit::*;

type Rect = ((f32, f32), (f32, f32));

fn union(a: Rect, b: Rect) -> Rect {
    ((a.0 .0.min(b.0 .0), a.0 .1.min(b.0 .1)), (a.1 .0.max(b.1 .0), a.1 .1.max(b.1 .1)))
}

fn quad(lo: (f32, f32), hi: (f32, f32)) -> Bounds<Pixels> {
    Bounds::new(point(px(lo.0), px(lo.1)), size(px((hi.0 - lo.0).max(1.0)), px((hi.1 - lo.1).max(1.0))))
}

/// Paints the minimap of `painter`'s graph (nothing for an empty graph).
pub fn paint_minimap(painter: &BenchPainter<'_>, window: &mut Window) {
    let theme = painter.theme;
    let sizes = Sizes::of(theme);
    let boxes: Vec<Rect> = painter.spec.nodes.iter().map(|n| node_box(n, &sizes)).map(|((x, y), (w, h))| ((x, y), (x + w, y + h))).collect();
    let Some(content) = boxes.iter().copied().reduce(union) else { return };
    let frame = painter.frame;
    let shown = (to_bench(painter.view, &frame, (frame.x, frame.y)), to_bench(painter.view, &frame, (frame.x + frame.width, frame.y + frame.height)));
    let world = union(content, shown);
    let (width, height, margin) = (theme.alchemy_minimap_width.as_f32(), theme.alchemy_minimap_height.as_f32(), theme.spacing_md.as_f32());
    let origin = (frame.x + frame.width - width - margin, frame.y + frame.height - height - margin);
    let scale = (width / (world.1 .0 - world.0 .0).max(1.0)).min(height / (world.1 .1 - world.0 .1).max(1.0));
    let map = |(x, y): (f32, f32)| (origin.0 + (x - world.0 .0) * scale, origin.1 + (y - world.0 .1) * scale);
    let back = fill(quad(origin, (origin.0 + width, origin.1 + height)), theme.bg_elevated).corner_radii(theme.radius_sm).border_widths(theme.border_width_hairline).border_color(theme.border);
    window.paint_quad(back);
    for (node, rect) in painter.spec.nodes.iter().zip(&boxes) {
        window.paint_quad(fill(quad(map(rect.0), map(rect.1)), family_color(node.kind.family(), theme)));
    }
    let view = fill(quad(map(shown.0), map(shown.1)), Rgba { a: 0.0, ..theme.bg_card }).border_widths(theme.border_width_hairline).border_color(theme.accent_brand);
    window.paint_quad(view);
}
