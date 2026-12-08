//! The icons a workspace can wear (Change icon ▸), by stable key: the eight of the built-ins,
//! then a few more.

use super::kind::WorkspaceKind;
use super::model::Workspace;
use crate::ui::icons::LucideIcon;

/// The built-ins' icons, offered first.
pub const WORK_ICONS: [(&str, LucideIcon); 8] = [
    ("pen", LucideIcon::PenLine),
    ("bulb", LucideIcon::Lightbulb),
    ("shapes", LucideIcon::Shapes),
    ("map", LucideIcon::Map),
    ("book", LucideIcon::BookOpen),
    ("bot", LucideIcon::Bot),
    ("send", LucideIcon::Send),
    ("bolt", LucideIcon::Zap),
];

/// More icons, offered after them.
pub const MORE_ICONS: [(&str, LucideIcon); 8] = [
    ("feather", LucideIcon::Feather),
    ("brain", LucideIcon::Brain),
    ("rocket", LucideIcon::Rocket),
    ("target", LucideIcon::Target),
    ("flame", LucideIcon::Flame),
    ("star", LucideIcon::Star),
    ("heart", LucideIcon::Heart),
    ("palette", LucideIcon::Palette),
];

/// Locale key of an icon's name.
pub fn icon_label_key(key: &str) -> String {
    format!("workspaces.icon.{key}")
}

/// The icon of `key`.
pub fn icon_by_key(key: &str) -> Option<LucideIcon> {
    WORK_ICONS.iter().chain(MORE_ICONS.iter()).find(|(stored, _)| *stored == key).map(|(_, icon)| *icon)
}

/// The key of the built-in icon of `kind`.
pub fn kind_icon_key(kind: WorkspaceKind) -> &'static str {
    WORK_ICONS.iter().find(|(_, icon)| *icon == kind.icon()).map(|(key, _)| *key).unwrap_or_default()
}

/// The icon `workspace` shows: its chosen one, else its kind's.
pub fn workspace_icon(workspace: &Workspace) -> LucideIcon {
    workspace.icon.as_deref().and_then(icon_by_key).unwrap_or(workspace.kind.icon())
}
