//! [`GuidesHost`]: what the shell keeps for the visual guides: which "How this works" cards
//! were put away, the tour's step, and what of them has the keyboard.

use crate::state::AppState;
use crate::ui::features::guides::{set_guides_visible, GuideState};
use gpui_kit::{App, FocusHandle};

/// The guides of one window.
pub struct GuidesHost {
    pub cards: GuideState,
    /// The step the tour shows.
    pub tour_step: usize,
    pub tour_focus: FocusHandle,
    /// The guide card asked for with F1 takes the keyboard (and is announced).
    pub card_focus: FocusHandle,
    /// The last "Test connection" (the tour's "Connect a model" step, P13).
    pub connect_test: crate::ui::features::onboarding::ConnectTest,
    /// The tour's name fields, while the tour asks the user's name (U-59).
    pub name: Option<crate::ui::features::onboarding::NameView>,
}

impl GuidesHost {
    /// The remembered guides; also applies the preference to the "?" marks.
    pub fn load(state: &AppState, cx: &mut App) -> Self {
        set_guides_visible(state.preferences().appearance.guides);
        Self { cards: GuideState::new(state.dismissed_guides()), tour_step: 0, tour_focus: cx.focus_handle(), card_focus: cx.focus_handle(), connect_test: Default::default(), name: None }
    }
}
