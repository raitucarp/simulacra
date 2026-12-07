//! Palette-independent sizes of research canvases.

use crate::theme::ThemeTokens;
use gpui_kit::px;

/// The side shelf, minimap, connection handles and strokes, the radial type picker, the
/// outline and inspector, the dot grid, template cards and the snapping reach (pixels).
pub(super) fn apply_canvas_layout(t: &mut ThemeTokens) {
    set_tokens!(t {
        canvas_shelf_width: px(264.0), canvas_minimap_width: px(184.0), canvas_minimap_height: px(120.0),
        canvas_handle_size: px(12.0), canvas_link_thin: px(1.25), canvas_link_regular: px(2.0), canvas_link_bold: px(3.5),
        canvas_arrow_size: px(10.0), canvas_dash_length: px(8.0), canvas_radial_size: px(184.0), canvas_radial_button: px(40.0),
        canvas_link_icon_size: px(28.0), canvas_outline_width: px(220.0), canvas_inspector_width: px(468.0), canvas_grid_dot: px(2.0),
        canvas_template_card_width: px(176.0), canvas_template_art_height: px(96.0), canvas_snap_reach: px(6.0), canvas_hit_slop: px(6.0),
        canvas_group_fill_opacity: 0.35,
    });
}
