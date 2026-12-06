//! [`WorkspacePrefs`]: every workspace in tab order and the active one, as immutable data with
//! pure updates. Parsing is lenient: unreadable JSON gives the defaults, an unreadable
//! workspace is dropped, and the eight built-ins are always there (a missing one is added back
//! in its place), so the stored row can never lock the user out of a workspace.

use super::kind::WorkspaceKind;
use super::model::Workspace;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Prefix of the ids of workspaces the user added.
const CUSTOM_PREFIX: &str = "custom-";

/// Everything the workspace tabs remember.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkspacePrefs {
    pub active: String,
    pub workspaces: Vec<Workspace>,
}

impl Default for WorkspacePrefs {
    fn default() -> Self {
        Self { active: WorkspaceKind::Write.key().to_string(), workspaces: WorkspaceKind::ALL.map(Workspace::builtin).to_vec() }
    }
}

impl WorkspacePrefs {
    pub fn to_json(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }

    /// Parses stored JSON, keeping whatever of it is readable.
    pub fn from_json(raw: &str) -> Self {
        let Ok(Value::Object(map)) = serde_json::from_str::<Value>(raw) else { return Self::default() };
        let active = map.get("active").and_then(Value::as_str).unwrap_or_default().to_string();
        let listed = map.get("workspaces").and_then(Value::as_array).cloned().unwrap_or_default();
        let workspaces = listed.into_iter().filter_map(|value| serde_json::from_value::<Workspace>(value).ok()).collect();
        Self { active, workspaces }.normalized()
    }

    /// Unique ids, every built-in present, and an active workspace that exists and shows.
    pub fn normalized(mut self) -> Self {
        let mut seen = std::collections::HashSet::new();
        self.workspaces.retain(|ws| !ws.id.is_empty() && seen.insert(ws.id.clone()) && (ws.is_builtin() || ws.id.starts_with(CUSTOM_PREFIX)));
        for (at, kind) in WorkspaceKind::ALL.into_iter().enumerate() {
            if !self.workspaces.iter().any(|ws| ws.id == kind.key()) {
                self.workspaces.insert(at.min(self.workspaces.len()), Workspace::builtin(kind));
            }
        }
        if !self.workspaces.iter().any(|ws| !ws.hidden) {
            self.workspaces[0].hidden = false;
        }
        if !self.visible().any(|ws| ws.id == self.active) {
            let first = self.visible().next().map(|ws| ws.id.clone()).unwrap_or_default();
            self.active = first;
        }
        self
    }

    /// The shown workspaces, in tab order.
    pub fn visible(&self) -> impl Iterator<Item = &Workspace> {
        self.workspaces.iter().filter(|ws| !ws.hidden)
    }

    pub fn get(&self, id: &str) -> Option<&Workspace> {
        self.workspaces.iter().find(|ws| ws.id == id)
    }

    /// The active workspace.
    pub fn current(&self) -> &Workspace {
        self.get(&self.active).unwrap_or(&self.workspaces[0])
    }

    /// The built-in of `kind`.
    pub fn builtin(&self, kind: WorkspaceKind) -> &Workspace {
        self.get(kind.key()).unwrap_or(&self.workspaces[0])
    }

    /// The prefs with `id` active (and shown).
    pub fn with_active(&self, id: &str) -> Self {
        let mut next = self.with(id, |ws| ws.hidden = false);
        next.active = id.to_string();
        next.normalized()
    }

    /// The prefs with workspace `id` changed by `change` (unchanged when there is none).
    pub fn with(&self, id: &str, change: impl FnOnce(&mut Workspace)) -> Self {
        let mut next = self.clone();
        if let Some(ws) = next.workspaces.iter_mut().find(|ws| ws.id == id) {
            change(ws);
        }
        next.normalized()
    }

    /// A fresh id for a workspace the user adds.
    fn next_custom_id(&self) -> String {
        let taken = |n: &usize| self.get(&format!("{CUSTOM_PREFIX}{n}")).is_some();
        let n = (1..).find(|n| !taken(n)).unwrap_or_default();
        format!("{CUSTOM_PREFIX}{n}")
    }

    /// The prefs with `workspace` added after `after` (at the end without one), made active;
    /// returns them and the new id.
    pub fn with_added(&self, mut workspace: Workspace, after: Option<&str>) -> (Self, String) {
        let id = self.next_custom_id();
        workspace.id = id.clone();
        workspace.hidden = false;
        let mut next = self.clone();
        let at = after.and_then(|after| next.workspaces.iter().position(|ws| ws.id == after)).map_or(next.workspaces.len(), |at| at + 1);
        next.workspaces.insert(at, workspace);
        (next.with_active(&id), id)
    }

    /// The prefs with a copy of `id` beside it, named `name`.
    pub fn with_duplicate(&self, id: &str, name: String) -> (Self, String) {
        let Some(source) = self.get(id) else { return (self.clone(), self.active.clone()) };
        let copy = Workspace { name: Some(name), welcomed: true, ..source.clone() };
        self.with_added(copy, Some(id))
    }

    /// The prefs without the custom workspace `id` (built-ins are only hidden).
    pub fn without(&self, id: &str) -> Self {
        let mut next = self.clone();
        next.workspaces.retain(|ws| ws.id != id || ws.is_builtin());
        next.normalized()
    }
}
