//! Palette-independent sizes of the Journey (WS4): the page, the character sheet (portrait,
//! level ring, experience bar, radar), the quest map, the cabinet, the Pomodoro clock, the
//! forest, celebrations, the title-bar timer and the cadence views.

use crate::theme::ThemeTokens;
use gpui_kit::px;

/// Every Journey size token.
pub(super) fn apply_journey_layout(t: &mut ThemeTokens) {
    set_tokens!(t {
        journey_page_max_width: px(1040.0), journey_card_min_width: px(320.0), journey_portrait_width: px(140.0),
        journey_emblem_size: px(56.0), journey_ring_size: px(104.0), journey_ring_stroke: px(8.0), journey_bar_height: px(10.0),
        journey_radar_size: px(280.0), journey_stat_width: px(120.0),
        journey_map_column: px(124.0), journey_map_row: px(84.0), journey_map_node: px(44.0), journey_map_label_width: px(112.0),
        journey_map_edge: px(3.0), journey_scene_width: px(320.0), journey_badge_art: px(72.0), journey_badge_tile: px(148.0),
        journey_trophy_tile: px(168.0), journey_trophy_art: px(96.0), journey_clock_text: px(64.0), journey_round_dot: px(12.0), journey_stage_art: px(220.0),
        journey_tree_size: px(64.0), journey_log_max_height: px(260.0), journey_celebration_width: px(340.0), journey_celebration_art: px(120.0),
        journey_celebration_top: px(88.0), journey_particle: px(7.0), journey_confetti_height: px(420.0),
        cadence_tree: px(24.0), cadence_flower: px(24.0), cadence_building_min: px(14.0), cadence_building_max: px(26.0),
        cadence_window: px(5.0), cadence_star_min: px(3.0), cadence_star_max: px(9.0), cadence_sky_height: px(150.0),
        cadence_ring_max: px(280.0), cadence_skyline_height: px(120.0),
        journey_locked_opacity: 0.28, journey_celebration_ms: 1800.0, journey_bar_ms: 700.0,
    });
}
