//! Pure layouts of the cadence views over one [`ActivityHeatmap`]: which days each shows and
//! where, so every view tells the same counts as the classic grid.

use crate::domain::activity::{ActivityHeatmap, ActivityScale, HeatmapDay, DAYS_PER_WEEK, HEATMAP_WEEKS};
use gpui_kit::Pixels;
use jiff::civil::Date;
use std::f32::consts::{FRAC_PI_2, TAU};

/// Months of the forest, weeks of the constellation, and most weeks of the skyline.
pub const GROVE_MONTHS: usize = 3;
pub const SKY_WEEKS: usize = 13;
pub const SKYLINE_WEEKS: usize = 26;
/// Radii of the innermost and outermost ring, as shares of the side.
const RING_INNER: f32 = 0.2;
const RING_OUTER: f32 = 0.46;
const HALF: f32 = 0.5;
/// How far a star strays from its cell's middle, as a share of the cell.
const STRAY: f32 = 0.34;
/// Slots a star's stray is drawn from.
const STRAY_SLOTS: u64 = 100;

/// A month with its days up to today.
#[derive(Debug, Clone, PartialEq)]
pub struct MonthGrove {
    /// The month's first day.
    pub month: Date,
    pub days: Vec<HeatmapDay>,
}

/// Every visible day, oldest first.
pub fn visible_days(heatmap: &ActivityHeatmap) -> impl Iterator<Item = HeatmapDay> + '_ {
    (0..HEATMAP_WEEKS).flat_map(move |week| (0..DAYS_PER_WEEK).filter_map(move |row| heatmap.day(week, row)))
}

/// The last `months` months with their days.
pub fn groves(heatmap: &ActivityHeatmap, months: usize) -> Vec<MonthGrove> {
    let mut groves: Vec<MonthGrove> = Vec::new();
    for day in visible_days(heatmap) {
        let month = day.date.first_of_month();
        match groves.last_mut().filter(|grove| grove.month == month) {
            Some(grove) => grove.days.push(day),
            None => groves.push(MonthGrove { month, days: vec![day] }),
        }
    }
    groves.split_off(groves.len().saturating_sub(months))
}

/// The last `weeks` weeks, oldest first, each with its visible days (Sunday first).
pub fn weeks(heatmap: &ActivityHeatmap, weeks: usize) -> Vec<Vec<HeatmapDay>> {
    (HEATMAP_WEEKS.saturating_sub(weeks)..HEATMAP_WEEKS).map(|week| (0..DAYS_PER_WEEK).filter_map(|row| heatmap.day(week, row)).collect()).collect()
}

/// Columns of at least `size` that fit `width`, at most `most`.
pub fn columns_in(width: Pixels, size: Pixels, gap: Pixels, most: usize) -> usize {
    (((width + gap) / (size + gap)).floor().max(1.0) as usize).min(most)
}

/// Each week's total and its level among the weeks shown.
pub fn week_levels(weeks: &[Vec<HeatmapDay>]) -> Vec<(u32, u8)> {
    let totals: Vec<u32> = weeks.iter().map(|days| days.iter().map(|day| day.count).sum()).collect();
    let scale = ActivityScale::of(totals.iter().copied());
    totals.into_iter().map(|total| (total, scale.level(total))).collect()
}

/// A stable share in -1..1 for `day` (a star stays where it is).
fn stray(day: Date, salt: u64) -> f32 {
    let number = crate::time::days_from_ce(day).unsigned_abs().wrapping_mul(0x9E37_79B9_7F4A_7C15).rotate_left(salt as u32 + 17).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    (number >> 32).wrapping_rem(STRAY_SLOTS) as f32 / (STRAY_SLOTS as f32 * HALF) - 1.0
}

/// Where the star of `day` stands in a sky of `weeks` weeks, in shares of the sky.
pub fn star(day: Date, week: usize, weeks: usize) -> (f32, f32) {
    let row = crate::domain::activity::weekday_row(day);
    let x = (week as f32 + HALF + STRAY * stray(day, 0)) / weeks as f32;
    let y = (row as f32 + HALF + STRAY * stray(day, 7)) / DAYS_PER_WEEK as f32;
    (x, y)
}

/// Pairs of neighbours in `days` (indices) that were both active on days that follow each
/// other: the lines of the constellation.
pub fn joined(days: &[HeatmapDay]) -> Vec<(usize, usize)> {
    let follows = |a: &HeatmapDay, b: &HeatmapDay| a.count > 0 && b.count > 0 && a.date + crate::time::days(1) == b.date;
    days.windows(2).enumerate().filter(|(_, pair)| follows(&pair[0], &pair[1])).map(|(i, _)| (i, i + 1)).collect()
}

/// The middle of a day's dot on the year's rings (one per weekday, Sunday innermost; the
/// year runs clockwise from twelve o'clock), in shares of the side.
pub fn ring_point(week: usize, row: usize) -> (f32, f32) {
    let radius = RING_INNER + (RING_OUTER - RING_INNER) * row as f32 / (DAYS_PER_WEEK - 1) as f32;
    let angle = week as f32 / HEATMAP_WEEKS as f32 * TAU - FRAC_PI_2;
    (HALF + radius * angle.cos(), HALF + radius * angle.sin())
}
