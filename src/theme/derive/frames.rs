//! Palette-independent sizes of Frames boards, the gallery and the timeline card.

use crate::theme::ThemeTokens;
use gpui_kit::px;

/// A slot of a board and its corner picture, the board header picture, the axis label column,
/// a gallery card and its picture, the timeline preview, the inspector beside a board, and a
/// step's number and the narrowest a step gets, and the bone joining a fishbone cause to its spine.
pub(super) fn apply_frames_layout(t: &mut ThemeTokens) {
    set_tokens!(t {
        frame_slot_min_height: px(176.0), frame_slot_art_width: px(56.0), frame_head_art_width: px(88.0), frame_axis_width: px(28.0),
        frame_gallery_card_width: px(184.0), frame_gallery_art_height: px(96.0), frame_preview_art_width: px(96.0),
        frame_inspector_width: px(380.0), frame_inspector_min_width: px(280.0), frame_inspector_max_width: px(560.0),
        frame_step_marker_size: px(22.0), frame_step_min_width: px(208.0), frame_bone_length: px(12.0),
    });
}
