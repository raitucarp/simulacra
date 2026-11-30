//! The constellation: a star per day over the last weeks, brighter and larger the more active
//! it was, with a line between active days that follow each other.

use super::layout::{joined, star, weeks, SKY_WEEKS};
use super::DayMarks;
use crate::domain::activity::{HeatmapDay, MAX_ACTIVITY_LEVEL};
use crate::ui::features::insights::chart::paint::StrokeBatch;
use crate::ui::features::mind_graph::viewport::Frame;
use gpui_kit::*;

const PREFIX: &str = "cadence-star";
const HALF: f32 = 2.0;

pub(super) fn constellation(marks: &DayMarks) -> Div {
    let theme = &marks.theme;
    let days: Vec<(HeatmapDay, (f32, f32))> = weeks(&marks.heatmap, SKY_WEEKS).into_iter().enumerate().flat_map(|(week, days)| days.into_iter().map(move |day| (day, star(day.date, week, SKY_WEEKS)))).collect();
    let stars = days.iter().map(|(day, at)| star_mark(marks, *day, *at));
    let lines: Vec<((f32, f32), (f32, f32))> = {
        let only: Vec<HeatmapDay> = days.iter().map(|(day, _)| *day).collect();
        joined(&only).into_iter().map(|(a, b)| (days[a].1, days[b].1)).collect()
    };
    div().relative().w_full().h(theme.cadence_sky_height).rounded(theme.radius_md).bg(theme.bg_elevated).overflow_hidden().child(line_canvas(lines, marks)).children(stars)
}

/// A star, its place the middle of a square as large as the largest star.
fn star_mark(marks: &DayMarks, day: HeatmapDay, (x, y): (f32, f32)) -> Stateful<Div> {
    let theme = &marks.theme;
    let (smallest, largest) = (theme.cadence_star_min, theme.cadence_star_max);
    let size = smallest + (largest - smallest) * (f32::from(day.level) / f32::from(MAX_ACTIVITY_LEVEL));
    let dot = div().size(size).rounded(theme.radius_full).bg(marks.fill(&day));
    marks.mark(PREFIX, day).absolute().left(relative(x)).top(relative(y)).ml(-largest / HALF).mt(-largest / HALF).size(largest).flex().items_center().justify_center().child(dot)
}

fn line_canvas(lines: Vec<((f32, f32), (f32, f32))>, marks: &DayMarks) -> impl IntoElement {
    let (width, colour) = (marks.theme.border_width_hairline, marks.theme.accent_success_border);
    canvas(|_, _, _| (), move |bounds, (), window, _| {
        let frame = Frame::from(bounds);
        let place = |(x, y): (f32, f32)| (frame.x + x * frame.width, frame.y + y * frame.height);
        let mut batch = StrokeBatch::new(width, colour);
        lines.iter().for_each(|(a, b)| batch.line(place(*a), place(*b), window));
        batch.finish(window);
    })
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}
