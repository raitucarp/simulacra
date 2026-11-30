//! Palette-independent sizes of the in-app documentation (WS6).

use crate::theme::ThemeTokens;
use gpui_kit::px;

/// The page tree, the contents rail, captures, cards, steps and list markers.
pub(super) fn apply_docs_layout(t: &mut ThemeTokens) {
    set_tokens!(t {
        docs_tree_width: px(248.0), docs_toc_width: px(212.0), docs_drawer_width: px(288.0),
        docs_search_width: px(280.0),
        // Captures of panels and of single controls (whole windows fill the column)
        docs_shot_medium_width: px(560.0), docs_shot_small_width: px(360.0),
        docs_grid_min_width: px(200.0), docs_card_min_width: px(232.0),
        docs_step_marker_size: px(24.0), docs_list_marker_width: px(22.0),
        docs_tree_indent: px(14.0), docs_art_height: px(132.0), docs_card_art_height: px(56.0),
    });
}
