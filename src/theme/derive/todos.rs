//! Palette-independent sizes of to-dos in posts (epic D).

use crate::theme::ThemeTokens;
use gpui_kit::px;

/// The sample column of the syntax help card, the indent of each nesting level, a box, and
/// the Tasks page column and its filter labels.
pub(super) fn apply_todos_layout(t: &mut ThemeTokens) {
    set_tokens!(t {
        todo_help_sample_width: px(188.0), todo_indent: px(22.0), todo_box_size: px(18.0),
        tasks_page_max_width: px(760.0), tasks_filter_label_width: px(96.0),
        rule_recipe_art_width: px(128.0), rule_run_time_width: px(120.0), rule_field_width: px(180.0), // if-then posts
        text_studio_width: px(400.0), // the Text studio panel
        compose_assist_width: px(320.0), // the composer suggestion popover (`@`, `#`, `[[`)
    });
}
