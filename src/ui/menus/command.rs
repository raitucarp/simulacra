//! Menu items that run a registry command: the command's title and icon, and its action, so
//! the row shows the command's shortcut and the shell runs it (menus set `action_context` to
//! the shell's focus).

use super::item::MenuItem;
use super::text::MenuText;
use crate::ui::features::command_palette::{spec, CommandId};
use crate::ui::keymap::RunCommand;

use CommandId as C;

/// Id prefix of command items (`command.<wire key>`).
pub const COMMAND_PREFIX: &str = "command.";
/// Wire key prefix of the commands opening one Insights view, and the keys of those views' names.
const INSIGHTS_PREFIX: &str = "insights_";
const INSIGHTS_VIEW_PREFIX: &str = "insights.view.";

/// The item running `id`.
pub fn command_item(id: CommandId) -> MenuItem {
    let command = spec(id);
    MenuItem::new(format!("{COMMAND_PREFIX}{}", id.wire_key()), MenuText::keyed(command.title_key(), command.title())).icon(command.icon).action(Box::new(RunCommand(id)))
}

/// The items of the ready commands among `ids`, in order (planned ones stay hidden).
pub fn command_items(ids: &[CommandId]) -> Vec<MenuItem> {
    ids.iter().copied().filter(|id| spec(*id).is_listed()).map(command_item).collect()
}

/// [`command_item`] in a menu that already says where its commands go (Go, Insights): the
/// place's or the view's own name, without "Go to" or "Insights:".
pub fn named_command_item(id: CommandId) -> MenuItem {
    let item = command_item(id);
    match name_key(id) {
        Some(key) => MenuItem { label: MenuText::key(key), ..item },
        None => item,
    }
}

/// [`command_items`] of [`named_command_item`]s.
pub fn named_command_items(ids: &[CommandId]) -> Vec<MenuItem> {
    ids.iter().copied().filter(|id| spec(*id).is_listed()).map(named_command_item).collect()
}

/// The key of the name of the place or view `id` opens.
fn name_key(id: CommandId) -> Option<String> {
    let place = match id {
        C::GoTimeline => "nav.home",
        C::GoKnowledge => "nav.knowledge",
        C::GoAgents => "nav.agent_lab",
        C::GoPersonas => "lab.mode_personas",
        C::GoMindGraph => "nav.mind_graph",
        C::GoReview => "nav.review",
        C::GoInsights => "nav.insights",
        C::GoJournal => "nav.journal",
        C::GoJourney => "nav.journey",
        C::GoArena => "nav.arena",
        C::GoTasks => "nav.tasks",
        C::GoRules => "nav.rules", C::GoTextStudio => "nav.text_studio",
        C::GoPublications => "nav.publications",
        C::GoVersions => "nav.versions", C::GoFrames => "nav.frames",
        C::GoCanvas => "nav.canvas",
        C::GoAlchemy => "nav.alchemy",
        _ => return crate::ui::features::workspaces::WorkspaceKind::of_command(id).map(|kind| kind.label_key()).or_else(|| id.wire_key().strip_prefix(INSIGHTS_PREFIX).map(|view| format!("{INSIGHTS_VIEW_PREFIX}{view}"))),
    };
    Some(place.to_string())
}
