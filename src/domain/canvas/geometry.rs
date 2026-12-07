//! Rectangles in board units (one unit is one pixel at 100 % zoom), the size of a placed
//! card, and where a connection meets a card.

use crate::domain::document::keyed::keyed_enum;

/// Spacing of the snap grid.
pub const GRID: i32 = 20;
/// Width of a newly placed card, and the narrowest and widest a card can be.
pub const CARD_WIDTH: i32 = 240;
pub const MIN_CARD_WIDTH: i32 = 140;
pub const MAX_CARD_WIDTH: i32 = 520;
/// Height of a collapsed card (its title line) and of an expanded one.
pub const COLLAPSED_HEIGHT: i32 = 48;
pub const EXPANDED_HEIGHT: i32 = 160;
/// Width of a new sticky note.
pub const STICKY_WIDTH: i32 = 180;

keyed_enum! {
    /// The side of a card a connection leaves or arrives at. Keys are persisted.
    #[derive(Default)]
    Side {
        /// The side facing the other end.
        #[default]
        Auto => "auto",
        Top => "top",
        Right => "right",
        Bottom => "bottom",
        Left => "left",
    }
}

/// An axis-aligned rectangle on the board.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub struct BoardRect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

impl BoardRect {
    pub const fn new(x: i32, y: i32, w: i32, h: i32) -> Self {
        Self { x, y, w, h }
    }

    pub const fn right(&self) -> i32 {
        self.x + self.w
    }

    pub const fn bottom(&self) -> i32 {
        self.y + self.h
    }

    pub const fn center(&self) -> (i32, i32) {
        (self.x + self.w / 2, self.y + self.h / 2)
    }

    /// Whether the point is inside (edges included).
    pub const fn contains(&self, (px, py): (i32, i32)) -> bool {
        px >= self.x && px <= self.right() && py >= self.y && py <= self.bottom()
    }

    /// Whether `other` lies wholly inside.
    pub const fn encloses(&self, other: &Self) -> bool {
        other.x >= self.x && other.y >= self.y && other.right() <= self.right() && other.bottom() <= self.bottom()
    }

    /// Whether the two overlap (touching edges do not).
    pub const fn overlaps(&self, other: &Self) -> bool {
        self.x < other.right() && other.x < self.right() && self.y < other.bottom() && other.y < self.bottom()
    }

    /// The smallest rectangle holding both.
    pub fn union(&self, other: &Self) -> Self {
        let (x, y) = (self.x.min(other.x), self.y.min(other.y));
        Self::new(x, y, self.right().max(other.right()) - x, self.bottom().max(other.bottom()) - y)
    }

    /// The rectangle spanned by two corners, in any order.
    pub fn spanning((ax, ay): (i32, i32), (bx, by): (i32, i32)) -> Self {
        Self::new(ax.min(bx), ay.min(by), (ax - bx).abs(), (ay - by).abs())
    }

    /// Grown by `by` on every side.
    pub const fn inflated(&self, by: i32) -> Self {
        Self::new(self.x - by, self.y - by, self.w + by * 2, self.h + by * 2)
    }

    /// The middle of `side` (`Auto` is the centre).
    pub const fn anchor(&self, side: Side) -> (i32, i32) {
        let (cx, cy) = self.center();
        match side {
            Side::Auto => (cx, cy),
            Side::Top => (cx, self.y),
            Side::Right => (self.right(), cy),
            Side::Bottom => (cx, self.bottom()),
            Side::Left => (self.x, cy),
        }
    }

    /// The side facing `toward`: the axis with the larger gap wins.
    pub fn side_facing(&self, toward: &Self) -> Side {
        let ((ax, ay), (bx, by)) = (self.center(), toward.center());
        let (dx, dy) = (bx - ax, by - ay);
        match (dx.abs() >= dy.abs(), dx >= 0, dy >= 0) {
            (true, true, _) => Side::Right,
            (true, false, _) => Side::Left,
            (false, _, true) => Side::Bottom,
            (false, _, false) => Side::Top,
        }
    }

    /// The bounds of every rectangle (`None` when there are none).
    pub fn bounds<'a>(rects: impl IntoIterator<Item = &'a Self>) -> Option<Self> {
        rects.into_iter().copied().reduce(|acc, rect| acc.union(&rect))
    }
}

/// `value` rounded to the nearest multiple of `grid`.
pub const fn snap(value: i32, grid: i32) -> i32 {
    if grid <= 1 {
        return value;
    }
    let half = if value >= 0 { grid / 2 } else { -(grid / 2) };
    (value + half) / grid * grid
}
