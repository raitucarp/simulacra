//! [`Workspace`]: one tab of the title bar and what it remembers: its name and icon, the places
//! its sidebar lists, the place it opens on, and its columns. Every field is optional in the
//! stored JSON (`None` follows the kind's defaults), so an old or hand-edited file still loads.

use super::kind::WorkspaceKind;
use super::places::{default_places, place_by_key};
use crate::ui::features::sidebar_left::SidebarPreference;
use serde::{Deserialize, Serialize};

/// How a workspace arranges the columns around the center.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct WorkspaceLayout {
    /// The left sidebar's width choice; `None` follows the app-wide one (Ctrl+B outside).
    pub sidebar: Option<SidebarPreference>,
    /// Whether the right panel shows; `None` follows the place (the timeline shows it).
    pub right_panel: Option<bool>,
}

/// The arrangements offered in Layout ▸.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LayoutPreset {
    /// Whatever the app and the place choose.
    Follow,
    /// Sidebar and right panel.
    Full,
    /// Sidebar, no right panel.
    Standard,
    /// The icon rail only: the most room for the center.
    Focus,
}

impl LayoutPreset {
    pub const ALL: [Self; 4] = [Self::Follow, Self::Full, Self::Standard, Self::Focus];

    pub const fn key(self) -> &'static str {
        match self {
            Self::Follow => "follow",
            Self::Full => "full",
            Self::Standard => "standard",
            Self::Focus => "focus",
        }
    }

    pub const fn layout(self) -> WorkspaceLayout {
        let (sidebar, right_panel) = match self {
            Self::Follow => (None, None),
            Self::Full => (Some(SidebarPreference::Auto), Some(true)),
            Self::Standard => (Some(SidebarPreference::Auto), Some(false)),
            Self::Focus => (Some(SidebarPreference::Rail), Some(false)),
        };
        WorkspaceLayout { sidebar, right_panel }
    }

    /// The preset `layout` is, if it is one.
    pub fn of(layout: WorkspaceLayout) -> Option<Self> {
        Self::ALL.into_iter().find(|preset| preset.layout() == layout)
    }
}

/// One workspace as stored.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Workspace {
    /// The kind's key for a built-in workspace, `custom-<n>` for one the user added.
    pub id: String,
    /// The built-in it is, or was made from (its welcome and defaults).
    pub kind: WorkspaceKind,
    /// The user's name for it; `None` shows the kind's label.
    pub name: Option<String>,
    /// An icon key of `super::icons`; `None` shows the kind's icon.
    pub icon: Option<String>,
    /// The place keys its sidebar lists, in order; `None` lists the kind's defaults.
    pub places: Option<Vec<String>>,
    /// The place it opens on (the last one visited in it).
    pub default_place: Option<String>,
    pub layout: WorkspaceLayout,
    pub hidden: bool,
    /// Its welcome was seen.
    pub welcomed: bool,
}

impl Default for Workspace {
    fn default() -> Self {
        Self::builtin(WorkspaceKind::Write)
    }
}

impl Workspace {
    /// The built-in workspace of `kind`, as it first appears.
    pub fn builtin(kind: WorkspaceKind) -> Self {
        Self { id: kind.key().to_string(), kind, name: None, icon: None, places: None, default_place: None, layout: kind.default_layout().layout(), hidden: false, welcomed: false }
    }

    /// Whether it is one of the eight built-ins (those can be hidden, not deleted).
    pub fn is_builtin(&self) -> bool {
        self.id == self.kind.key()
    }

    /// The keys of its places that exist, in order.
    pub fn place_keys(&self) -> Vec<&str> {
        match &self.places {
            Some(keys) => keys.iter().map(String::as_str).filter(|key| place_by_key(key).is_some()).collect(),
            None => default_places(self.kind),
        }
    }

    pub fn has_place(&self, key: &str) -> bool {
        self.place_keys().contains(&key)
    }

    /// The place it opens on: the remembered one while it is still listed, else its first.
    pub fn opening_place(&self) -> Option<&str> {
        let keys = self.place_keys();
        let remembered = self.default_place.as_deref().filter(|key| keys.contains(key));
        remembered.or_else(|| keys.first().copied())
    }

    /// The workspace with `key` listed or not (appended at the end when added).
    pub fn with_place_toggled(&self, key: &str) -> Self {
        let mut keys: Vec<String> = self.place_keys().into_iter().map(str::to_string).collect();
        match keys.iter().position(|listed| listed == key) {
            Some(at) => {
                keys.remove(at);
            }
            None if place_by_key(key).is_some() => keys.push(key.to_string()),
            None => {}
        }
        Self { places: Some(keys), ..self.clone() }
    }

    /// Back to how the built-in of its kind starts, keeping its id and visibility (and the
    /// name of a custom one, which has no other).
    pub fn reset(&self) -> Self {
        let name = if self.is_builtin() { None } else { self.name.clone() };
        Self { id: self.id.clone(), name, hidden: self.hidden, welcomed: self.welcomed, ..Self::builtin(self.kind) }
    }
}
