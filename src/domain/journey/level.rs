//! The level curve: smooth and quadratic. Level 2 takes 60 XP and each level 40 XP more than
//! the one before, so early levels come in an evening and later ones in a few weeks.

/// XP of the first step, and half of what each step adds to the last.
const LINEAR: u64 = 40;
const SQUARE: u64 = 20;
/// The level everyone starts at.
pub const FIRST_LEVEL: u32 = 1;

/// Total XP at which `level` is reached.
pub const fn xp_for_level(level: u32) -> u64 {
    let steps = level.saturating_sub(FIRST_LEVEL) as u64;
    LINEAR * steps + SQUARE * steps * steps
}

/// The level reached with `xp` in total (the inverse of [`xp_for_level`]).
pub fn level_of(xp: u64) -> u32 {
    let steps = (xp / SQUARE + 1).isqrt() - 1;
    FIRST_LEVEL + u32::try_from(steps).unwrap_or(u32::MAX - FIRST_LEVEL)
}

/// Where a total stands between two levels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LevelProgress {
    pub level: u32,
    /// XP since this level was reached.
    pub into: u64,
    /// XP from this level to the next.
    pub span: u64,
}

impl LevelProgress {
    pub fn of(xp: u64) -> Self {
        let level = level_of(xp);
        let start = xp_for_level(level);
        Self { level, into: xp - start, span: xp_for_level(level + 1) - start }
    }

    /// Share of the way to the next level, 0..1.
    pub fn share(&self) -> f32 {
        self.into as f32 / self.span.max(1) as f32
    }
}

impl Default for LevelProgress {
    fn default() -> Self {
        Self::of(0)
    }
}
