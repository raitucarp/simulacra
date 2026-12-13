//! A command button; "Reset all settings" and "Reset progress" are destructive and ask for a second click, and
//! "Stop indexing" is disabled while nothing is being indexed.

use super::super::catalog::{SettingRow, SettingsCommand};
use super::super::row::{element_id_of, RowContext};
use crate::ui::icons::LucideIcon;
use gpui_kit::base::Disableable;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::{Icon, Sizable};
use gpui_kit::*;
use super::super::text::tr;

const BUTTON_PART: &str = "run";
/// Prefix of the button label keys (`prefs.command.<id>`).
const LABEL_PREFIX: &str = "prefs.command";

const fn icon(command: SettingsCommand) -> LucideIcon {
    match command {
        SettingsCommand::ReplayWelcome => LucideIcon::Compass,
        SettingsCommand::ShowGuides => LucideIcon::Lightbulb,
        SettingsCommand::ReindexEmbeddings => LucideIcon::RefreshCw,
        SettingsCommand::CancelReindex => LucideIcon::X,
        SettingsCommand::OpenDatabaseFolder | SettingsCommand::OpenMediaFolder => LucideIcon::Folder,
        SettingsCommand::Backup => LucideIcon::Archive,
        SettingsCommand::Export => LucideIcon::Package,
        SettingsCommand::EncryptedSnapshot => LucideIcon::LockKeyhole,
        SettingsCommand::RestoreSnapshot => LucideIcon::ArchiveRestore,
        SettingsCommand::ClearCaches => LucideIcon::Trash,
        SettingsCommand::OpenKeymap => LucideIcon::Keyboard,
        SettingsCommand::ResetAll | SettingsCommand::ResetJourney => LucideIcon::Undo2,
        SettingsCommand::CopyDevApiToken => LucideIcon::Copy, // WS1
        SettingsCommand::RegenerateDevApiToken => LucideIcon::KeyRound,
        SettingsCommand::OpenDevApiExplorer => LucideIcon::ExternalLink,
        SettingsCommand::ManageNetworks => LucideIcon::Network, // U-59
        SettingsCommand::YourName => LucideIcon::IdCard, // U-59
    }
}

/// Locale key of what a destructive button says while it waits for the second click.
const fn confirm_key(command: SettingsCommand) -> &'static str {
    match command {
        SettingsCommand::ResetJourney => "prefs.ui.confirm_reset_journey", // WS4
        _ => "prefs.ui.confirm_reset",
    }
}

/// The translated label of `command`'s button.
pub(super) fn label(command: SettingsCommand) -> String {
    tr(&format!("{LABEL_PREFIX}.{}", command.id()))
}

/// The button running `command`.
pub(super) fn render(ctx: &RowContext, row: SettingRow, command: SettingsCommand) -> AnyElement {
    let on_command = ctx.actions.on_command.clone();
    let confirming = command.is_destructive() && ctx.data.confirming == Some(command);
    let text = if confirming { tr(confirm_key(command)) } else { label(command) };
    let idle = (command == SettingsCommand::CancelReindex && !ctx.data.indexing) || (command == SettingsCommand::Backup && ctx.data.backing_up);
    let button = Button::new(element_id_of(row, BUTTON_PART))
        .small()
        .disabled(idle)
        .icon(Icon::new(icon(command)).size(ctx.theme.icon_size_sm))
        .label(text)
        .on_click(move |_, window, cx| on_command(command, window, cx));
    match (command.is_destructive(), confirming) {
        (true, true) => button.danger(),
        (true, false) => button.outline().danger(),
        _ => button.outline(),
    }
    .into_any_element()
}
