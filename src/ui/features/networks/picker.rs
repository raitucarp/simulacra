//! The thread picker of the move pane: every thread of the network, newest first, narrowed by
//! the search field, each ticked to go (a thread moves whole, with its replies).

use super::draft::MoveDraft;
use super::parts::check_row;
use super::sheet::NetworkInputs;
use super::{tr, NetworksEvent};
use crate::theme::ThemeTokens;
use crate::ui::dev_ids;
use crate::ui::features::data::{format_date, sheet_hint, DataAction};
use gpui_kit::component::input::Input;
use gpui_kit::component::Sizable;
use gpui_kit::*;

/// Threads listed at most (narrow with the search to reach the rest).
const SHOWN: usize = 200;

/// Whether `text` holds every word of `query` (case-insensitive).
pub(super) fn matches(text: &str, query: &str) -> bool {
    let text = text.to_lowercase();
    query.split_whitespace().all(|word| text.contains(&word.to_lowercase()))
}

/// The search field and the ticked list.
pub(super) fn thread_picker(draft: &MoveDraft, inputs: &NetworkInputs, query: &str, on_event: &DataAction, theme: &ThemeTokens) -> Div {
    let found: Vec<_> = draft.threads.iter().filter(|thread| matches(&thread.text, query)).collect();
    let rows = found.iter().take(SHOWN).map(|thread| {
        let id = SharedString::from(format!("{}-{}", dev_ids::NETWORKS_POST, thread.id));
        let replies = (thread.replies > 0).then(|| crate::i18n::t_count("networks.with_replies", thread.replies));
        let detail = std::iter::once(format_date(thread.created_at)).chain(replies).collect::<Vec<_>>().join(crate::i18n::COUNT_SEPARATOR);
        check_row(id, thread.text.clone(), Some(detail), draft.posts.contains(&thread.id), NetworksEvent::TogglePost(thread.id.clone()), on_event, theme)
    });
    let list = div().id(dev_ids::NETWORKS_PICKER).flex().flex_col().max_h(theme.export_pick_max_height).overflow_y_scroll().children(rows);
    let empty = found.is_empty().then(|| sheet_hint(tr("networks.no_threads"), theme));
    div().flex().flex_col().gap(theme.stack_gap).child(Input::new(&inputs.search).small()).child(list).children(empty)
}
