//! The year's rings: the year runs clockwise, one ring per weekday, a dot per day, and the
//! total in the middle.

use super::layout::ring_point;
use super::DayMarks;
use crate::domain::activity::{DAYS_PER_WEEK, HEATMAP_WEEKS};
use crate::ui::components::measured_width;
use gpui_kit::*;

const ID: &str = "cadence-rings";
const PREFIX: &str = "cadence-ring";
const HALF: f32 = 2.0;

/// The rings, as large as the sidebar lets them be.
#[derive(IntoElement)]
pub(super) struct YearRings(pub DayMarks);

impl RenderOnce for YearRings {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (measured, probe) = measured_width(ID, window, cx);
        let (marks, theme) = (&self.0, &self.0.theme);
        let side = measured.unwrap_or(theme.right_sidebar_min).min(theme.cadence_ring_max);
        let size = theme.cadence_window;
        let dots: Vec<Stateful<Div>> = (0..HEATMAP_WEEKS)
            .flat_map(|week| (0..DAYS_PER_WEEK).map(move |row| (week, row)))
            .filter_map(|(week, row)| marks.heatmap.day(week, row).map(|day| (day, ring_point(week, row))))
            .map(|(day, (x, y))| marks.mark(PREFIX, day).absolute().left(side * x - size / HALF).top(side * y - size / HALF).size(size).rounded(theme.radius_full).bg(marks.fill(&day)))
            .collect();
        let total = div().font_family(theme.font_family_display.clone()).text_size(theme.font_size_lg).font_weight(FontWeight::BOLD).text_color(theme.text_primary).child(marks.heatmap.total().to_string());
        let middle = div().absolute().inset_0().flex().items_center().justify_center().child(total);
        let rings = div().relative().flex_none().size(side).child(middle).children(dots);
        div().relative().w_full().flex().justify_center().child(probe).child(rings)
    }
}
