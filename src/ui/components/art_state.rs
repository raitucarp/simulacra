//! An illustrated state (sb D3): themed art on a tinted backdrop over an optional title and a hint, centred. Used
//! by empty states, notices (no key, offline, a failure) and work in progress, so every
//! screen says "nothing here yet" or "something went wrong" the same way. P18: an optional
//! action slot under the hint offers the next step ([`ArtAction`]).

use super::art_action::{action_row, ArtAction};
use super::hero::art_backdrop;
use crate::theme::ThemeTokens;
use crate::ui::illustration::Illustration;
use gpui_kit::*;

/// What the state says, and what it offers to do.
pub struct ArtState {
    pub art: Illustration,
    pub title: Option<String>,
    pub hint: String,
    /// The next step, as a filled button.
    pub primary: Option<ArtAction>,
    /// Another way forward, as an outlined button.
    pub secondary: Option<ArtAction>,
}

impl ArtState {
    /// Art and a hint, without a title.
    pub fn hint(art: Illustration, hint: impl Into<String>) -> Self {
        Self { art, title: None, hint: hint.into(), primary: None, secondary: None }
    }

    /// Art, a title and a hint.
    pub fn titled(art: Illustration, title: impl Into<String>, hint: impl Into<String>) -> Self {
        Self { title: Some(title.into()), ..Self::hint(art, hint) }
    }

    /// The state with `action` as its next step.
    pub fn action(self, action: impl Into<Option<ArtAction>>) -> Self {
        Self { primary: action.into(), ..self }
    }

    /// The state with `action` as its other way forward.
    pub fn secondary(self, action: impl Into<Option<ArtAction>>) -> Self {
        Self { secondary: action.into(), ..self }
    }
}

/// The state as a centred column; callers may chain more children (a "Learn more" link).
pub fn art_state(state: ArtState, theme: &ThemeTokens) -> Div {
    let title = state.title.map(|title| {
        div()
            .font_family(theme.font_family_display.clone())
            .text_size(theme.font_size_md)
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(theme.text_primary)
            .text_center()
            .child(title)
    });
    let hint = div()
        .max_w(theme.reader_measure_narrow_width)
        .text_size(theme.font_size_sm)
        .text_color(theme.text_muted)
        .text_center()
        .line_height(relative(theme.line_height_body))
        .child(state.hint);
    let actions = action_row(state.primary, state.secondary, theme);
    div().flex().flex_col().items_center().gap(theme.stack_gap).child(art_backdrop(state.art, theme)).children(title).child(hint).children(actions)
}

/// A small illustrated note inside a card or a sheet whose list is empty.
pub fn art_note(art: Illustration, hint: impl Into<String>, theme: &ThemeTokens) -> Div {
    art_state(ArtState::hint(art.width(theme.art_compact_width), hint), theme).w_full().py(theme.spacing_sm)
}
