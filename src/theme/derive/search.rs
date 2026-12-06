//! Palette-independent sizes of the Search page (epic Q) and of a code block's output panel
//! (P6).

use crate::theme::ThemeTokens;
use gpui_kit::px;

/// The Search page column, the tallest a run's output shows before it scrolls, and the
/// workspace welcome and rename dialog.
pub(super) fn apply_search_layout(t: &mut ThemeTokens) {
    set_tokens!(t {
        search_page_max_width: px(760.0),
        code_output_max_height: px(220.0),
        workspace_welcome_max_width: px(560.0), workspace_welcome_art_width: px(300.0), workspace_tile_width: px(168.0), workspace_rename_width: px(340.0), titlebar_drag_min_width: px(32.0), // workspaces
    });
}
