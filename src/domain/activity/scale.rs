//! [`ActivityScale`]: one rule for how intense a day looks, shared by every heatmap (the
//! cadence card, reviews, journal words, the weekly rhythm): quartiles of the active days,
//! with the busiest always at the top level, so one huge day never flattens the rest.

use super::MAX_ACTIVITY_LEVEL;

/// Quantiles of the active (non-zero) counts separating levels 1, 2, 3 and 4.
const LEVEL_QUANTILES: [f64; 3] = [0.25, 0.5, 0.75];

/// The levels of a set of counts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ActivityScale {
    thresholds: [u32; 3],
    max: u32,
}

/// Nearest-rank quantile `q` of an ascending, non-empty slice.
fn nearest_rank(sorted: &[u32], q: f64) -> u32 {
    let rank = (q * sorted.len() as f64).ceil() as usize;
    sorted[rank.clamp(1, sorted.len()) - 1]
}

impl ActivityScale {
    /// The scale of `counts` (zeros do not weigh in).
    pub fn of(counts: impl IntoIterator<Item = u32>) -> Self {
        let mut active: Vec<u32> = counts.into_iter().filter(|count| *count > 0).collect();
        active.sort_unstable();
        match active.last() {
            Some(&max) => Self { thresholds: LEVEL_QUANTILES.map(|q| nearest_rank(&active, q)), max },
            None => Self::default(),
        }
    }

    /// Level of one count, `0..=MAX_ACTIVITY_LEVEL`: 0 when empty, the top level for the
    /// busiest, otherwise one plus the number of quartiles it exceeds.
    pub fn level(&self, count: u32) -> u8 {
        if count == 0 {
            0
        } else if count >= self.max {
            MAX_ACTIVITY_LEVEL
        } else {
            let above = self.thresholds.iter().filter(|&&t| count > t).count() as u8;
            (1 + above).min(MAX_ACTIVITY_LEVEL)
        }
    }

    /// The level of a strength in 0..=1 against a fixed range (a mood's pleasantness has an
    /// absolute scale, so a mild week is not drawn as an extreme one).
    pub fn level_of_share(share: f32) -> u8 {
        if share <= 0.0 {
            return 0;
        }
        ((share.min(1.0) * f32::from(MAX_ACTIVITY_LEVEL)).ceil() as u8).clamp(1, MAX_ACTIVITY_LEVEL)
    }
}
