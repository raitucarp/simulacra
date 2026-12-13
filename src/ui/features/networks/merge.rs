//! The merge pane: which network takes everything this one holds; this one then goes to the
//! Trash, empty.

use super::list::NetworkRow;
use super::parts::target_pick;
use crate::domain::NetworkId;
use crate::theme::ThemeTokens;
use crate::ui::features::data::{sheet_hint, sheet_notice, DataAction};
use crate::ui::icons::LucideIcon;
use gpui_kit::*;

/// The name of network `id` among `rows`.
pub(super) fn name_of(rows: &[NetworkRow], id: Option<&NetworkId>) -> String {
    id.and_then(|id| rows.iter().find(|row| &row.id == id)).map(|row| row.name.clone()).unwrap_or_default()
}

/// The pane.
pub(super) fn merge_body(rows: &[NetworkRow], from: &NetworkId, into: Option<&NetworkId>, on_event: &DataAction, theme: &ThemeTokens) -> Div {
    let source = name_of(rows, Some(from));
    let what = rust_i18n::t!("networks.merge_what", from = source).to_string();
    let result = into.map(|into| sheet_hint(rust_i18n::t!("networks.merge_result", from = source, into = name_of(rows, Some(into))).to_string(), theme));
    div()
        .child(sheet_notice(LucideIcon::Merge, what, theme.accent_brand, theme))
        .child(target_pick(rows, from, into, on_event, theme))
        .children(result)
}
