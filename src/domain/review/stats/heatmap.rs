//! Review heatmap: answers per day over the last weeks, as week columns of seven days.

use crate::domain::activity::ActivityScale;
use crate::domain::review::log::ReviewEntry;
use jiff::civil::Date;

const DAYS_PER_WEEK: usize = 7;

/// One day of the heatmap.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HeatmapCell {
    pub day: Date,
    pub count: usize,
    /// 0 (none) to [`crate::domain::activity::MAX_ACTIVITY_LEVEL`].
    pub level: u8,
    /// Whether the day is after today (drawn empty).
    pub future: bool,
}

/// Week columns of `counts` as cells, levelled by the shared [`ActivityScale`].
pub fn level_weeks(counts: Vec<Vec<(Date, usize)>>, today: Date) -> Vec<Vec<HeatmapCell>> {
    let of = |count: usize| u32::try_from(count).unwrap_or(u32::MAX);
    let scale = ActivityScale::of(counts.iter().flatten().map(|(_, count)| of(*count)));
    let cell = |(day, count): (Date, usize)| HeatmapCell { day, count, level: scale.level(of(count)), future: day > today };
    counts.into_iter().map(|week| week.into_iter().map(cell).collect()).collect()
}

/// `weeks` week columns ending with the week of `today` (each Monday first), oldest first.
pub fn review_heatmap(log: &[ReviewEntry], today: Date, weeks: usize) -> Vec<Vec<HeatmapCell>> {
    let monday = today - crate::time::days(i64::from(today.weekday().to_monday_zero_offset()));
    let first = monday - crate::time::days((DAYS_PER_WEEK * weeks.saturating_sub(1)) as i64);
    let count_on = |day: Date| log.iter().filter(|entry| entry.day == day).count();
    let counts: Vec<Vec<(Date, usize)>> = (0..weeks)
        .map(|week| {
            (0..DAYS_PER_WEEK)
                .map(|offset| first + crate::time::days((week * DAYS_PER_WEEK + offset) as i64))
                .map(|day| (day, if day > today { 0 } else { count_on(day) }))
                .collect()
        })
        .collect();
    level_weeks(counts, today)
}

/// Consecutive days with at least one answer, ending today (or yesterday, when today has
/// none yet).
pub fn current_streak(log: &[ReviewEntry], today: Date) -> usize {
    let reviewed = |day: Date| log.iter().any(|entry| entry.day == day);
    let start = if reviewed(today) { today } else { today - crate::time::days(1) };
    (0..).map(|back| start - crate::time::days(back)).take_while(|day| reviewed(*day)).count()
}
