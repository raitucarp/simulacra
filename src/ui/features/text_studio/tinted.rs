//! The text under a lens: each mark a tint of its kind's colour, stronger as its level rises.
//! Read-only; overlapping marks keep the first.

use crate::domain::text_ops::lens::{Mark, MarkKind};
use crate::theme::color::with_alpha;
use crate::theme::ThemeTokens;
use gpui_kit::*;
use std::ops::Range;

/// The colour of a kind.
pub(super) fn kind_colour(kind: MarkKind, theme: &ThemeTokens) -> Rgba {
    match kind {
        MarkKind::Deviation | MarkKind::Heat => theme.accent_brand,
        MarkKind::Parallel | MarkKind::Repetition => theme.accent_dialectic,
        MarkKind::Figure | MarkKind::Ease => theme.accent_success,
        MarkKind::Ground => theme.border_strong,
        MarkKind::Stress => theme.warning,
        MarkKind::Alliteration => theme.info,
        MarkKind::Assonance => theme.accent_agent,
    }
}

/// A level (0–100) as one of the four tint strengths.
fn alpha(level: u8, theme: &ThemeTokens) -> f32 {
    let alphas = [theme.cadence_alpha_1, theme.cadence_alpha_2, theme.cadence_alpha_3, theme.cadence_alpha_4];
    alphas[(usize::from(level) * alphas.len() / 101).min(alphas.len() - 1)]
}

/// The marks as highlights: in order, inside `len`, never overlapping.
fn highlights(marks: &[Mark], len: usize, theme: &ThemeTokens) -> Vec<(Range<usize>, HighlightStyle)> {
    let mut sorted: Vec<&Mark> = marks.iter().filter(|mark| mark.range.start < mark.range.end && mark.range.end <= len).collect();
    sorted.sort_by_key(|mark| (mark.range.start, mark.range.end));
    let mut end = 0;
    sorted
        .into_iter()
        .filter(|mark| {
            let free = mark.range.start >= end;
            if free {
                end = mark.range.end;
            }
            free
        })
        .map(|mark| {
            let fill = with_alpha(kind_colour(mark.kind, theme), alpha(mark.level, theme));
            (mark.range.clone(), HighlightStyle { background_color: Some(fill.into()), ..HighlightStyle::default() })
        })
        .collect()
}

/// `text` with `marks` tinted.
pub(super) fn tinted_text(id: impl Into<ElementId>, text: &str, marks: &[Mark], theme: &ThemeTokens) -> Stateful<Div> {
    let runs = highlights(marks, text.len(), theme);
    div()
        .id(id)
        .w_full()
        .p(theme.spacing_sm)
        .rounded(theme.radius_md)
        .bg(theme.bg_app)
        .border(theme.border_width_hairline)
        .border_color(theme.border_subtle)
        .text_size(theme.font_size_sm)
        .line_height(relative(theme.line_height_body))
        .text_color(theme.text_primary)
        .child(StyledText::new(text.to_string()).with_highlights(runs))
}

#[cfg(test)]
mod tests {
    use super::{alpha, highlights, Mark, MarkKind, Range, ThemeTokens};

    #[test]
    fn overlapping_and_outside_marks_are_dropped() {
        let theme = ThemeTokens::default();
        let marks = [Mark::new(0..5, MarkKind::Heat, 90), Mark::new(3..8, MarkKind::Heat, 10), Mark::new(6..9, MarkKind::Stress, 50), Mark::new(8..40, MarkKind::Ease, 50)];
        let runs: Vec<Range<usize>> = highlights(&marks, 10, &theme).into_iter().map(|(range, _)| range).collect();
        assert_eq!(runs, vec![0..5, 6..9]);
    }

    #[test]
    fn stronger_levels_tint_more() {
        let theme = ThemeTokens::default();
        assert!(alpha(100, &theme) >= alpha(0, &theme));
    }
}
