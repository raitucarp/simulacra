//! Manage networks (U-59): one sheet listing every network with what it holds, and the panes to
//! rename one, move its content elsewhere, merge it into another or delete it (to the Trash),
//! plus "Remove example content". Every view here is stateless: the shell keeps the sheet
//! (`shell::networks_host`) and receives one [`NetworksEvent`] per interaction.

mod delete;
mod draft;
mod edit;
mod list;
mod merge;
mod move_pane;
mod parts;
mod picker;
mod sheet;

pub use draft::{DeleteDraft, MoveDraft, NetworksPane};
pub use list::NetworkRow;
pub use sheet::{render_networks_sheet, NetworkInputs, NetworksView};

use crate::domain::{NetworkId, PostId, ProfileId};

/// What the Manage networks sheet asks the shell to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NetworksEvent {
    Open,
    Close,
    /// Back to the list from a pane.
    Back,
    Switch(NetworkId),
    /// "New network…".
    Create,
    /// Opens the rename pane; saves it.
    Edit(NetworkId),
    SaveEdit,
    /// Opens the move pane, and its choices.
    Move(NetworkId),
    Target(NetworkId),
    AllPosts(bool),
    TogglePost(PostId),
    ToggleProfile(ProfileId),
    ToggleDocument(String),
    RunMove,
    /// Opens the merge pane; merges.
    Merge(NetworkId),
    RunMerge,
    /// Opens the delete pane; whether its content is kept (moved to the chosen network); deletes.
    Delete(NetworkId),
    KeepContent(bool),
    RunDelete,
    /// Removes the example content (already confirmed).
    RemoveExamples,
}

/// A click handler sending `event` through the data router (the sheet is a data sheet).
pub(crate) fn send(on_event: &crate::ui::features::data::DataAction, event: NetworksEvent) -> impl Fn(&gpui_kit::ClickEvent, &mut gpui_kit::Window, &mut gpui_kit::App) + 'static {
    let on_event = on_event.clone();
    move |_, window, cx| on_event(crate::ui::features::data::DataEvent::Networks(event.clone()), window, cx)
}

/// The translation of `key`.
pub(crate) fn tr(key: &str) -> String {
    rust_i18n::t!(key).to_string()
}
