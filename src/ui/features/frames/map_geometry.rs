//! The shape of a link on a map: a quadratic curve from one card to the other, bent toward the
//! centre (a chord of connection circles), away from it (an arc of a loop) or not at all (a
//! concept map), the two links of a two-way pair pushed apart, and cut where it enters each
//! card so its arrowhead shows. Pure geometry over the square's pixels.

/// A point in pixels from the square's top left.
pub type Pt = (f32, f32);

/// How a map bends its links.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Bend {
    /// Toward the centre of the ring.
    Chord,
    /// Out, away from the centre.
    Arc,
    /// Straight (only a two-way pair curves apart).
    Straight,
}

/// Points a curve is drawn with.
const STEPS: usize = 48;
/// Share of the way to the centre a chord's middle is pulled.
const CHORD_PULL: f32 = 0.3;
/// Share of its length an arc's middle is pushed out.
const ARC_PUSH: f32 = 0.22;
/// Share of its length each link of a two-way pair is pushed to its side.
const PAIR_SPREAD: f32 = 0.16;
const HALF: f32 = 2.0;

fn unit((x, y): Pt) -> Option<Pt> {
    let length = x.hypot(y);
    (length > f32::EPSILON).then(|| (x / length, y / length))
}

/// The handle of the curve from `from` to `to`.
pub fn control(from: Pt, to: Pt, centre: Pt, bend: Bend, paired: bool) -> Pt {
    let mid = ((from.0 + to.0) / HALF, (from.1 + to.1) / HALF);
    let length = (to.0 - from.0).hypot(to.1 - from.1);
    let side = unit((from.1 - to.1, to.0 - from.0)).unwrap_or_default();
    let spread = if paired { length * PAIR_SPREAD } else { 0.0 };
    let (dx, dy) = match bend {
        Bend::Straight => (0.0, 0.0),
        Bend::Chord => ((centre.0 - mid.0) * CHORD_PULL, (centre.1 - mid.1) * CHORD_PULL),
        Bend::Arc => {
            let out = unit((mid.0 - centre.0, mid.1 - centre.1)).unwrap_or((-side.0, -side.1));
            (out.0 * length * ARC_PUSH, out.1 * length * ARC_PUSH)
        }
    };
    (mid.0 + dx + side.0 * spread, mid.1 + dy + side.1 * spread)
}

fn on_curve(a: Pt, c: Pt, b: Pt, t: f32) -> Pt {
    let u = 1.0 - t;
    (u * u * a.0 + HALF * u * t * c.0 + t * t * b.0, u * u * a.1 + HALF * u * t * c.1 + t * t * b.1)
}

/// Whether `p` lies on the card centred at `centre` with half sizes `half`.
pub fn inside(p: Pt, centre: Pt, half: Pt) -> bool {
    (p.0 - centre.0).abs() <= half.0 && (p.1 - centre.1).abs() <= half.1
}

/// The points of the link from the card at `from` to the card at `to` (each `half` in half
/// size), outside both cards; empty when the cards overlap it all.
pub fn edge_path(from: Pt, to: Pt, centre: Pt, bend: Bend, paired: bool, half: Pt) -> Vec<Pt> {
    let handle = control(from, to, centre, bend, paired);
    (0..=STEPS).map(|step| on_curve(from, handle, to, step as f32 / STEPS as f32)).filter(|p| !inside(*p, from, half) && !inside(*p, to, half)).collect()
}

/// Where a link's chip sits: halfway along it (`None` for a link too short to draw).
pub fn chip_spot(path: &[Pt]) -> Option<Pt> {
    (path.len() >= 2).then(|| crate::ui::features::canvas::link_geometry::midpoint(path))
}
