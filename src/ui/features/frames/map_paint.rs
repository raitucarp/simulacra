//! Painting a map's links under its cards: each a line with an arrowhead at its effect, green
//! for +, red for −, muted for a relation in words.

use super::map_geometry::Pt;
use crate::domain::frames::{PieceLink, Sign};
use crate::theme::ThemeTokens;
use crate::ui::features::canvas::link_geometry::arrow_head;
use crate::ui::features::insights::chart::paint::{polygon, StrokeBatch};
use gpui_kit::*;

/// The colour of a link.
pub fn link_colour(edge: &PieceLink, theme: &ThemeTokens) -> Rgba {
    match edge.sign {
        Some(Sign::Plus) => theme.accent_success,
        Some(Sign::Minus) => theme.accent_danger,
        None => theme.text_muted,
    }
}

fn paint_link(edge: &PieceLink, path: &[Pt], origin: Pt, theme: &ThemeTokens, window: &mut Window) {
    let points: Vec<Pt> = path.iter().map(|(x, y)| (x + origin.0, y + origin.1)).collect();
    let colour = link_colour(edge, theme);
    let mut stroke = StrokeBatch::new(theme.frame_link_stroke, colour);
    for pair in points.windows(2) {
        stroke.line(pair[0], pair[1], window);
    }
    stroke.finish(window);
    if let Some(head) = arrow_head(&points, theme.frame_arrow_size.as_f32()) {
        polygon(window, &head, colour);
    }
}

/// The painted layer of `links` (each with its path in the square's pixels), filling the
/// square under its cards.
pub fn surface(links: Vec<(PieceLink, Vec<Pt>)>, theme: &ThemeTokens) -> impl IntoElement {
    let theme = theme.clone();
    canvas(
        |_, _, _| {},
        move |bounds, (), window, _| {
            let origin = (bounds.origin.x.as_f32(), bounds.origin.y.as_f32());
            for (edge, path) in &links {
                paint_link(edge, path, origin, &theme, window);
            }
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}
