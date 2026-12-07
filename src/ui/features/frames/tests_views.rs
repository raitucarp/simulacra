//! The lanes and tables in the UI: each hat has its own colour from the theme's tints, table
//! cells have stable ids, the kinds of cell a table heads with are its regions, and every word
//! the two renderers show is in every language.

use super::perspectives::lane_colors;
use super::table::{cell_id, cell_of};
use crate::domain::frames::{regions, Place, ToolKey};
use crate::i18n::Language;
use crate::theme::ThemeTokens;
use crate::ui::dev_ids;
use std::collections::HashSet;

#[test]
fn every_hat_has_its_own_colour_and_other_lanes_keep_the_card() {
    let theme = ThemeTokens::default();
    let colours: Vec<_> = regions(ToolKey::SixHats).iter().map(|region| lane_colors(ToolKey::SixHats, region.key, &theme)).collect();
    let distinct: HashSet<String> = colours.iter().map(|colour| format!("{:?}", colour.background)).collect();
    assert_eq!(distinct.len(), 6, "{colours:?}");
    assert_eq!(colours[0].background, theme.bg_elevated);
    assert_eq!(colours[1].background, theme.tint_rose_bg);
    assert_eq!(colours[5].border, theme.tint_sky_border);
    assert_eq!(lane_colors(ToolKey::ConflictResolution, "red", &theme).background, theme.bg_card);
}

#[test]
fn a_cell_reads_its_row_and_column_into_its_id() {
    let place = Place::Cell { row: 3, col: 2 };
    assert_eq!(cell_of(&place), (3, 2));
    assert_eq!(cell_of(&Place::Lane(1)), (0, 0));
    assert_eq!(cell_id(dev_ids::FRAME_CELL, &place), dev_ids::item(dev_ids::FRAME_CELL, "3-2"));
}

#[test]
fn the_tables_head_with_their_own_kinds_of_cell() {
    let keys = |tool| regions(tool).iter().map(|region| region.key).collect::<Vec<_>>();
    assert_eq!(keys(ToolKey::DecisionMatrix), ["option", "criterion", "score"]);
    assert_eq!(keys(ToolKey::ZwickyBox), ["parameter", "value"]);
    for tool in [ToolKey::SixHats, ToolKey::DecisionMatrix, ToolKey::ZwickyBox] {
        assert!(tool.is_ready(), "{tool:?}");
    }
}

#[test]
fn every_word_of_the_lanes_and_tables_is_in_every_language() {
    let keys = [
        "frames.tool.decision_matrix.how", "frames.tool.decision_matrix.add_option", "frames.tool.decision_matrix.add_criterion",
        "frames.tool.zwicky_box.how", "frames.tool.zwicky_box.add_part", "frames.tool.zwicky_box.add_value", "frames.tool.zwicky_box.combination",
        "frames.tool.zwicky_box.pick_hint", "frames.tool.zwicky_box.save", "frames.table.weight", "frames.table.weight_hint", "frames.table.score_hint",
        "frames.table.unscored", "frames.table.total", "frames.table.best", "frames.table.reason", "frames.table.pick", "frames.notice.combination",
    ];
    for key in keys {
        assert!(Language::ALL.iter().all(|language| crate::_rust_i18n_try_translate(language.code(), key).is_some()), "{key}");
    }
}
