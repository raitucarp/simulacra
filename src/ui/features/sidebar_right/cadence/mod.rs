//! The other ways to see the cadence (WS4): a forest with a tree per day, a garden, a skyline
//! of weeks, a constellation and the year's rings. Every view shows the same days and counts
//! as the classic grid; hovering, clicking and filtering work the same on each.

mod constellation;
mod forest;
mod garden;
pub mod layout;
mod picker;
mod rings;
mod skyline;

pub(super) use picker::render_view_picker;
pub use picker::{view_menu_spec, PickCadenceView};

use super::heatmap::ClickDayCallback;
use super::heatmap_chrome::level_color;
use crate::domain::activity::{ActivityHeatmap, HeatmapDay};
use crate::domain::preferences::CadenceView;
use crate::theme::ThemeTokens;
use crate::ui::components::DevId;
use crate::ui::dev_ids;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;
use jiff::civil::Date;
use std::rc::Rc;

/// What a day's tooltip says.
pub type DaySummary = fn(Date, u32) -> String;

/// The days of a view and what they do.
#[derive(Clone)]
pub(super) struct DayMarks {
    pub heatmap: ActivityHeatmap,
    pub selected: Option<Date>,
    pub on_click_day: ClickDayCallback,
    pub summary: DaySummary,
    pub theme: ThemeTokens,
}

impl DayMarks {
    /// A clickable mark of `day` with its tooltip; the selected day wears a ring.
    pub(super) fn mark(&self, prefix: &'static str, day: HeatmapDay) -> Stateful<Div> {
        let on_click = Rc::clone(&self.on_click_day);
        let index = self.heatmap.index_of(day.date).unwrap_or_default();
        let (summary, HeatmapDay { date, count, .. }) = (self.summary, day);
        let theme = &self.theme;
        div()
            .id(ElementId::NamedInteger(prefix.into(), index as u64))
            .flex_none()
            .cursor_pointer()
            .when(self.selected == Some(date), |mark| mark.rounded(theme.radius_sm).bg(theme.selection))
            .tooltip(move |window, cx| Tooltip::new(summary(date, count)).build(window, cx))
            .on_click(move |_, window, cx| on_click(date, window, cx))
    }

    /// The fill of `day` by its level (the selected day stands out).
    pub(super) fn fill(&self, day: &HeatmapDay) -> Rgba {
        if self.selected == Some(day.date) { self.theme.text_primary } else { level_color(day.level, &self.theme) }
    }
}

/// The chosen view (`None` for the classic grid, which draws itself).
pub(super) fn render_cadence_view(view: CadenceView, marks: DayMarks) -> Option<AnyElement> {
    let body = match view {
        CadenceView::Grid => return None,
        CadenceView::Forest => forest::forest(&marks).into_any_element(),
        CadenceView::Garden => garden::GardenBed(marks).into_any_element(),
        CadenceView::Skyline => skyline::Skyline(marks).into_any_element(),
        CadenceView::Constellation => constellation::constellation(&marks).into_any_element(),
        CadenceView::Rings => rings::YearRings(marks).into_any_element(),
    };
    Some(div().dev_id(dev_ids::CADENCE_VIEW).w_full().child(body).into_any_element())
}
