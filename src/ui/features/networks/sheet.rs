//! The sheet: the list or one pane in the shared data sheet frame, with the pane's buttons.

use super::delete::delete_body;
use super::draft::NetworksPane;
use super::edit::edit_body;
use super::list::{list_body, NetworkRow};
use super::merge::{merge_body, name_of};
use super::move_pane::move_body;
use super::parts::card;
use super::{send, tr, NetworksEvent};
use crate::domain::ProfileId;
use crate::theme::ThemeTokens;
use crate::ui::dev_ids;
use crate::ui::features::data::{sheet_footer, sheet_frame, sheet_hint, DataAction, DataEvent, SheetParts};
use crate::ui::icons::LucideIcon;
use gpui_kit::base::Disableable;
use gpui_kit::component::button::{Button, ButtonVariant, ButtonVariants};
use gpui_kit::component::input::InputState;
use gpui_kit::component::{Icon, Sizable, WindowExt};
use gpui_kit::*;
use std::rc::Rc;

/// The sheet's text fields.
pub struct NetworkInputs {
    pub name: Entity<InputState>,
    pub description: Entity<InputState>,
    /// The thread picker's search.
    pub search: Entity<InputState>,
    /// The network's name, typed to confirm a delete.
    pub confirm: Entity<InputState>,
}

/// Everything the sheet shows.
pub struct NetworksView<'a> {
    pub rows: Vec<NetworkRow>,
    pub pane: &'a NetworksPane,
    pub inputs: &'a NetworkInputs,
    /// Why the last name was refused.
    pub problem: Option<String>,
    /// What "Remove example content" would take out (`None`: nothing left).
    pub examples: Option<String>,
    pub query: String,
    /// The agents and personas, and the documents, of the network being moved from.
    pub profiles: Vec<(ProfileId, String, bool)>,
    pub documents: Vec<(String, String)>,
    /// The typed name matches the network to delete.
    pub confirmed: bool,
    /// The network being deleted holds nothing.
    pub deleting_empty: bool,
}

fn confirm_examples(summary: String, on_event: DataAction, window: &mut Window, cx: &mut App) {
    window.open_alert_dialog(cx, move |alert, _, _| {
        let on_event = on_event.clone();
        alert
            .confirm()
            .title(tr("networks.examples_title"))
            .description(rust_i18n::t!("networks.examples_confirm", what = summary).to_string())
            .ok_text(tr("networks.examples_remove"))
            .ok_variant(ButtonVariant::Danger)
            .cancel_text(tr("networks.examples_keep"))
            .on_ok(move |_, window, cx| {
                on_event(DataEvent::Networks(NetworksEvent::RemoveExamples), window, cx);
                true
            })
    });
}

fn examples_card(summary: &str, on_event: &DataAction, theme: &ThemeTokens) -> Div {
    let (summary, on_event) = (summary.to_string(), on_event.clone());
    let text = rust_i18n::t!("networks.examples_hint", what = summary.clone()).to_string();
    let button = Button::new(dev_ids::NETWORKS_EXAMPLES).outline().small().icon(Icon::new(LucideIcon::Eraser)).label(tr("networks.examples_title")).on_click(move |_, window, cx| confirm_examples(summary.clone(), on_event.clone(), window, cx));
    card(theme).child(sheet_hint(text, theme)).child(div().flex().child(button))
}

fn body(view: &NetworksView, on_event: &DataAction, theme: &ThemeTokens) -> Div {
    match view.pane {
        NetworksPane::List => div().child(sheet_hint(tr("networks.intro"), theme)).child(list_body(&view.rows, on_event, theme)).children(view.examples.as_ref().map(|summary| examples_card(summary, on_event, theme))),
        NetworksPane::Edit(_) => edit_body(view.inputs, view.problem.clone(), theme),
        NetworksPane::Move(draft) => move_body(draft, view, on_event, theme),
        NetworksPane::Merge { from, into } => merge_body(&view.rows, from, into.as_ref(), on_event, theme),
        NetworksPane::Delete(draft) => delete_body(draft, &view.rows, view.inputs, view.deleting_empty, on_event, theme),
    }
}

/// The pane's main button: its id, icon, label, event and whether it can be pressed.
fn primary(view: &NetworksView) -> Option<(&'static str, LucideIcon, &'static str, NetworksEvent, bool)> {
    match view.pane {
        NetworksPane::List => None,
        NetworksPane::Edit(_) => Some((dev_ids::NETWORKS_SAVE, LucideIcon::Check, "networks.save", NetworksEvent::SaveEdit, true)),
        NetworksPane::Move(draft) => Some((dev_ids::NETWORKS_RUN, LucideIcon::FolderInput, "networks.move_run", NetworksEvent::RunMove, draft.to.is_some() && !draft.is_empty())),
        NetworksPane::Merge { into, .. } => Some((dev_ids::NETWORKS_RUN, LucideIcon::Merge, "networks.merge_run", NetworksEvent::RunMerge, into.is_some())),
        NetworksPane::Delete(draft) => Some((dev_ids::NETWORKS_RUN, LucideIcon::Trash, "networks.delete_run", NetworksEvent::RunDelete, view.confirmed && (view.deleting_empty || !draft.keep_content || draft.target.is_some()))),
    }
}

fn buttons(view: &NetworksView, on_event: &DataAction, theme: &ThemeTokens) -> Div {
    let Some((id, icon, label, event, ready)) = primary(view) else {
        let create = Button::new(dev_ids::NETWORKS_CREATE).ghost().small().icon(Icon::new(LucideIcon::Plus)).label(tr("workspace.create_network")).on_click(send(on_event, NetworksEvent::Create));
        let close = Button::new(dev_ids::NETWORKS_CLOSE).ghost().small().label(tr("data.close")).on_click(send(on_event, NetworksEvent::Close));
        return sheet_footer(theme).child(create).child(close);
    };
    let back = Button::new(dev_ids::NETWORKS_BACK).ghost().small().icon(Icon::new(LucideIcon::ArrowLeft)).label(tr("networks.back")).on_click(send(on_event, NetworksEvent::Back));
    let main = Button::new(id).small().icon(Icon::new(icon)).label(tr(label)).disabled(!ready).on_click(send(on_event, event));
    let main = if matches!(view.pane, NetworksPane::Delete(_)) { main.danger() } else { main.primary() };
    sheet_footer(theme).child(back).child(main)
}

fn title(view: &NetworksView) -> String {
    let name = name_of(&view.rows, view.pane.network());
    let key = match view.pane {
        NetworksPane::List => return tr("networks.title"),
        NetworksPane::Edit(_) => "networks.edit_title",
        NetworksPane::Move(_) => "networks.move_title",
        NetworksPane::Merge { .. } => "networks.merge_title",
        NetworksPane::Delete(_) => "networks.delete_title",
    };
    rust_i18n::t!(key, name = name).to_string()
}

/// The overlay.
pub fn render_networks_sheet(view: &NetworksView, on_event: DataAction, theme: &ThemeTokens) -> Stateful<Div> {
    let closing = on_event.clone();
    let parts = SheetParts {
        dirty: *view.pane != NetworksPane::List,
        id: dev_ids::NETWORKS_SHEET,
        icon: LucideIcon::Network,
        title: title(view),
        subtitle: Some(crate::i18n::t_count("networks.count", view.rows.len())),
        body: body(view, &on_event, theme),
        footer: buttons(view, &on_event, theme),
        on_close: Rc::new(move |w, cx| closing(DataEvent::Networks(NetworksEvent::Close), w, cx)),
    };
    sheet_frame(parts, theme)
}
