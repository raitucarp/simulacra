//! What the Manage networks panes do: save a new name, move content, merge, delete (to the
//! Trash, with the Undo notice), remove the example content. After a change every view that
//! keeps its own copy of the vault reads it again.

use super::super::view::AppView;
use crate::domain::preferences::ToastKind;
use crate::domain::NetworkId;
use crate::error::Result;
use crate::state::MoveReport;
use crate::ui::features::networks::{tr, NetworksEvent, NetworksPane};
use crate::ui::feedback::failure;
use gpui_kit::component::notification::Notification;
use gpui_kit::*;
use rust_i18n::t;

impl AppView {
    /// Runs the open pane's action.
    pub(in crate::ui::features::shell) fn run_networks_action(&mut self, event: NetworksEvent, window: &mut Window, cx: &mut Context<Self>) {
        let Some(pane) = self.data.networks.as_ref().map(|sheet| sheet.pane.clone()) else { return };
        match (event, pane) {
            (NetworksEvent::SaveEdit, NetworksPane::Edit(id)) => self.save_network_edit(&id, window, cx),
            (NetworksEvent::RunMove, NetworksPane::Move(draft)) => {
                let Some(to) = draft.to.clone() else { return };
                let moved = self.state.move_network_items(&draft.from, &to, &draft.choice());
                self.after_networks_run(moved.map(|report| moved_text(report, &self.network_name(&to))), window, cx);
            }
            (NetworksEvent::RunMerge, NetworksPane::Merge { from, into: Some(into) }) => {
                let (from_name, into_name) = (self.network_name(&from), self.network_name(&into));
                let merged = self.state.merge_network(&from, &into, crate::time::now());
                self.after_networks_run(merged.map(|_| t!("networks.merged", from = from_name, into = into_name).to_string()), window, cx);
            }
            (NetworksEvent::RunDelete, NetworksPane::Delete(draft)) => {
                let empty = self.state.network_overviews().into_iter().any(|o| o.network.id == draft.id && o.is_empty());
                let deleted = match (draft.keep_content && !empty, draft.target) {
                    (true, Some(target)) => self.state.merge_network(&draft.id, &target, crate::time::now()),
                    (true, None) => return,
                    (false, _) => self.state.delete_network(&draft.id, crate::time::now()),
                };
                self.after_networks_trash(deleted.map(|item| item.id), window, cx);
            }
            (NetworksEvent::RemoveExamples, _) => {
                let removed = self.state.remove_example_content(crate::time::now());
                self.after_networks_trash(removed.map(|item| item.id), window, cx);
            }
            _ => {}
        }
    }

    fn save_network_edit(&mut self, id: &NetworkId, window: &mut Window, cx: &mut Context<Self>) {
        let Some(sheet) = self.data.networks.as_ref() else { return };
        let (name, description) = (sheet.inputs.name.read(cx).value().to_string(), sheet.inputs.description.read(cx).value().to_string());
        match self.state.edit_network(id, &name, &description) {
            Ok(()) => self.after_networks_run(Ok(tr("networks.saved")), window, cx),
            Err(err) => {
                if let Some(sheet) = self.data.networks.as_mut() {
                    sheet.problem = Some(super::networks::network_name_message(&err));
                }
            }
        }
    }

    fn network_name(&self, id: &NetworkId) -> String {
        self.state.networks.iter().find(|network| &network.id == id).map(|network| network.name.clone()).unwrap_or_default()
    }

    /// Back to the list with `done` said, or why it failed.
    fn after_networks_run(&mut self, done: Result<String>, window: &mut Window, cx: &mut Context<Self>) {
        match done {
            Ok(message) => {
                self.after_network_change(window, cx);
                self.toast(ToastKind::Confirmation, Notification::success(message), window, cx);
            }
            Err(err) => failure(t!("networks.failed", reason = err.to_string()).to_string(), window, cx),
        }
    }

    /// Back to the list with "Moved to the Trash · Open Trash · Undo", or why it failed.
    fn after_networks_trash(&mut self, done: Result<String>, window: &mut Window, cx: &mut Context<Self>) {
        match done {
            Ok(id) => {
                self.after_network_change(window, cx);
                self.say_trashed(id, window, cx);
            }
            Err(err) => failure(t!("networks.failed", reason = err.to_string()).to_string(), window, cx),
        }
    }

    /// Shows a change of networks everywhere: the vault's copies, the stream, the labs and the
    /// open sheet (back on its list).
    pub(in crate::ui::features::shell) fn after_network_change(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.reload_vault_copies(cx);
        if self.feed.selected_thread_post_id.as_ref().is_some_and(|id| self.state.get_post(id).is_none()) {
            self.feed.selected_thread_post_id = None;
        }
        self.sync_stream(cx);
        self.push_vault_data(cx);
        let mode = self.current_lab_mode();
        self.ensure_valid_lab_selection(mode, window, cx);
        if let Some(sheet) = self.data.networks.as_mut() {
            sheet.pane = NetworksPane::List;
            sheet.problem = None;
            sheet.refresh(&self.state);
        }
        cx.notify();
    }
}

/// "Moved 12 posts, 1 agent and 2 documents to «Garden»."
fn moved_text(report: MoveReport, target: &str) -> String {
    let posts = crate::i18n::t_count("networks.count_posts", report.posts);
    let people = crate::i18n::t_count("networks.count_people", report.agents);
    let documents = crate::i18n::t_count("networks.count_documents", report.documents);
    t!("networks.moved", posts = posts, people = people, documents = documents, target = target).to_string()
}
