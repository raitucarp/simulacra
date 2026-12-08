//! Palette-independent sizes of the "Agent from a description" sheet.

use crate::theme::ThemeTokens;
use gpui_kit::px;

/// The card, its prompt column and mode tabs, the hero and chip art, the state art, the
/// preview avatar, the panel cards and the trait bars.
pub(super) fn apply_conjure_layout(t: &mut ThemeTokens) {
    set_tokens!(t {
        conjure_sheet_width: px(1000.0), conjure_sheet_height: px(660.0), conjure_prompt_width: px(420.0), conjure_tabs_width: px(240.0),
        conjure_hero_art_width: px(96.0), conjure_chip_width: px(122.0), conjure_chip_art_width: px(40.0), conjure_state_art_width: px(176.0),
        conjure_avatar_size: px(64.0), conjure_card_width: px(170.0), conjure_card_avatar_size: px(40.0),
        conjure_bar_height: px(6.0), conjure_bar_label_width: px(112.0), conjure_bar_value_width: px(28.0),
    });
}
