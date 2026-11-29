//! The heat strip of the journal: words written per day over the last weeks, as week columns
//! of seven days (Monday first), levelled like every heatmap.

use super::entry::JournalEntry;
use crate::domain::review::stats::{level_weeks, HeatmapCell};
use jiff::civil::Date;
use std::collections::BTreeMap;

const DAYS_PER_WEEK: usize = 7;

/// Words written per day.
pub fn words_by_day(entries: &[JournalEntry]) -> BTreeMap<Date, usize> {
    entries.iter().fold(BTreeMap::new(), |mut days, entry| {
        *days.entry(entry.day).or_default() += entry.word_count().max(1);
        days
    })
}

/// `weeks` week columns of `counts` ending with the week of `today`, oldest first.
pub fn heat_strip(counts: &BTreeMap<Date, usize>, today: Date, weeks: usize) -> Vec<Vec<HeatmapCell>> {
    let monday = today - crate::time::days(i64::from(today.weekday().to_monday_zero_offset()));
    let first = monday - crate::time::days((DAYS_PER_WEEK * weeks.saturating_sub(1)) as i64);
    let day_at = |week: usize, offset: usize| first + crate::time::days((week * DAYS_PER_WEEK + offset) as i64);
    let count_on = |day: Date| if day > today { 0 } else { counts.get(&day).copied().unwrap_or(0) };
    let weeks = (0..weeks).map(|week| (0..DAYS_PER_WEEK).map(|offset| day_at(week, offset)).map(|day| (day, count_on(day))).collect()).collect();
    level_weeks(weeks, today)
}
