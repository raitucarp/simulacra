//! Cadence card of the active network: the most recent weeks that fit the sidebar (up to a
//! year) as the classic grid (Sunday-first rows, square cells sized from the width), or one
//! of the other views (WS4, `cadence`). Hovering a day shows "N posts on <date>"; clicking it
//! filters the feed.

use std::rc::Rc;

use super::cadence::{render_cadence_view, render_view_picker, DayMarks, DaySummary, PickCadenceView};
use super::heatmap_chrome::{render_heatmap_header, render_legend, render_subtitle};
use super::heatmap_grid::CadenceGrid;
use super::section::render_divided_section;
use crate::domain::activity::ActivityHeatmap;
use crate::domain::preferences::CadenceView;
use crate::theme::ThemeTokens;
use crate::ui::features::day_filter::{activity_summary, day_summary};
use jiff::civil::Date;
use gpui_kit::*;

/// Callback fired with the clicked calendar day.
pub type ClickDayCallback = Rc<dyn Fn(Date, &mut Window, &mut App) + 'static>;

/// Inputs of the cadence heatmap section.
pub struct HeatmapParams<'a> {
    pub heatmap: &'a ActivityHeatmap,
    /// Day the feed is currently filtered to, highlighted in the grid.
    pub selected: Option<Date>,
    pub on_click_day: ClickDayCallback,
    pub view: CadenceView,
    /// Picks another view (`None` while the Journey is off: no menu).
    pub on_pick_view: Option<PickCadenceView>,
    /// The days count posts alone (else reviews or focus too, so they say "activity").
    pub posts_only: bool,
}

/// Renders the clickable cadence heatmap section.
pub fn render_clickable_heatmap(params: HeatmapParams<'_>, theme: &ThemeTokens) -> impl IntoElement {
    let heatmap = params.heatmap;
    let summary: DaySummary = if params.posts_only { day_summary } else { activity_summary };
    let marks = DayMarks { heatmap: heatmap.clone(), selected: params.selected, on_click_day: params.on_click_day, summary, theme: theme.clone() };
    let view = render_cadence_view(params.view, marks.clone()).unwrap_or_else(|| CadenceGrid(marks).into_any_element());
    let picker = params.on_pick_view.map(|on_pick| render_view_picker(params.view, on_pick));
    render_divided_section(theme)
        .child(render_heatmap_header(heatmap.total(), params.posts_only, picker, theme))
        .child(render_subtitle(heatmap, params.selected, summary, theme))
        .child(view)
        .child(render_legend(theme))
}
