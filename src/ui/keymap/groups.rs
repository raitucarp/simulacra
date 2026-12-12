//! Grouping of the keymap for the shortcut sheet: sections, row labels and merged chords.

use super::shortcuts::{LightboxKey, PaletteKey, ReviewKey, ShortcutTarget, SHORTCUTS};
use crate::ui::features::feed::StreamKey;
use crate::ui::features::command_palette::{spec, CommandId};
use crate::ui::features::composer::format_label_key;
use rust_i18n::t;

/// A section of the shortcut sheet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShortcutGroup {
    General,
    Navigation,
    Writing,
    Palette,
    Forge,
    Review,
    Posts, // P14: the stream's keys
}

impl ShortcutGroup {
    /// Every section, in sheet order.
    pub const ALL: [ShortcutGroup; 7] = [Self::General, Self::Navigation, Self::Posts, Self::Writing, Self::Palette, Self::Forge, Self::Review];

    /// Locale key of the section title.
    pub const fn title_key(self) -> &'static str {
        match self {
            Self::General => "keymap.group.general",
            Self::Navigation => "keymap.group.navigation",
            Self::Writing => "keymap.group.writing",
            Self::Palette => "keymap.group.palette",
            Self::Forge => "keymap.group.forge",
            Self::Review => "keymap.group.review",
            Self::Posts => "keymap.group.posts",
        }
    }
}

/// The sheet section of a target.
pub fn group_of(target: ShortcutTarget) -> ShortcutGroup {
    match target {
        ShortcutTarget::Command(id) => command_group(id),
        ShortcutTarget::SubmitPost | ShortcutTarget::Format(_) | ShortcutTarget::SaveDocument => ShortcutGroup::Writing,
        ShortcutTarget::ForgeUndo | ShortcutTarget::ForgeRedo | ShortcutTarget::ForgeDismiss => ShortcutGroup::Forge,
        ShortcutTarget::Palette(_) => ShortcutGroup::Palette,
        ShortcutTarget::CloseSheet | ShortcutTarget::Lightbox(_) => ShortcutGroup::General,
        ShortcutTarget::Review(_) => ShortcutGroup::Review,
        ShortcutTarget::Stream(_) => ShortcutGroup::Posts,
    }
}

fn command_group(id: CommandId) -> ShortcutGroup {
    match id {
        CommandId::GoTimeline | CommandId::GoKnowledge | CommandId::GoAgents | CommandId::GoPersonas
        | CommandId::GoMindGraph | CommandId::GoReview | CommandId::GoInsights | CommandId::GoJournal | CommandId::GoJourney | CommandId::GoArena | CommandId::GoTasks | CommandId::GoRules | CommandId::GoPublications | CommandId::GoAlchemy | CommandId::GoTextStudio | CommandId::GoCanvas | CommandId::GoVersions | CommandId::GoFrames | CommandId::OpenInbox | CommandId::WorkspaceWrite | CommandId::WorkspaceThink | CommandId::WorkspaceShape | CommandId::WorkspaceMap | CommandId::WorkspaceKnow | CommandId::WorkspaceAgents | CommandId::WorkspacePublish | CommandId::WorkspaceAutomate | CommandId::ToggleSidebar | CommandId::ToggleRightSidebar => {
            ShortcutGroup::Navigation
        }
        CommandId::NewThread | CommandId::NewNote | CommandId::ImportFile | CommandId::NewAgent | CommandId::NewAgentFromDescription | CommandId::NewJournalEntry => ShortcutGroup::Writing,
        _ => ShortcutGroup::General,
    }
}

/// Locale-resolved description of a target (a command's registry title).
pub fn target_label(target: ShortcutTarget) -> String {
    match (target, target_label_key(target)) {
        (ShortcutTarget::Command(id), _) => spec(id).title(),
        (_, Some(key)) => t!(key).to_string(),
        (_, None) => String::new(),
    }
}

/// Locale key of a non-command target's description.
pub const fn target_label_key(target: ShortcutTarget) -> Option<&'static str> {
    Some(match target {
        ShortcutTarget::Command(_) => return None,
        ShortcutTarget::SubmitPost => "keymap.target.submit_post",
        ShortcutTarget::SaveDocument => "keymap.target.save_document",
        ShortcutTarget::ForgeUndo => "keymap.target.forge_undo",
        ShortcutTarget::ForgeRedo => "keymap.target.forge_redo",
        ShortcutTarget::ForgeDismiss => "keymap.target.forge_dismiss",
        ShortcutTarget::CloseSheet => "keymap.target.close_sheet",
        ShortcutTarget::Palette(key) => palette_label_key(key),
        ShortcutTarget::Lightbox(LightboxKey::Close) => "keymap.target.lightbox_close",
        ShortcutTarget::Lightbox(LightboxKey::Previous) => "keymap.target.lightbox_previous",
        ShortcutTarget::Lightbox(LightboxKey::Next) => "keymap.target.lightbox_next",
        ShortcutTarget::Review(key) => review_label_key(key),
        ShortcutTarget::Format(mark) => format_label_key(mark),
        ShortcutTarget::Stream(key) => stream_label_key(key),
    })
}

/// P14: what each stream key does, for the sheet.
const fn stream_label_key(key: StreamKey) -> &'static str {
    match key {
        StreamKey::Next => "keymap.target.stream_next",
        StreamKey::Previous => "keymap.target.stream_previous",
        StreamKey::Open => "keymap.target.stream_open",
        StreamKey::Reply => "keymap.target.stream_reply",
        StreamKey::Like => "keymap.target.stream_like",
        StreamKey::Menu => "keymap.target.stream_menu",
        StreamKey::Leave => "keymap.target.stream_leave",
        StreamKey::LeaveBack => "keymap.target.stream_leave_back",
    }
}

const fn review_label_key(key: ReviewKey) -> &'static str {
    match key {
        ReviewKey::Again => "keymap.target.review_again",
        ReviewKey::Hard => "keymap.target.review_hard",
        ReviewKey::Good => "keymap.target.review_good",
        ReviewKey::Easy => "keymap.target.review_easy",
        ReviewKey::Reveal => "keymap.target.review_reveal",
    }
}

const fn palette_label_key(key: PaletteKey) -> &'static str {
    match key {
        PaletteKey::Previous => "keymap.target.palette_previous",
        PaletteKey::Next => "keymap.target.palette_next",
        PaletteKey::Confirm => "keymap.target.palette_confirm",
        PaletteKey::Dismiss => "keymap.target.palette_dismiss",
        PaletteKey::NextGroup => "keymap.target.palette_next_group",
        PaletteKey::PreviousGroup => "keymap.target.palette_previous_group",
    }
}

/// One sheet row: a target and every chord bound to it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SheetRow {
    pub target: ShortcutTarget,
    pub chords: Vec<&'static str>,
}

/// The rows of `group`, one per target (aliases merged), in keymap order.
pub fn sheet_rows(group: ShortcutGroup) -> Vec<SheetRow> {
    SHORTCUTS.iter().filter(|shortcut| group_of(shortcut.target) == group).fold(Vec::new(), |mut rows: Vec<SheetRow>, shortcut| {
        match rows.iter_mut().find(|row| row.target == shortcut.target) {
            Some(row) => row.chords.push(shortcut.keys),
            None => rows.push(SheetRow { target: shortcut.target, chords: vec![shortcut.keys] }),
        }
        rows
    })
}
