//! The view state of the thread inspector and the profile page: the last view chosen in the
//! inspector and the view chosen per thread and per profile (W8, both in the settings table),
//! the outline's folded branches and cursor per thread and the calendar month (this session
//! only), the outline's keyboard focus, the pages of replies shown (this session) and whether
//! the Properties part is open (P19, in the settings table).

use crate::domain::views::calendar::YearMonth;
use crate::domain::views::memory::{ViewMemory, ViewOwner};
use crate::domain::views::PostView;
use crate::domain::PostId;
use crate::storage::{SettingKey, Vault};
use crate::ui::features::feed::inspector_outline::{InspectorView, OutlineMemory};
use gpui_kit::{App, FocusHandle};

/// What the inspector remembers.
pub struct InspectorState {
    /// The view chosen last (what a thread never switched opens in).
    pub mode: PostView,
    /// W8: the view chosen per thread and per profile.
    pub memory: ViewMemory,
    pub outlines: OutlineMemory,
    pub focus: FocusHandle,
    /// W4: the calendar month chosen in one thread (this session).
    pub month: Option<(PostId, YearMonth)>,
    /// P19: extra pages of replies shown in one thread (this session).
    pub more_replies: Option<(PostId, usize)>,
    /// P19: whether the Properties part is open (unset until the user opens or folds it).
    pub properties_open: Option<bool>,
    /// P17: the conversation's scroll (where each thread was left is the history's).
    pub scroll: gpui_kit::ScrollHandle,
}

impl InspectorState {
    /// The saved mode (cards when unset or unreadable) and the saved choices.
    pub(super) fn load(vault: Option<&Vault>, cx: &mut App) -> Self {
        let read = |key: SettingKey| vault.and_then(|vault| vault.get_setting(key).ok().flatten());
        let mode = read(SettingKey::InspectorMode).and_then(|key| PostView::from_key(&key)).unwrap_or_default();
        let memory = ViewMemory::from_json(read(SettingKey::ViewChoices).as_deref());
        let properties_open = read(SettingKey::InspectorProperties).and_then(|value| value.parse().ok());
        Self { mode, memory, outlines: OutlineMemory::default(), focus: cx.focus_handle(), month: None, more_replies: None, properties_open, scroll: Default::default() }
    }

    /// Queues `mode` for the settings table.
    pub(super) fn save_mode(vault: Option<&Vault>, mode: PostView) {
        let Some(vault) = vault else { return };
        if let Err(err) = vault.set_setting(SettingKey::InspectorMode, mode.key()) {
            eprintln!("simulacra: inspector mode not saved: {err}");
        }
    }

    /// P19: queues whether the Properties part is open for the settings table.
    pub(super) fn save_properties(vault: Option<&Vault>, open: bool) {
        let Some(vault) = vault else { return };
        if let Err(err) = vault.set_setting(SettingKey::InspectorProperties, &open.to_string()) {
            eprintln!("simulacra: properties part not saved: {err}");
        }
    }

    /// W8: remembers `view` for `owner` and queues the choices for the settings table.
    pub(super) fn remember(&mut self, vault: Option<&Vault>, owner: &ViewOwner, view: PostView) {
        self.memory.remember(owner, view);
        let Some(vault) = vault else { return };
        if let Err(err) = vault.set_setting(SettingKey::ViewChoices, &self.memory.to_json()) {
            eprintln!("simulacra: view choices not saved: {err}");
        }
    }

    /// The view the feed renders.
    pub fn view(&self) -> InspectorView {
        InspectorView { mode: self.mode, outlines: self.outlines.clone(), focus: self.focus.clone(), argument: None, month: self.month.clone(), more_replies: self.more_replies.clone(), properties_open: self.properties_open, scroll: self.scroll.clone(), agents: None }
    }
}
