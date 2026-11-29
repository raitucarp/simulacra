//! The forest: the last months as groves, a tree per day. How grown a tree is tells how
//! active its day was, and it stands in the season of its month.

use super::layout::{groves, MonthGrove, GROVE_MONTHS};
use super::DayMarks;
use crate::domain::journey::forest::Season;
use crate::ui::features::day_filter::month_label;
use crate::ui::illustration::{Illustration, JourneyArt};
use gpui_kit::*;

const PREFIX: &str = "cadence-tree";

pub(super) fn forest(marks: &DayMarks) -> Div {
    let theme = &marks.theme;
    div().w_full().flex().flex_col().gap(theme.spacing_xs).children(groves(&marks.heatmap, GROVE_MONTHS).iter().map(|grove| month(grove, marks)))
}

fn month(grove: &MonthGrove, marks: &DayMarks) -> Div {
    let theme = &marks.theme;
    let season = Season::of_month(grove.month.month());
    // A tree's growth stage is its day's level: a seed on a quiet day, a full crown on the busiest.
    let trees = grove.days.iter().map(|day| marks.mark(PREFIX, *day).child(Illustration::journey(JourneyArt::Tree(season, day.level)).width(theme.cadence_tree)));
    let label = div().flex_none().w(theme.heatmap_label_width).text_size(theme.font_size_2xs).text_color(theme.text_muted).child(month_label(grove.month.month()));
    div().w_full().flex().items_start().child(label).child(div().flex_1().min_w_0().flex().flex_wrap().items_end().children(trees))
}
