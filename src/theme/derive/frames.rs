//! Palette-independent sizes of Frames boards, the gallery and the timeline card.

use crate::theme::ThemeTokens;
use gpui_kit::px;

/// A slot of a board and its corner picture, the board header picture, the axis label column,
/// a gallery card and its picture, the timeline preview, the inspector beside a board, a
/// step's number and the narrowest a step gets, the bone joining a fishbone cause to its
/// spine; the square a system map is drawn in, a piece card on it, a link and its arrowhead,
/// the loop badge and a link chip; a hat lane, and a table's row-head column, cells, total
/// column, least cell height and score readout.
pub(super) fn apply_frames_layout(t: &mut ThemeTokens) {
    set_tokens!(t {
        frame_slot_min_height: px(176.0), frame_slot_art_width: px(56.0), frame_head_art_width: px(88.0), frame_axis_width: px(28.0),
        frame_gallery_card_width: px(184.0), frame_gallery_art_height: px(96.0), frame_preview_art_width: px(96.0),
        frame_inspector_width: px(380.0), frame_inspector_min_width: px(280.0), frame_inspector_max_width: px(560.0),
        frame_lane_min_width: px(168.0), frame_table_head_width: px(200.0), frame_table_cell_width: px(168.0), frame_table_total_width: px(96.0),
        frame_table_cell_min_height: px(72.0), frame_score_width: px(28.0),
        frame_step_marker_size: px(22.0), frame_step_min_width: px(208.0), frame_bone_length: px(12.0),
        frame_map_size: px(520.0), frame_node_width: px(136.0), frame_node_height: px(52.0), frame_link_stroke: px(1.5), frame_arrow_size: px(9.0), frame_badge_size: px(64.0), frame_chip_max_width: px(140.0),
    });
}
