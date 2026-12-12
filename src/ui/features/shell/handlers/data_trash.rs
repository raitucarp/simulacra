//! The Trash in the shell (U-09): deleting a post or vault document moves it to the Trash and
//! says so with the shared Undo toast ("Moved to the Trash · Open Trash · Undo"); the Trash
//! sheet puts items back or, after asking, deletes them all for good.

use super::super::view::AppView;
use crate::domain::preferences::ToastKind;
use crate::domain::trash::TrashKind;
use crate::ui::features::data::{render_trash_sheet, tr, DataAction, DataEvent, TrashEvent, TrashRow};
use crate::ui::feedback::{failure, undo_toast, ToastLink, UndoToast};
use gpui_kit::component::notification::Notification;
use gpui_kit::*;
use rust_i18n::t;
use std::rc::Rc;

impl AppView {
    pub(in crate::ui::features::shell) fn on_trash_event(&mut self, event: TrashEvent, window: &mut Window, cx: &mut Context<Self>) {
        match event {
            TrashEvent::Open => {
                self.chrome.is_settings_open = false;
                self.data.trash_open = true;
            }
            TrashEvent::Close => self.data.trash_open = false,
            TrashEvent::Restore(id) => self.restore_from_trash(&id, window, cx),
            TrashEvent::Empty => match self.state.empty_trash() {
                Ok(count) => self.toast(ToastKind::Confirmation, Notification::success(crate::i18n::t_count("data.trash.emptied", count)), window, cx),
                Err(err) => failure(t!("data.trash.failed", reason = err.to_string()).to_string(), window, cx),
            },
        }
    }

    /// Puts item `id` back and says where it went.
    fn restore_from_trash(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        match self.state.restore_trashed(id) {
            Ok(item) => {
                if item.is_post() {
                    self.unretire_items_of(&item.id, cx);
                }
                match item.is_bundle() {
                    true => self.after_network_change(window, cx),
                    false => self.after_trash_change(cx),
                }
                let title = if item.kind() == TrashKind::Examples { tr("networks.examples_item") } else { item.title.clone() };
                self.toast(ToastKind::Confirmation, Notification::success(t!("data.trash.restored", title = title).to_string()), window, cx);
            }
            Err(err) => failure(t!("data.trash.failed", reason = err.to_string()).to_string(), window, cx),
        }
    }

    /// Shows the store's change in the stream and the vault.
    fn after_trash_change(&mut self, cx: &mut Context<Self>) {
        self.sync_stream(cx);
        self.push_vault_data(cx);
        cx.notify();
    }

    /// "Moved to the Trash · Open Trash · Undo" after item `id` was moved there.
    pub(in crate::ui::features::shell) fn say_trashed(&mut self, id: String, window: &mut Window, cx: &mut Context<Self>) {
        let shell = cx.entity().downgrade();
        let opener = shell.clone();
        let link = ToastLink {
            label: tr("data.trash.open"),
            on_click: Rc::new(move |window, cx| {
                let _ = opener.update(cx, |view, cx| view.on_data_event(DataEvent::Trash(TrashEvent::Open), window, cx));
            }),
        };
        let on_undo = Rc::new(move |window: &mut Window, cx: &mut App| {
            let _ = shell.update(cx, |view, cx| view.restore_from_trash(&id, window, cx));
        });
        let message = tr("data.trash.moved");
        undo_toast(ToastKind::Confirmation, UndoToast { message, text_size: self.theme.font_size_sm, on_undo, link: Some(link) }, window, cx);
    }

    /// The active network's Trash as the sheet lists it.
    fn trash_rows(&self) -> Vec<TrashRow> {
        let now = crate::time::now();
        self.state.trash_items().map(|item| TrashRow { id: item.id.clone(), title: item.title.clone(), kind: item.kind(), deleted_at: item.deleted_at, days_left: item.days_left(now) }).collect()
    }

    /// The Trash sheet when it is open, else the idea sheets (N6–N10).
    pub(in crate::ui::features::shell) fn trash_or_idea_overlay(&self, on_event: DataAction) -> Option<(Stateful<Div>, DataEvent)> {
        if let Some(found) = self.networks_overlay(on_event.clone()) {
            return Some(found); // U-59: Manage networks
        }
        if !self.data.trash_open {
            return self.idea_overlay(on_event);
        }
        Some((render_trash_sheet(&self.trash_rows(), on_event, &self.theme), DataEvent::Trash(TrashEvent::Close)))
    }
}
