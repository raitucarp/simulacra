//! Palette-independent sizes of the visual guides: the "How this works" card, the onboarding
//! tour, and the coach marks with their popover.

use crate::theme::ThemeTokens;
use gpui_kit::px;

/// Every guide size token.
pub(super) fn apply_guides_layout(t: &mut ThemeTokens) {
    set_tokens!(t {
        guide_card_art_height: px(108.0), guide_point_icon_size: px(24.0), guide_point_min_width: px(200.0),
        guide_step_dot_width: px(8.0), guide_tour_width: px(560.0), guide_tour_art_height: px(208.0), guide_tour_text_height: px(92.0),
        coach_popover_width: px(288.0), coach_art_height: px(104.0),
    });
}
