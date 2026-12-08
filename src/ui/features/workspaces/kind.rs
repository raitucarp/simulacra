//! [`WorkspaceKind`]: the eight built-in workspaces, in tab order, with their words, icon,
//! welcome picture, switching command and the layout they open with.

use super::model::LayoutPreset;
use crate::ui::features::command_palette::CommandId;
use crate::ui::icons::LucideIcon;
use crate::ui::illustration::WorkspaceArt;
use serde::{Deserialize, Serialize};

/// A built-in workspace (a custom one copies the kind it was made from).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WorkspaceKind {
    #[default]
    Write,
    Think,
    Shape,
    Map,
    Know,
    Agents,
    Publish,
    Automate,
}

impl WorkspaceKind {
    /// Every kind, in tab order (Ctrl+Alt+1 is the first).
    pub const ALL: [Self; 8] = [Self::Write, Self::Think, Self::Shape, Self::Map, Self::Know, Self::Agents, Self::Publish, Self::Automate];

    /// Stable key: the id of its built-in workspace and part of its text keys.
    pub const fn key(self) -> &'static str {
        match self {
            Self::Write => "write",
            Self::Think => "think",
            Self::Shape => "shape",
            Self::Map => "map",
            Self::Know => "know",
            Self::Agents => "agents",
            Self::Publish => "publish",
            Self::Automate => "automate",
        }
    }

    /// The kind whose key is `key`.
    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|kind| kind.key() == key)
    }

    /// Locale key of its short tab label.
    pub fn label_key(self) -> String {
        format!("workspaces.kind.{}", self.key())
    }

    /// Locale key of one part of its welcome (`title`, `body`).
    pub fn welcome_key(self, part: &str) -> String {
        format!("workspaces.welcome.{}.{part}", self.key())
    }

    pub const fn icon(self) -> LucideIcon {
        match self {
            Self::Write => LucideIcon::PenLine,
            Self::Think => LucideIcon::Lightbulb,
            Self::Shape => LucideIcon::Shapes,
            Self::Map => LucideIcon::Map,
            Self::Know => LucideIcon::BookOpen,
            Self::Agents => LucideIcon::Bot,
            Self::Publish => LucideIcon::Send,
            Self::Automate => LucideIcon::Zap,
        }
    }

    /// The picture of its welcome.
    pub const fn art(self) -> WorkspaceArt {
        match self {
            Self::Write => WorkspaceArt::Write,
            Self::Think => WorkspaceArt::Think,
            Self::Shape => WorkspaceArt::Shape,
            Self::Map => WorkspaceArt::Map,
            Self::Know => WorkspaceArt::Know,
            Self::Agents => WorkspaceArt::Agents,
            Self::Publish => WorkspaceArt::Publish,
            Self::Automate => WorkspaceArt::Automate,
        }
    }

    /// The palette command (and Ctrl+Alt+digit) that switches to it.
    pub const fn command(self) -> CommandId {
        match self {
            Self::Write => CommandId::WorkspaceWrite,
            Self::Think => CommandId::WorkspaceThink,
            Self::Shape => CommandId::WorkspaceShape,
            Self::Map => CommandId::WorkspaceMap,
            Self::Know => CommandId::WorkspaceKnow,
            Self::Agents => CommandId::WorkspaceAgents,
            Self::Publish => CommandId::WorkspacePublish,
            Self::Automate => CommandId::WorkspaceAutomate,
        }
    }

    /// The kind `command` switches to.
    pub fn of_command(command: CommandId) -> Option<Self> {
        Self::ALL.into_iter().find(|kind| kind.command() == command)
    }

    /// How its columns start: the canvases want the room, the rest follow the app.
    pub const fn default_layout(self) -> LayoutPreset {
        match self {
            Self::Shape | Self::Map => LayoutPreset::Focus,
            _ => LayoutPreset::Follow,
        }
    }
}
