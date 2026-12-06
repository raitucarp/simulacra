//! Arranging many cards at once: in a grid, tidied off each other, in a ring around a hub,
//! and fanned out beside a card (for "Expand").

use super::geometry::{snap, BoardRect, EXPANDED_HEIGHT, GRID};
use super::spec::CanvasSpec;
use crate::domain::PostId;

/// Space left between arranged cards.
pub const GAP: i32 = 40;
/// The smallest ring of a radial arrangement.
const MIN_RADIUS: i32 = 220;

/// A card's new top-left corner.
pub type Placement = (PostId, (i32, i32));

/// The cards in rows of a near-square grid from the top-left of their bounds, each in a
/// cell as big as the largest card.
pub fn grid(cards: &[(PostId, BoardRect)]) -> Vec<Placement> {
    let Some(bounds) = BoardRect::bounds(cards.iter().map(|(_, rect)| rect)) else { return Vec::new() };
    let columns = (cards.len() as f64).sqrt().ceil().max(1.0) as usize;
    let cell_w = cards.iter().map(|(_, r)| r.w).max().unwrap_or_default() + GAP;
    let cell_h = cards.iter().map(|(_, r)| r.h).max().unwrap_or_default() + GAP;
    let (x0, y0) = (snap(bounds.x, GRID), snap(bounds.y, GRID));
    cards.iter().enumerate().map(|(i, (post, _))| (post.clone(), (x0 + (i % columns) as i32 * cell_w, y0 + (i / columns) as i32 * cell_h))).collect()
}

/// The cards snapped to the grid, read top to bottom, each moved down until it overlaps
/// none placed before it (keeping `GAP` between them).
pub fn tidy(cards: &[(PostId, BoardRect)]) -> Vec<Placement> {
    let mut order: Vec<&(PostId, BoardRect)> = cards.iter().collect();
    order.sort_by_key(|(_, rect)| (rect.y, rect.x));
    let mut placed: Vec<BoardRect> = Vec::with_capacity(order.len());
    let mut out = Vec::with_capacity(order.len());
    for (post, rect) in order {
        let mut at = BoardRect::new(snap(rect.x, GRID), snap(rect.y, GRID), rect.w, rect.h);
        while let Some(block) = placed.iter().find(|other| other.inflated(GAP / 2).overlaps(&at)) {
            at.y = snap(block.bottom() + GAP, GRID);
        }
        placed.push(at);
        out.push((post.clone(), (at.x, at.y)));
    }
    out
}

/// The `spokes` evenly around `hub`, starting at the top, on a ring wide enough that they
/// do not touch.
pub fn radial(hub: &BoardRect, spokes: &[(PostId, BoardRect)]) -> Vec<Placement> {
    let widest = spokes.iter().map(|(_, r)| r.w.max(r.h)).max().unwrap_or_default() + GAP;
    let around = (widest as f64 * spokes.len() as f64 / std::f64::consts::TAU) as i32;
    let radius = around.max(MIN_RADIUS).max(hub.w.max(hub.h) + GAP);
    let (cx, cy) = hub.center();
    spokes
        .iter()
        .enumerate()
        .map(|(i, (post, rect))| {
            let angle = std::f64::consts::TAU * i as f64 / spokes.len() as f64 - std::f64::consts::FRAC_PI_2;
            let (x, y) = (cx + (radius as f64 * angle.cos()) as i32, cy + (radius as f64 * angle.sin()) as i32);
            (post.clone(), (x - rect.w / 2, y - rect.h / 2))
        })
        .collect()
}

/// Top-left corners for `count` new cards of `width` beside `origin` (in a column to its
/// right, centred on it), each moved down past any of `taken` it would cover.
pub fn fan_out(origin: &BoardRect, count: usize, width: i32, taken: &[BoardRect]) -> Vec<(i32, i32)> {
    let step = EXPANDED_HEIGHT + GAP;
    let x = snap(origin.right() + GAP * 2, GRID);
    let mut y = snap(origin.center().1 - step * count as i32 / 2, GRID);
    let mut placed: Vec<BoardRect> = taken.to_vec();
    (0..count)
        .map(|_| {
            let mut at = BoardRect::new(x, y, width, EXPANDED_HEIGHT);
            while let Some(block) = placed.iter().find(|other| other.overlaps(&at)) {
                at.y = snap(block.bottom() + GAP / 2, GRID);
            }
            placed.push(at);
            y = at.y + step;
            (at.x, at.y)
        })
        .collect()
}

impl CanvasSpec {
    /// The cards of `posts` with their rectangles, in placing order.
    pub fn cards(&self, posts: &[PostId]) -> Vec<(PostId, BoardRect)> {
        self.items.iter().filter(|item| posts.contains(&item.post)).map(|item| (item.post.clone(), item.rect())).collect()
    }

    /// Moves each card to its placement.
    pub fn apply(&mut self, placements: &[Placement]) {
        for (post, (x, y)) in placements {
            if let Some(item) = self.item_mut(post) {
                (item.x, item.y) = (*x, *y);
            }
        }
    }

    /// The cards joined to `post` by a connection.
    pub fn neighbours(&self, post: &PostId) -> Vec<PostId> {
        let other = |link: &super::link::Connection| if &link.from.post == post { link.to.post.clone() } else { link.from.post.clone() };
        let mut found: Vec<PostId> = Vec::new();
        for next in self.links.iter().filter(|link| link.touches(post)).map(other) {
            if !found.contains(&next) {
                found.push(next);
            }
        }
        found
    }
}
