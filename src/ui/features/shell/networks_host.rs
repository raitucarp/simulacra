//! The Manage networks sheet in the shell: its pane, its fields and what it read when it
//! opened (when each network was last opened, the example content left).

use super::view::AppView;
use crate::domain::{NetworkId, ProfileId};
use crate::state::{AppState, NetworkOverview};
use crate::ui::features::data::format_time;
use crate::ui::features::networks::{tr, NetworkInputs, NetworkRow, NetworksEvent, NetworksPane};
use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::*;
use jiff::Timestamp;
use rust_i18n::t;
use std::collections::HashMap;

/// The open sheet.
pub struct NetworksSheet {
    pub pane: NetworksPane,
    pub inputs: NetworkInputs,
    /// Why the last name was refused.
    pub problem: Option<String>,
    pub last_used: HashMap<NetworkId, Timestamp>,
    /// What "Remove example content" would take out, said in words (`None`: nothing).
    pub examples: Option<String>,
    /// What the thread search and the delete confirmation hold.
    pub query: String,
    pub typed: String,
    _subscriptions: Vec<Subscription>,
}

fn field(placeholder: String, window: &mut Window, cx: &mut Context<AppView>) -> Entity<InputState> {
    cx.new(|cx| InputState::new(window, cx).placeholder(placeholder))
}

impl NetworksSheet {
    /// The list, with fresh fields that redraw the sheet as they change.
    pub fn new(state: &AppState, window: &mut Window, cx: &mut Context<AppView>) -> Self {
        let inputs = NetworkInputs {
            name: field(t!("workspace.create_placeholder").to_string(), window, cx),
            description: field(tr("networks.description_placeholder"), window, cx),
            search: field(tr("networks.search_placeholder"), window, cx),
            confirm: field(String::new(), window, cx),
        };
        let redraw = [&inputs.search, &inputs.confirm, &inputs.name].map(|input| cx.subscribe_in(input, window, |this: &mut AppView, field: &Entity<InputState>, event: &InputEvent, window, cx| {
            match event {
                InputEvent::Change => this.networks_typed(field, cx),
                InputEvent::PressEnter { .. } if matches!(this.data.networks.as_ref().map(|sheet| &sheet.pane), Some(NetworksPane::Edit(_))) => this.on_networks_event(NetworksEvent::SaveEdit, window, cx),
                _ => {}
            }
        }));
        Self { pane: NetworksPane::List, inputs, problem: None, last_used: state.networks_last_used(), examples: examples_summary(state), query: String::new(), typed: String::new(), _subscriptions: redraw.into_iter().collect() }
    }

    /// Reads again what it keeps about the vault (after a change).
    pub fn refresh(&mut self, state: &AppState) {
        self.last_used = state.networks_last_used();
        self.examples = examples_summary(state);
    }
}

impl AppView {
    /// Keeps what the search or the confirmation field holds, and redraws.
    fn networks_typed(&mut self, field: &Entity<InputState>, cx: &mut Context<Self>) {
        let value = field.read(cx).value().to_string();
        if let Some(sheet) = self.data.networks.as_mut() {
            if field == &sheet.inputs.search {
                sheet.query = value;
            } else if field == &sheet.inputs.confirm {
                sheet.typed = value;
            }
        }
        cx.notify();
    }
}

/// "10 posts, 8 agents, 3 documents and 2 networks", or `None` when nothing is left.
fn examples_summary(state: &AppState) -> Option<String> {
    let plan = state.example_content();
    let parts = [("networks.count_posts", plan.posts.len()), ("networks.count_people", plan.agents.len()), ("networks.count_documents", plan.documents.len()), ("networks.count_networks", plan.networks.len())];
    let said: Vec<String> = parts.into_iter().filter(|(_, n)| *n > 0).map(|(key, n)| crate::i18n::t_count(key, n)).collect();
    (!plan.is_empty()).then(|| said.join(crate::i18n::COUNT_SEPARATOR))
}

/// "12 posts · 2 canvases · 4 agents", or "Empty".
fn holds(overview: &NetworkOverview) -> String {
    let parts = [
        ("networks.count_posts", overview.posts), ("networks.count_canvases", overview.canvases), ("networks.count_agents", overview.agents),
        ("networks.count_personas", overview.personas), ("networks.count_documents", overview.documents), ("networks.count_collections", overview.collections),
    ];
    let said: Vec<String> = parts.into_iter().filter(|(_, n)| *n > 0).map(|(key, n)| crate::i18n::t_count(key, n)).collect();
    if said.is_empty() { tr("networks.empty") } else { said.join(crate::i18n::COUNT_SEPARATOR) }
}

fn last_used(overview: &NetworkOverview, used: Option<&Timestamp>) -> String {
    match (overview.is_open, used, overview.last_post) {
        (true, _, _) => tr("networks.open_now"),
        (false, Some(at), _) => t!("networks.last_opened", when = format_time(*at)).to_string(),
        (false, None, Some(at)) => t!("networks.last_post", when = format_time(at)).to_string(),
        (false, None, None) => tr("networks.never_opened"),
    }
}

/// The list's rows.
pub fn network_rows(state: &AppState, sheet: &NetworksSheet) -> Vec<NetworkRow> {
    state.network_overviews().into_iter().map(|overview| NetworkRow {
        id: overview.network.id.clone(),
        name: overview.network.name.clone(),
        description: overview.network.description.clone(),
        holds: holds(&overview),
        last_used: last_used(&overview, sheet.last_used.get(&overview.network.id)),
        is_open: overview.is_open,
        refusal: state.network_refusal(&overview.network.id),
    }).collect()
}

/// The people and documents of the network being moved from.
pub fn movable(state: &AppState, pane: &NetworksPane) -> (Vec<(ProfileId, String, bool)>, Vec<(String, String)>) {
    let NetworksPane::Move(draft) = pane else { return Default::default() };
    let documents = state.documents.iter().filter(|doc| doc.network_id == draft.from).map(|doc| (doc.id.clone(), doc.title.clone())).collect();
    (state.movable_profiles(&draft.from), documents)
}
