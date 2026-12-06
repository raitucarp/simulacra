//! The shape of a connection on screen: where it leaves and meets its cards, how it bends
//! (curved, straight or elbow), its dashes, arrowheads and label spot, and how near the
//! pointer is to it. Pure geometry over window pixels.

use crate::domain::canvas::{BoardRect, Routing, Side};

/// A point in window pixels.
pub type Pt = (f32, f32);

/// Steps a curve is drawn in.
const CURVE_STEPS: usize = 20;
/// How far a curve's handles reach out of its cards, as a share of the distance.
const CURVE_REACH: f32 = 0.4;
const HALF: f32 = 2.0;

/// The middle of `side` of a screen rectangle (x, y, w, h).
pub fn anchor((x, y, w, h): (f32, f32, f32, f32), side: Side) -> Pt {
    match side {
        Side::Auto => (x + w / HALF, y + h / HALF),
        Side::Top => (x + w / HALF, y),
        Side::Right => (x + w, y + h / HALF),
        Side::Bottom => (x + w / HALF, y + h),
        Side::Left => (x, y + h / HALF),
    }
}

/// The outward direction of a side.
const fn normal(side: Side) -> Pt {
    match side {
        Side::Top => (0.0, -1.0),
        Side::Right => (1.0, 0.0),
        Side::Bottom => (0.0, 1.0),
        Side::Left => (-1.0, 0.0),
        Side::Auto => (0.0, 0.0),
    }
}

/// `side`, or the side of `rect` facing `other` when it is `Auto`.
pub fn resolve(side: Side, rect: &BoardRect, other: &BoardRect) -> Side {
    if side == Side::Auto { rect.side_facing(other) } else { side }
}

/// The points of a connection from `a` (leaving through `side_a`) to `b` (arriving through
/// `side_b`).
pub fn route(a: Pt, side_a: Side, b: Pt, side_b: Side, routing: Routing) -> Vec<Pt> {
    match routing {
        Routing::Straight => vec![a, b],
        Routing::Elbow => elbow(a, side_a, b),
        Routing::Curved => curve(a, side_a, b, side_b),
    }
}

fn elbow(a: Pt, side_a: Side, b: Pt) -> Vec<Pt> {
    if matches!(side_a, Side::Left | Side::Right) {
        let mid = (a.0 + b.0) / HALF;
        vec![a, (mid, a.1), (mid, b.1), b]
    } else {
        let mid = (a.1 + b.1) / HALF;
        vec![a, (a.0, mid), (b.0, mid), b]
    }
}

fn curve(a: Pt, side_a: Side, b: Pt, side_b: Side) -> Vec<Pt> {
    let reach = (b.0 - a.0).hypot(b.1 - a.1) * CURVE_REACH;
    let (na, nb) = (normal(side_a), normal(side_b));
    let c1 = (a.0 + na.0 * reach, a.1 + na.1 * reach);
    let c2 = (b.0 + nb.0 * reach, b.1 + nb.1 * reach);
    (0..=CURVE_STEPS)
        .map(|step| {
            let t = step as f32 / CURVE_STEPS as f32;
            let u = 1.0 - t;
            let (w0, w1, w2, w3) = (u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t);
            (w0 * a.0 + w1 * c1.0 + w2 * c2.0 + w3 * b.0, w0 * a.1 + w1 * c1.1 + w2 * c2.1 + w3 * b.1)
        })
        .collect()
}

/// The pieces of `points` drawn as dashes `on` long with `off` gaps (`off` of 0: one line).
pub fn dashes(points: &[Pt], on: f32, off: f32) -> Vec<(Pt, Pt)> {
    if on <= 0.0 {
        return points.windows(2).map(|pair| (pair[0], pair[1])).collect();
    }
    let mut out = Vec::new();
    let (mut drawing, mut left) = (true, on);
    for pair in points.windows(2) {
        let (mut from, to) = (pair[0], pair[1]);
        let mut length = (to.0 - from.0).hypot(to.1 - from.1);
        while length > 0.0 {
            let step = left.min(length);
            let t = step / length;
            let next = (from.0 + (to.0 - from.0) * t, from.1 + (to.1 - from.1) * t);
            if drawing || off <= 0.0 {
                out.push((from, next));
            }
            (from, length, left) = (next, length - step, left - step);
            if left <= 0.0 {
                drawing = !drawing || off <= 0.0;
                left = if drawing { on } else { off };
            }
        }
    }
    out
}

/// The triangle of an arrowhead at the end of `points` (`None` for fewer than two points).
pub fn arrow_head(points: &[Pt], size: f32) -> Option<[Pt; 3]> {
    let tip = *points.last()?;
    let from = points.iter().rev().find(|p| (p.0 - tip.0).hypot(p.1 - tip.1) > f32::EPSILON)?;
    let length = (tip.0 - from.0).hypot(tip.1 - from.1);
    let (dx, dy) = ((tip.0 - from.0) / length, (tip.1 - from.1) / length);
    let back = (tip.0 - dx * size, tip.1 - dy * size);
    let (px, py) = (-dy * size / HALF, dx * size / HALF);
    Some([tip, (back.0 + px, back.1 + py), (back.0 - px, back.1 - py)])
}

/// The point halfway along `points` (for the label).
pub fn midpoint(points: &[Pt]) -> Pt {
    let lengths: Vec<f32> = points.windows(2).map(|p| (p[1].0 - p[0].0).hypot(p[1].1 - p[0].1)).collect();
    let mut left = lengths.iter().sum::<f32>() / HALF;
    for (pair, length) in points.windows(2).zip(&lengths) {
        if left <= *length && *length > 0.0 {
            let t = left / length;
            return (pair[0].0 + (pair[1].0 - pair[0].0) * t, pair[0].1 + (pair[1].1 - pair[0].1) * t);
        }
        left -= length;
    }
    points.first().copied().unwrap_or_default()
}

/// How far `p` is from the nearest piece of `points`.
pub fn distance(p: Pt, points: &[Pt]) -> f32 {
    points
        .windows(2)
        .map(|pair| {
            let (a, b) = (pair[0], pair[1]);
            let (dx, dy) = (b.0 - a.0, b.1 - a.1);
            let length = dx * dx + dy * dy;
            let t = if length > 0.0 { (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / length).clamp(0.0, 1.0) } else { 0.0 };
            (p.0 - (a.0 + dx * t)).hypot(p.1 - (a.1 + dy * t))
        })
        .fold(f32::INFINITY, f32::min)
}
