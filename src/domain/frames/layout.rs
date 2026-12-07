//! Where the pieces of a map-shaped board sit, as points of the unit square (0,0 top left,
//! 1,1 bottom right): around a ring for connection circles and feedback loops, and wherever
//! the user put them on a concept map (stored in the frame's data as thousandths, under
//! [`SPOTS`]), else on a loose grid.

use super::spec::FrameSpec;
use crate::domain::PostId;
use std::collections::BTreeMap;
use std::f32::consts::{FRAC_PI_2, TAU};

/// The data name of a concept map's spots.
pub const SPOTS: &str = "spots";
/// Thousandths in one side of the square.
const SCALE: f32 = 1000.0;
/// Margin kept free on each side, so a piece's card stays on the board.
const MARGIN: f32 = 0.1;
const HALF: f32 = 0.5;

/// A point of the unit square.
pub type Spot = (f32, f32);

/// The spot of piece `index` of `count` on a ring of `radius` (a share of the side) round the
/// centre, the first at the top, then clockwise.
pub fn ring_spot(index: usize, count: usize, radius: f32) -> Spot {
    let angle = TAU * index as f32 / count.max(1) as f32 - FRAC_PI_2;
    (HALF + radius * angle.cos(), HALF + radius * angle.sin())
}

/// The spot of piece `index` of `count` on a loose grid inside the margins.
pub fn grid_spot(index: usize, count: usize) -> Spot {
    let columns = (count.max(1) as f32).sqrt().ceil() as usize;
    let rows = count.max(1).div_ceil(columns);
    let cell = |at: usize, of: usize| MARGIN + (1.0 - 2.0 * MARGIN) * (at as f32 + HALF) / of as f32;
    (cell(index % columns, columns), cell(index / columns, rows))
}

/// `spot` kept inside the margins.
pub fn clamp_spot((x, y): Spot) -> Spot {
    (x.clamp(MARGIN, 1.0 - MARGIN), y.clamp(MARGIN, 1.0 - MARGIN))
}

impl FrameSpec {
    fn spots(&self) -> BTreeMap<String, [u16; 2]> {
        self.setting(SPOTS).unwrap_or_default()
    }

    /// Where the user put `post` on the map, if they moved it.
    pub fn spot(&self, post: &PostId) -> Option<Spot> {
        self.spots().get(post.as_str()).map(|[x, y]| clamp_spot((f32::from(*x) / SCALE, f32::from(*y) / SCALE)))
    }

    /// Puts `post` at `spot` (kept inside the margins).
    pub fn set_spot(&mut self, post: &PostId, spot: Spot) {
        let (x, y) = clamp_spot(spot);
        let mut spots = self.spots();
        spots.insert(post.as_str().to_string(), [(x * SCALE).round() as u16, (y * SCALE).round() as u16]);
        self.set_setting(SPOTS, &spots);
    }

    /// Forgets where `post` was put.
    pub fn forget_spot(&mut self, post: &PostId) {
        let mut spots = self.spots();
        if spots.remove(post.as_str()).is_some() {
            self.set_setting(SPOTS, &spots);
        }
    }
}
