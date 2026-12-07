//! Placing cards by hand: snapping to the grid and lining up with other cards (alignment
//! guides) while dragging.

use super::geometry::{snap, BoardRect};

/// Where a dragged card snaps to line up with others, and the guide lines to draw.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Guides {
    /// The nudge that lines the card up.
    pub dx: i32,
    pub dy: i32,
    /// The board x of a vertical guide line, and the y of a horizontal one.
    pub vertical: Option<i32>,
    pub horizontal: Option<i32>,
}

/// The left, centre and right (or top, middle and bottom) of a span.
const fn stops(start: i32, length: i32) -> [i32; 3] {
    [start, start + length / 2, start + length]
}

/// The smallest nudge (within `reach`) that brings a stop of `ours` onto a stop of `theirs`,
/// with the line it lands on.
fn closest(ours: [i32; 3], theirs: impl Iterator<Item = [i32; 3]>, reach: i32) -> Option<(i32, i32)> {
    let mut best: Option<(i32, i32)> = None;
    for other in theirs {
        for line in other {
            for stop in ours {
                let delta = line - stop;
                if delta.abs() <= reach && best.is_none_or(|(d, _)| delta.abs() < d.abs()) {
                    best = Some((delta, line));
                }
            }
        }
    }
    best
}

/// The guides for `moving` among `others`, snapping within `reach` board units.
pub fn guides(moving: &BoardRect, others: &[BoardRect], reach: i32) -> Guides {
    let x = closest(stops(moving.x, moving.w), others.iter().map(|r| stops(r.x, r.w)), reach);
    let y = closest(stops(moving.y, moving.h), others.iter().map(|r| stops(r.y, r.h)), reach);
    Guides { dx: x.map_or(0, |(d, _)| d), dy: y.map_or(0, |(d, _)| d), vertical: x.map(|(_, line)| line), horizontal: y.map(|(_, line)| line) }
}

/// Where a card dragged to `rect` lands: lined up with a neighbour when one is within
/// `reach`, else on the grid (`grid` of 0 or 1 turns snapping off).
pub fn settle(rect: &BoardRect, others: &[BoardRect], reach: i32, grid: i32) -> ((i32, i32), Guides) {
    let found = guides(rect, others, reach);
    let x = if found.vertical.is_some() { rect.x + found.dx } else { snap(rect.x, grid) };
    let y = if found.horizontal.is_some() { rect.y + found.dy } else { snap(rect.y, grid) };
    ((x, y), found)
}
