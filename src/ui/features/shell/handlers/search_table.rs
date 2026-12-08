//! The Search page's table view of its results (post properties): switching to it and back,
//! picking, sorting and filtering its columns, and opening a post from it.

use super::super::view::AppView;
use crate::domain::post::properties::table::TableSpec;
use crate::domain::PostId;
use crate::ui::features::properties::table::{table_view, TableEvent};
use gpui_kit::*;

impl AppView {
    pub(super) fn on_search_table(&mut self, event: TableEvent, window: &mut Window, cx: &mut Context<Self>) {
        let Some(host) = self.search.as_ref() else { return };
        let (ids, spec): (Vec<PostId>, _) = (host.rows.iter().map(|row| row.post_id.clone()).collect(), host.table.clone());
        let next = match (event, spec) {
            (TableEvent::Open(id), _) => return self.open_search_hit(id, window, cx),
            (TableEvent::Toggle, Some(_)) => None,
            (TableEvent::Toggle, None) => Some(TableSpec::default()),
            (TableEvent::Column(key), Some(spec)) => {
                let shown = table_view(&self.state, &ids, &spec).columns;
                Some(spec.toggled_column(&key, &shown))
            }
            (TableEvent::Sort(key), Some(spec)) => Some(spec.sorted_by(&key)),
            (TableEvent::Filter(key), Some(spec)) => Some(spec.filtered_by(&key)),
            (_, spec) => spec,
        };
        if let Some(host) = self.search.as_mut() {
            host.table = next;
        }
        cx.notify();
    }
}
