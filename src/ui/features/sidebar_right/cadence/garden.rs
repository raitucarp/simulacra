//! The garden: as many recent weeks as fit, a bed of seven rows, and a flower per day that
//! opens with the day's activity (bare soil on a quiet one).

use super::layout::{columns_in, weeks};
use super::DayMarks;
use crate::domain::activity::{weekday_row, DAYS_PER_WEEK, HEATMAP_WEEKS};
use crate::ui::components::measured_width;
use crate::ui::illustration::{Illustration, JourneyArt};
use gpui_kit::*;

const ID: &str = "cadence-garden";
const PREFIX: &str = "cadence-flower";

/// The bed.
#[derive(IntoElement)]
pub(super) struct GardenBed(pub DayMarks);

impl RenderOnce for GardenBed {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (measured, probe) = measured_width(ID, window, cx);
        let theme = &self.0.theme;
        let size = theme.cadence_flower;
        let shown = columns_in(measured.unwrap_or(theme.right_sidebar_min), size, theme.heatmap_cell_gap, HEATMAP_WEEKS);
        let columns: Vec<Div> = weeks(&self.0.heatmap, shown)
            .into_iter()
            .map(|days| {
                let flowers = (0..DAYS_PER_WEEK).map(|row| match days.iter().find(|day| weekday_row(day.date) == row) {
                    Some(day) => self.0.mark(PREFIX, *day).child(Illustration::journey(JourneyArt::Flower(row, day.level)).width(size)).into_any_element(),
                    None => div().size(size).into_any_element(),
                });
                div().flex().flex_col().children(flowers)
            })
            .collect();
        div().relative().w_full().flex().justify_end().gap(theme.heatmap_cell_gap).child(probe).children(columns)
    }
}
