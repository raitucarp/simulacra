//! The level ring (an arc painted around the level) and the experience bar, which fills to
//! its place when the screen opens (at once with reduced motion).

use super::super::text::tr;
use crate::domain::journey::LevelProgress;
use crate::theme::{Gradient, ThemeTokens};
use crate::ui::features::insights::chart::paint::to_point;
use crate::ui::features::mind_graph::viewport::Frame;
use gpui_kit::*;
use std::f32::consts::{FRAC_PI_2, TAU};
use std::time::Duration;

const BAR_ID: &str = "journey-xp-bar";
/// Straight pieces of a full ring.
const SEGMENTS: usize = 96;
const HALF: f32 = 2.0;

/// The points of the ring from twelve o'clock round to `share`.
pub(super) fn arc_points(centre: (f32, f32), radius: f32, share: f32) -> Vec<(f32, f32)> {
    let share = share.clamp(0.0, 1.0);
    let pieces = ((SEGMENTS as f32 * share).ceil() as usize).max(1);
    (0..=pieces)
        .map(|i| {
            let angle = share * TAU * i as f32 / pieces as f32 - FRAC_PI_2;
            (centre.0 + radius * angle.cos(), centre.1 + radius * angle.sin())
        })
        .collect()
}

fn stroke(points: &[(f32, f32)], width: Pixels, colour: Rgba, window: &mut Window) {
    let mut builder = PathBuilder::stroke(width);
    builder.move_to(to_point(points[0]));
    points[1..].iter().for_each(|point| builder.line_to(to_point(*point)));
    if let Ok(path) = builder.build() {
        window.paint_path(path, colour);
    }
}

/// The level in the middle of its ring.
pub(super) fn level_ring(progress: LevelProgress, theme: &ThemeTokens) -> Div {
    let (width, track, fill) = (theme.journey_ring_stroke, theme.border_subtle, theme.accent_brand);
    let ring = canvas(|_, _, _| (), move |bounds, (), window, _| {
        let frame = Frame::from(bounds);
        let centre = (frame.x + frame.width / HALF, frame.y + frame.height / HALF);
        let radius = (frame.width.min(frame.height) - width.as_f32()) / HALF;
        stroke(&arc_points(centre, radius, 1.0), width, track, window);
        if progress.into > 0 {
            stroke(&arc_points(centre, radius, progress.share()), width, fill, window);
        }
    })
    .absolute()
    .top_0()
    .left_0()
    .size_full();
    let number = div().font_family(theme.font_family_display.clone()).text_size(theme.font_size_xl).line_height(theme.font_size_xl).font_weight(FontWeight::BOLD).text_color(theme.text_primary).child(progress.level.to_string());
    let label = div().text_size(theme.font_size_2xs).text_color(theme.text_muted).child(tr("journey.level_word"));
    div().relative().flex_none().size(theme.journey_ring_size).flex().flex_col().items_center().justify_center().child(ring).child(number).child(label)
}

/// The bar from this level to the next, growing to its share.
pub(super) fn xp_bar(progress: LevelProgress, theme: &ThemeTokens) -> Div {
    let share = progress.share();
    let fill = div().h_full().rounded(theme.radius_full).bg(theme.gradient(Gradient::Journey));
    let id = ElementId::Name(format!("{BAR_ID}-{}-{}", progress.level, progress.into).into());
    let motion = Animation::new(Duration::from_millis(theme.journey_bar_ms as u64)).with_easing(ease_in_out);
    let grown = fill.with_animation(id, motion, move |bar, delta| bar.w(relative(share * delta)));
    div().w_full().h(theme.journey_bar_height).rounded(theme.radius_full).bg(theme.border_subtle).overflow_hidden().child(grown)
}
