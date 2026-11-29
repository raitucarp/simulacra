use super::cadence::layout::*;
use super::heatmap_geometry::GridGeometry;
use crate::domain::activity::{ActivityHeatmap, MonthLabel, DAYS_PER_WEEK, HEATMAP_WEEKS, MAX_ACTIVITY_LEVEL};
use gpui_kit::{px, Pixels};
use jiff::civil::Date;
use std::collections::{BTreeMap, HashSet};

const GAP: Pixels = px(1.0);
const RANGE: (Pixels, Pixels) = (px(8.0), px(14.0));

fn width_of(geometry: GridGeometry) -> Pixels {
    geometry.cell * geometry.weeks as f32 + GAP * (geometry.weeks as f32 - 1.0)
}

#[test]
fn a_wide_grid_shows_the_whole_year_with_capped_cells() {
    let geometry = GridGeometry::fit(px(800.0), GAP, RANGE);
    assert_eq!(geometry.weeks, HEATMAP_WEEKS);
    assert_eq!(geometry.cell, px(14.0));
    let roomy = GridGeometry::fit(px(560.0), GAP, RANGE);
    assert_eq!(roomy.weeks, HEATMAP_WEEKS);
    assert!(roomy.cell > px(8.0) && roomy.cell < px(14.0), "{roomy:?}");
    assert!(width_of(roomy) <= px(560.0) + px(0.01));
}

#[test]
fn a_narrow_grid_keeps_the_minimum_cell_and_drops_old_weeks() {
    for width in [272.0, 224.0, 120.0, 9.0] {
        let geometry = GridGeometry::fit(px(width), GAP, RANGE);
        assert!(geometry.weeks < HEATMAP_WEEKS && geometry.weeks >= 1, "{width}: {geometry:?}");
        assert!(geometry.cell >= px(8.0) && geometry.cell <= px(14.0), "{width}: {geometry:?}");
        assert!(width_of(geometry) <= px(width) + px(0.01), "{width}: {geometry:?}");
        assert_eq!(geometry.first_week() + geometry.weeks, HEATMAP_WEEKS);
    }
    assert_eq!(GridGeometry::fit(px(-5.0), GAP, RANGE).weeks, 1, "a collapsed sidebar still lays out");
}

#[test]
fn month_labels_never_overlap_and_the_later_month_wins() {
    let geometry = GridGeometry::fit(px(400.0), GAP, RANGE);
    let labels: Vec<MonthLabel> = [(10, 11), (11, 12), (15, 1), (19, 2), (20, 3), (52, 4)]
        .map(|(week, month)| MonthLabel { week: week + geometry.first_week() - 10, month })
        .into_iter()
        .filter(|label| label.week < HEATMAP_WEEKS)
        .collect();
    let placed = geometry.place_labels(&labels, px(26.0));
    let months: Vec<i8> = placed.iter().map(|label| label.month).collect();
    assert!(!months.contains(&11), "the crowded leading month is dropped: {months:?}");
    assert!(months.contains(&12) && months.contains(&1));
    for pair in placed.windows(2) {
        let end = geometry.step() * pair[0].column as f32 + pair[0].width;
        assert!(end <= geometry.step() * pair[1].column as f32, "{placed:?}");
        assert!(pair[0].width >= px(26.0) - geometry.step(), "{placed:?}");
    }
    assert!(placed.iter().all(|label| label.column < geometry.weeks));
}

/// Monday, 16 November 2026.
fn today() -> Date {
    jiff::civil::date(2026, 11, 16)
}

/// A year in which day `n` before today has `n % 5` activities.
fn year() -> ActivityHeatmap {
    let days = (0..360).flat_map(|back| std::iter::repeat_n(today() - crate::time::days(back), (back % 5) as usize));
    ActivityHeatmap::of_days(days, today())
}

#[test]
fn every_view_tells_the_counts_of_the_grid() {
    let heatmap = year();
    let seen: BTreeMap<Date, u32> = visible_days(&heatmap).map(|day| (day.date, day.count)).collect();
    assert_eq!(seen.values().sum::<u32>() as usize, heatmap.total());
    assert_eq!(visible_days(&heatmap).count(), seen.len(), "each day once");
    for days in [groves(&heatmap, 99).into_iter().flat_map(|grove| grove.days).collect::<Vec<_>>(), weeks(&heatmap, HEATMAP_WEEKS).concat()] {
        assert_eq!(days.iter().map(|day| (day.date, day.count)).collect::<BTreeMap<_, _>>(), seen);
        assert_eq!(days.len(), seen.len());
    }
}

#[test]
fn groves_are_whole_months_ending_with_this_one() {
    let groves = groves(&year(), GROVE_MONTHS);
    assert_eq!(groves.iter().map(|grove| grove.month.month()).collect::<Vec<_>>(), [9, 10, 11]);
    assert_eq!(groves.iter().map(|grove| grove.days.len()).collect::<Vec<_>>(), [30, 31, 16], "no day after today");
}

#[test]
fn recent_weeks_end_with_today_and_the_busiest_week_is_the_tallest() {
    let heatmap = ActivityHeatmap::of_days(std::iter::repeat_n(today(), 9).chain([today() - crate::time::days(8)]), today());
    let weeks = weeks(&heatmap, 3);
    assert_eq!((weeks.len(), weeks[0].len(), weeks[2].len()), (3, DAYS_PER_WEEK, 2));
    assert_eq!(weeks[2].last().map(|day| day.date), Some(today()));
    assert_eq!(week_levels(&weeks), [(0, 0), (1, 1), (9, MAX_ACTIVITY_LEVEL)]);
}

#[test]
fn columns_fit_the_width_and_never_vanish() {
    assert_eq!(columns_in(px(100.0), px(20.0), px(0.0), 26), 5);
    assert_eq!(columns_in(px(100.0), px(9.0), px(1.0), 4), 4);
    assert_eq!(columns_in(px(-4.0), px(20.0), px(1.0), 26), 1);
}

#[test]
fn stars_stay_in_their_sky_and_lines_join_days_that_follow_each_other() {
    let heatmap = ActivityHeatmap::of_days([0, 1, 2, 4, 6, 7].map(|back| today() - crate::time::days(back)), today());
    let days: Vec<_> = weeks(&heatmap, SKY_WEEKS).concat();
    for (week, days) in weeks(&heatmap, SKY_WEEKS).iter().enumerate() {
        for day in days {
            let (x, y) = star(day.date, week, SKY_WEEKS);
            assert!((0.0..1.0).contains(&x) && (0.0..1.0).contains(&y), "{:?} at {x}, {y}", day.date);
            assert_eq!(star(day.date, week, SKY_WEEKS), (x, y), "a star stays where it is");
        }
    }
    let joined = joined(&days);
    assert_eq!(joined.len(), 3, "two in the last run of three days, one in the pair before");
    assert!(joined.iter().all(|(a, b)| days[*a].count > 0 && days[*b].count > 0 && days[*a].date + crate::time::days(1) == days[*b].date));
}

#[test]
fn every_day_of_the_rings_has_its_own_place() {
    let mut places = HashSet::new();
    for week in 0..HEATMAP_WEEKS {
        for row in 0..DAYS_PER_WEEK {
            let (x, y) = ring_point(week, row);
            assert!((0.0..1.0).contains(&x) && (0.0..1.0).contains(&y));
            assert!(places.insert(((x * 1_000.0) as i32, (y * 1_000.0) as i32)), "two days share a place");
        }
    }
    let (x, y) = ring_point(0, DAYS_PER_WEEK - 1);
    assert!((x - 0.5).abs() < 0.001 && y < 0.1, "the year starts at twelve o'clock");
}
