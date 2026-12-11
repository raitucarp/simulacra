//! A word diff shown inline (one flowing text, the history sheet's) or side by side: the text
//! before with what was removed struck through, the text after with what was added tinted.

use crate::domain::data::history::DiffOp;
use crate::theme::ThemeTokens;
use crate::ui::features::data::render_diff;
use gpui_kit::*;
use std::ops::Range;

/// How the place shows a diff.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DiffMode {
    #[default]
    Inline,
    SideBySide,
}

impl DiffMode {
    pub const ALL: [Self; 2] = [Self::Inline, Self::SideBySide];

    /// Stable key (locale keys `versions.diff.<key>`, dev ids).
    pub const fn key(self) -> &'static str {
        match self {
            Self::Inline => "inline",
            Self::SideBySide => "side_by_side",
        }
    }
}

/// One side's text: the runs it keeps, the ones it marks styled.
pub(super) fn side_text(ops: &[DiffOp], before: bool, style: HighlightStyle) -> (String, Vec<(Range<usize>, HighlightStyle)>) {
    let mut text = String::new();
    let mut runs = Vec::new();
    for op in ops {
        let (run, marked) = match op {
            DiffOp::Same(t) => (t, false),
            DiffOp::Removed(t) if before => (t, true),
            DiffOp::Added(t) if !before => (t, true),
            _ => continue,
        };
        let start = text.len();
        text.push_str(run);
        if marked {
            runs.push((start..text.len(), style));
        }
    }
    (text, runs)
}

fn pane(text: (String, Vec<(Range<usize>, HighlightStyle)>), theme: &ThemeTokens) -> Div {
    div()
        .flex_1()
        .min_w_0()
        .min_h(theme.history_diff_min_height)
        .p(theme.spacing_sm)
        .rounded(theme.radius_md)
        .bg(theme.bg_app)
        .border(theme.border_width_hairline)
        .border_color(theme.border_subtle)
        .text_size(theme.font_size_sm)
        .line_height(relative(theme.line_height_body))
        .text_color(theme.text_primary)
        .child(StyledText::new(text.0).with_highlights(text.1))
}

/// Before and after, beside each other (stacked where the place is narrow).
pub fn render_side_by_side(ops: &[DiffOp], theme: &ThemeTokens) -> Div {
    let strike = StrikethroughStyle { thickness: theme.border_width_hairline, color: Some(theme.accent_danger.into()) };
    let removed = HighlightStyle { color: Some(theme.accent_danger_text.into()), strikethrough: Some(strike), ..HighlightStyle::default() };
    let added = HighlightStyle { color: Some(theme.accent_success_text.into()), background_color: Some(theme.accent_success_subtle.into()), ..HighlightStyle::default() };
    div().w_full().flex().flex_wrap().gap(theme.control_gap).child(pane(side_text(ops, true, removed), theme)).child(pane(side_text(ops, false, added), theme))
}

/// `ops` in `mode`.
pub(super) fn render_ops(ops: &[DiffOp], mode: DiffMode, theme: &ThemeTokens) -> Div {
    match mode {
        DiffMode::Inline => render_diff(ops, theme),
        DiffMode::SideBySide => render_side_by_side(ops, theme),
    }
}

/// The Inline / Side by side switch.
pub(super) fn mode_switch(mode: DiffMode, on_event: &super::VersionsAction, theme: &ThemeTokens) -> Div {
    use gpui_kit::component::button::{Button, ButtonVariants};
    use gpui_kit::component::{Selectable, Sizable};
    let buttons = DiffMode::ALL.map(|choice| {
        let click = super::send(on_event, super::VersionsEvent::DiffMode(choice));
        let label = crate::ui::features::data::tr(&format!("versions.diff.{}", choice.key()));
        Button::new(crate::ui::dev_ids::item(crate::ui::dev_ids::VERSIONS_DIFF_MODE, choice.key())).ghost().xsmall().selected(mode == choice).label(label).on_click(move |_, w, cx| click(w, cx))
    });
    div().flex().items_center().gap(theme.spacing_2xs).children(buttons)
}
