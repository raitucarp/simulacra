//! Taking a forgotten saved search back (U-09): its × says so with the shared Undo toast, and
//! Undo puts the list of saved searches back as it was.

use super::super::view::AppView;
use crate::domain::preferences::ToastKind;
use crate::domain::search_query::SavedSearches;
use crate::ui::feedback::{undo_toast, UndoToast};
use gpui_kit::*;
use rust_i18n::t;
use std::rc::Rc;

impl AppView {
    /// "Saved search removed · Undo"; Undo stores `before` again.
    pub(super) fn offer_saved_search_undo(&mut self, before: SavedSearches, window: &mut Window, cx: &mut Context<Self>) {
        let shell = cx.entity().downgrade();
        let on_undo = Rc::new(move |_: &mut Window, cx: &mut App| {
            let before = before.clone();
            let _ = shell.update(cx, |view, cx| {
                view.state.store_saved_searches(&before);
                if let Some(host) = view.search.as_mut() {
                    host.saved = before;
                }
                cx.notify();
            });
        });
        undo_toast(ToastKind::Confirmation, UndoToast { message: t!("search.undo.forgotten").to_string(), text_size: self.theme.font_size_sm, on_undo, link: None }, window, cx);
        cx.notify();
    }
}
