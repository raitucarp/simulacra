//! Palette-independent sizes of the Alchemy node editor.

use crate::theme::ThemeTokens;
use gpui_kit::px;

/// A node (its width at zoom 1, header, socket rows, socket dots, live preview strip), the
/// bench grid, the minimap, the properties sidebar, links and reroute dots, the Add menu,
/// recipe and graph cards with their pictures, a family's picture, and a number stepper's value.
pub(super) fn apply_alchemy_layout(t: &mut ThemeTokens) {
    set_tokens!(t {
        alchemy_node_width: px(216.0), alchemy_header_height: px(28.0), alchemy_row_height: px(22.0), alchemy_socket_size: px(10.0),
        alchemy_preview_height: px(44.0), alchemy_grid_step: px(24.0), alchemy_minimap_width: px(168.0), alchemy_minimap_height: px(112.0),
        alchemy_sidebar_width: px(300.0), alchemy_link_width: px(2.0), alchemy_reroute_size: px(10.0), alchemy_add_width: px(300.0),
        alchemy_add_height: px(360.0), alchemy_card_width: px(184.0), alchemy_card_art_height: px(96.0), alchemy_family_art_width: px(72.0), alchemy_stepper_width: px(40.0),
    });
}
