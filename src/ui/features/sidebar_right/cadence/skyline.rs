//! The skyline: a building per week, taller and better roofed the busier the week was, with
//! a window for each of its days.

use super::layout::{columns_in, week_levels, weeks, SKYLINE_WEEKS};
use super::DayMarks;
use crate::domain::activity::HeatmapDay;
use crate::ui::components::measured_width;
use crate::ui::illustration::{Illustration, JourneyArt};
use gpui_kit::*;

const ID: &str = "cadence-skyline";
const PREFIX: &str = "cadence-window";
/// How much taller a floor is per level of its week, in window sizes.
const FLOOR_PER_LEVEL: f32 = 0.45;

/// The street.
#[derive(IntoElement)]
pub(super) struct Skyline(pub DayMarks);

impl Skyline {
    /// A building: its roof, then its days with the first one at the ground.
    fn building(&self, days: &[HeatmapDay], level: u8, width: Pixels) -> Div {
        let theme = &self.0.theme;
        let floor = theme.cadence_window * (1.0 + FLOOR_PER_LEVEL * f32::from(level));
        let windows = days.iter().rev().map(|day| self.0.mark(PREFIX, *day).w_full().h(floor).rounded(theme.radius_xs).bg(self.0.fill(day)));
        let wall = div().w(width).flex().flex_col().gap(theme.heatmap_cell_gap).p(theme.heatmap_cell_gap).bg(theme.bg_elevated).rounded_t(theme.radius_xs).children(windows);
        div().flex_none().flex().flex_col().items_center().child(Illustration::journey(JourneyArt::Roof(level)).width(width)).child(wall)
    }
}

impl RenderOnce for Skyline {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (measured, probe) = measured_width(ID, window, cx);
        let theme = self.0.theme.clone();
        let (gap, min, max) = (theme.heatmap_cell_gap * 2.0, theme.cadence_building_min, theme.cadence_building_max);
        let width = measured.unwrap_or(theme.right_sidebar_min);
        let shown = columns_in(width, min, gap, SKYLINE_WEEKS);
        let building = ((width - gap * (shown as f32 - 1.0)) / shown as f32).clamp(min, max);
        let weeks = weeks(&self.0.heatmap, shown);
        let levels = week_levels(&weeks);
        let buildings: Vec<Div> = weeks.iter().zip(levels).map(|(days, (_, level))| self.building(days, level, building)).collect();
        div()
            .relative()
            .w_full()
            .min_h(theme.cadence_skyline_height)
            .flex()
            .items_end()
            .justify_end()
            .gap(gap)
            .border_b(theme.border_width_hairline)
            .border_color(theme.border)
            .child(probe)
            .children(buildings)
    }
}
