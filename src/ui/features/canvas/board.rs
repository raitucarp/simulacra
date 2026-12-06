//! Board units on screen, through the Mind Graph's pan/zoom [`Viewport`]: the layout is
//! "fitted" to a box the size of the frame, so one board unit is one pixel at zoom 1 and the
//! board origin sits at the middle of the frame (plus the pan).

use crate::domain::canvas::BoardRect;
use crate::domain::graph::layout::{LayoutPoint, LAYOUT_CENTER};
use crate::ui::features::mind_graph::viewport::{Fit, Frame, Viewport, ZOOM_MAX, ZOOM_MIN};

/// The most a "zoom to fit" magnifies (one small card should not fill the screen).
const FIT_ZOOM_MAX: f32 = 1.25;
const HALF: f32 = 2.0;

/// The fit that makes one board unit one pixel at zoom 1.
pub(super) fn fit(frame: &Frame) -> Fit {
    Fit::new(0.0, (frame.width, frame.height))
}

/// Window position of a board point.
pub(super) fn to_screen(view: Viewport, frame: &Frame, (x, y): (f32, f32)) -> (f32, f32) {
    view.to_screen(frame, fit(frame), LayoutPoint { x: x + LAYOUT_CENTER, y: y + LAYOUT_CENTER })
}

/// Board point under a window position.
pub(super) fn to_board(view: Viewport, frame: &Frame, pos: (f32, f32)) -> (f32, f32) {
    let p = view.to_layout(frame, fit(frame), pos);
    (p.x - LAYOUT_CENTER, p.y - LAYOUT_CENTER)
}

/// The board point under a window position, rounded to whole units.
pub(super) fn board_point(view: Viewport, frame: &Frame, pos: (f32, f32)) -> (i32, i32) {
    let (x, y) = to_board(view, frame, pos);
    (x.round() as i32, y.round() as i32)
}

/// A board rectangle on screen: (x, y, width, height) in window pixels.
pub(super) fn screen_rect(view: Viewport, frame: &Frame, rect: &BoardRect) -> (f32, f32, f32, f32) {
    let (x, y) = to_screen(view, frame, (rect.x as f32, rect.y as f32));
    (x, y, rect.w as f32 * view.zoom, rect.h as f32 * view.zoom)
}

/// The part of the board inside the frame.
pub(super) fn visible(view: Viewport, frame: &Frame) -> BoardRect {
    let a = board_point(view, frame, (frame.x, frame.y));
    let b = board_point(view, frame, (frame.x + frame.width, frame.y + frame.height));
    BoardRect::spanning(a, b)
}

/// The view showing `bounds` whole, `margin` pixels in from each edge.
pub(super) fn fitted(frame: &Frame, bounds: &BoardRect, margin: f32) -> Viewport {
    let inner = |side: f32| (side - margin * HALF).max(1.0);
    let zoom_x = inner(frame.width) / (bounds.w.max(1) as f32);
    let zoom_y = inner(frame.height) / (bounds.h.max(1) as f32);
    let zoom = zoom_x.min(zoom_y).clamp(ZOOM_MIN, FIT_ZOOM_MAX.min(ZOOM_MAX));
    let (cx, cy) = (bounds.x as f32 + bounds.w as f32 / HALF, bounds.y as f32 + bounds.h as f32 / HALF);
    Viewport { pan: (-cx * zoom, -cy * zoom), zoom }
}

/// The view at the same zoom, moved so `point` is in the middle.
pub(super) fn centred_on(view: Viewport, (x, y): (f32, f32)) -> Viewport {
    Viewport { pan: (-x * view.zoom, -y * view.zoom), zoom: view.zoom }
}
