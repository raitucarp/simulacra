//! Manage networks in the shell (U-59): opening the sheet and its panes, the choices made in
//! them, and the overlay. What the panes do lives in `networks_actions`.

use super::super::networks_host::{movable, network_rows, NetworksSheet};
use super::super::view::AppView;
use crate::domain::NetworkId;
use crate::ui::features::data::{DataAction, DataEvent};
use crate::ui::features::networks::{render_networks_sheet, DeleteDraft, MoveDraft, NetworksEvent, NetworksPane, NetworksView};
use gpui_kit::*;

impl AppView {
    /// Routes one event of the sheet.
    pub(in crate::ui::features::shell) fn on_networks_event(&mut self, event: NetworksEvent, window: &mut Window, cx: &mut Context<Self>) {
        use NetworksEvent as E;
        match event {
            E::Open => self.open_networks(window, cx),
            E::Close => self.data.networks = None,
            E::Switch(id) => self.select_network(id, window, cx),
            E::Create => self.open_create_network(window, cx),
            E::SaveEdit | E::RunMove | E::RunMerge | E::RunDelete | E::RemoveExamples => self.run_networks_action(event, window, cx),
            _ => self.pick_in_networks(event, window, cx),
        }
        cx.notify();
    }

    fn open_networks(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.chrome.is_settings_open = false;
        self.chrome.workspace_menu.close();
        self.data.networks = Some(NetworksSheet::new(&self.state, window, cx));
    }

    /// Opens a pane, or changes a choice in the open one.
    fn pick_in_networks(&mut self, event: NetworksEvent, window: &mut Window, cx: &mut Context<Self>) {
        use NetworksEvent as E;
        let open = self.state.active_network_id.clone();
        let next = match &event {
            E::Back => Some(NetworksPane::List),
            E::Edit(id) => Some(self.edit_pane(id, window, cx)),
            E::Move(id) => Some(NetworksPane::Move(MoveDraft::new(id.clone(), self.state.movable_threads(id)))),
            E::Merge(id) => Some(NetworksPane::Merge { from: id.clone(), into: (&open != id).then(|| open.clone()) }),
            E::Delete(id) => Some(NetworksPane::Delete(DeleteDraft { id: id.clone(), keep_content: true, target: (&open != id).then(|| open.clone()) })),
            _ => None,
        };
        let Some(sheet) = self.data.networks.as_mut() else { return };
        if let Some(pane) = next {
            sheet.problem = None;
            for input in [&sheet.inputs.search, &sheet.inputs.confirm] {
                input.update(cx, |state, cx| state.set_value("", window, cx));
            }
            (sheet.query, sheet.typed) = (String::new(), String::new());
            if matches!(pane, NetworksPane::Delete(_)) {
                sheet.inputs.confirm.update(cx, |state, cx| state.focus(window, cx));
            }
            sheet.pane = pane;
            return;
        }
        change_choice(&mut sheet.pane, event);
    }

    fn edit_pane(&mut self, id: &NetworkId, window: &mut Window, cx: &mut Context<Self>) -> NetworksPane {
        let network = self.state.networks.iter().find(|network| &network.id == id).cloned();
        if let (Some(sheet), Some(network)) = (self.data.networks.as_ref(), network) {
            sheet.inputs.name.update(cx, |state, cx| state.set_value(network.name.clone(), window, cx));
            sheet.inputs.description.update(cx, |state, cx| state.set_value(network.description.clone(), window, cx));
            sheet.inputs.name.update(cx, |state, cx| state.focus(window, cx));
        }
        NetworksPane::Edit(id.clone())
    }

    /// The sheet when it is open.
    pub(in crate::ui::features::shell) fn networks_overlay(&self, on_event: DataAction) -> Option<(Stateful<Div>, DataEvent)> {
        let sheet = self.data.networks.as_ref()?;
        let rows = network_rows(&self.state, sheet);
        let (profiles, documents) = movable(&self.state, &sheet.pane);
        let deleting = match &sheet.pane {
            NetworksPane::Delete(draft) => self.state.network_overviews().into_iter().find(|o| o.network.id == draft.id),
            _ => None,
        };
        let typed = sheet.typed.trim();
        let view = NetworksView {
            confirmed: deleting.as_ref().is_some_and(|o| o.network.name.trim() == typed),
            deleting_empty: deleting.as_ref().is_some_and(|o| o.is_empty()),
            rows,
            pane: &sheet.pane,
            inputs: &sheet.inputs,
            problem: sheet.problem.clone(),
            examples: sheet.examples.clone(),
            query: sheet.query.clone(),
            profiles,
            documents,
        };
        Some((render_networks_sheet(&view, on_event, &self.theme), DataEvent::Networks(NetworksEvent::Close)))
    }
}

/// Ticks `item` in `set`, or unticks it.
fn toggle<T: Ord>(set: &mut std::collections::BTreeSet<T>, item: T) {
    if !set.remove(&item) {
        set.insert(item);
    }
}

/// Applies a choice to the open pane.
fn change_choice(pane: &mut NetworksPane, event: NetworksEvent) {
    use NetworksEvent as E;
    match (pane, event) {
        (pane, E::Target(id)) => pane.pick_target(id),
        (NetworksPane::Move(draft), E::AllPosts(all)) => draft.all_posts = all,
        (NetworksPane::Move(draft), E::TogglePost(id)) => toggle(&mut draft.posts, id),
        (NetworksPane::Move(draft), E::ToggleProfile(id)) => toggle(&mut draft.profiles, id),
        (NetworksPane::Move(draft), E::ToggleDocument(id)) => toggle(&mut draft.documents, id),
        (NetworksPane::Delete(draft), E::KeepContent(keep)) => draft.keep_content = keep,
        _ => {}
    }
}
