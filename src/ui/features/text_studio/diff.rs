//! A stage's before and after as a word diff, with its counts.

use super::{tr, StudioView};
use crate::domain::text_ops::{word_diff, Stage};
use crate::ui::features::data::{render_diff, render_stats};
use gpui_kit::*;

/// What `stage` changed.
pub(super) fn stage_diff(stage: &Stage, view: &StudioView) -> Div {
    let theme = &view.theme;
    let ops = word_diff(&stage.input, &stage.output);
    let label = div().text_size(theme.font_size_2xs).font_weight(FontWeight::SEMIBOLD).text_color(theme.text_muted).child(tr("studio.before_after"));
    let top = div().flex().items_center().justify_between().gap(theme.control_gap).child(label).child(render_stats(&ops, theme));
    div().flex().flex_col().gap(theme.spacing_xs).child(top).child(render_diff(&ops, theme))
}
