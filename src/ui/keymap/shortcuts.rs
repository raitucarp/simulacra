//! Every keyboard shortcut of the app as one data table. The bindings ([`super::install_keymap`])
//! and the shortcut sheet are both generated from [`SHORTCUTS`].
//!
//! Keys use gpui's notation; `secondary-` is Ctrl on Windows and Linux and Cmd on macOS.

use crate::ui::features::command_palette::CommandId;
use crate::domain::post::format::FormatMark;
use crate::ui::features::feed::StreamKey;
use super::reach::{Dir, ReachKey, ReachScope};

/// Where a shortcut is active (the key context it is bound in).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyScope {
    /// In the main window outside the writing window; a plain Ctrl+letter waits while typing (U-27).
    Shell,
    /// Inside a text field.
    Input,
    /// Inside the Agent Forge.
    Forge,
    /// Inside the command palette's search field.
    Palette,
    /// While the shortcut sheet is open.
    Sheet,
    /// While the image lightbox is open (sb C3).
    Lightbox,
    /// A review card waiting to be revealed or graded (sb C1).
    Review,
    /// The vault's add / edit form (U-04).
    VaultEditor,
    Stream, // P14: the main stream of posts, while no text field in it is focused
    Reach(ReachScope), // P15: a surface that used to need a mouse
}

/// A key of the review session: reveal the answer, or grade (pick an option in a quiz).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReviewKey {
    Again,
    Hard,
    Good,
    Easy,
    Reveal,
}

/// A palette navigation key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PaletteKey {
    Previous,
    Next,
    Confirm,
    Dismiss,
    NextGroup,
    PreviousGroup,
}

/// What a shortcut does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShortcutTarget {
    /// Runs a registry command through the shell dispatcher.
    Command(CommandId),
    /// Publishes the composer draft.
    SubmitPost,
    ForgeUndo,
    ForgeRedo,
    ForgeDismiss,
    Palette(PaletteKey),
    CloseSheet,
    Review(ReviewKey),
    /// Moves through or closes the image lightbox (sb C3).
    Lightbox(LightboxKey),
    /// Toggles a mark on the selection of a composer draft.
    Format(FormatMark),
    SaveDocument, // the vault form (U-04)
    Stream(StreamKey), // P14: moves through and acts on the stream's posts
    Reach(ReachKey), // P15: the mood grid, the Mind Graph, zoom, reordering, menus, pickers
}

/// A lightbox key (sb C3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LightboxKey { Close, Previous, Next }

/// One binding: a key chord, what it does and where.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Shortcut {
    pub keys: &'static str,
    pub target: ShortcutTarget,
    pub scope: KeyScope,
}

const fn shell(keys: &'static str, id: CommandId) -> Shortcut {
    Shortcut { keys, target: ShortcutTarget::Command(id), scope: KeyScope::Shell }
}

const fn palette(keys: &'static str, key: PaletteKey) -> Shortcut {
    Shortcut { keys, target: ShortcutTarget::Palette(key), scope: KeyScope::Palette }
}

const fn scoped(keys: &'static str, target: ShortcutTarget, scope: KeyScope) -> Shortcut {
    Shortcut { keys, target, scope }
}

const fn stream(keys: &'static str, key: StreamKey) -> Shortcut {
    Shortcut { keys, target: ShortcutTarget::Stream(key), scope: KeyScope::Stream }
}

const fn reach(keys: &'static str, key: ReachKey, scope: ReachScope) -> Shortcut { Shortcut { keys, target: ShortcutTarget::Reach(key), scope: KeyScope::Reach(scope) } }

use CommandId as C; use FormatMark as F; use PaletteKey as P; use ReviewKey as R; use ShortcutTarget as T; use StreamKey as S;
use Dir as D; use ReachKey as K; use ReachScope as W;

/// The keymap. The first chord of a target is the one shown next to it in menus and the palette.
pub const SHORTCUTS: &[Shortcut] = &[
    shell("secondary-p", C::OpenPalette),
    shell("secondary-k", C::OpenPalette),
    shell("secondary-shift-p", C::OpenCommands),
    shell("secondary-shift-k", C::SemanticSearch),
    shell("secondary-/", C::ShowShortcuts), shell("f1", C::ScreenGuide),
    shell("secondary-\\", C::ToggleSidebar), // U-27: Ctrl+B is Bold while typing
    shell("secondary-alt-b", C::ToggleRightSidebar), shell("alt-left", C::GoBack), shell("alt-right", C::GoForward), // P17
    shell("secondary-,", C::OpenSettings),
    shell("secondary-n", C::NewThread),
    shell("secondary-shift-space", C::NewNote),
    shell("secondary-o", C::ImportFile),
    shell("secondary-1", C::GoTimeline), shell("secondary-2", C::GoKnowledge), shell("secondary-3", C::GoAgents), shell("secondary-4", C::GoPersonas),
    shell("secondary-5", C::GoMindGraph), shell("secondary-6", C::GoReview), shell("secondary-7", C::GoInsights), shell("secondary-8", C::GoJournal),
    shell("secondary-alt-1", C::WorkspaceWrite), shell("secondary-alt-2", C::WorkspaceThink), shell("secondary-alt-3", C::WorkspaceShape), shell("secondary-alt-4", C::WorkspaceMap), // workspaces
    shell("secondary-alt-5", C::WorkspaceKnow), shell("secondary-alt-6", C::WorkspaceAgents), shell("secondary-alt-7", C::WorkspacePublish), shell("secondary-alt-8", C::WorkspaceAutomate),
    shell("secondary-9", C::GoArena), shell("secondary-0", C::GoJourney), shell("secondary-alt-p", C::PomodoroToggle), // WS4
    shell("shift-f1", C::OpenDocs), // WS6
    scoped("secondary-enter", T::SubmitPost, KeyScope::Input),
    scoped("secondary-b", T::Format(F::Bold), KeyScope::Input), scoped("secondary-i", T::Format(F::Italic), KeyScope::Input),
    scoped("secondary-u", T::Format(F::Underline), KeyScope::Input), scoped("secondary-e", T::Format(F::Code), KeyScope::Input),
    scoped("secondary-shift-s", T::Format(F::Spoiler), KeyScope::Input), scoped("secondary-s", T::SaveDocument, KeyScope::VaultEditor),
    scoped("secondary-z", T::ForgeUndo, KeyScope::Forge), scoped("secondary-shift-z", T::ForgeRedo, KeyScope::Forge),
    scoped("ctrl-y", T::ForgeRedo, KeyScope::Forge), scoped("escape", T::ForgeDismiss, KeyScope::Forge),
    palette("up", P::Previous), palette("down", P::Next), palette("enter", P::Confirm),
    palette("escape", P::Dismiss), palette("tab", P::NextGroup), palette("shift-tab", P::PreviousGroup),
    scoped("escape", T::CloseSheet, KeyScope::Sheet),
    scoped("escape", T::Lightbox(LightboxKey::Close), KeyScope::Lightbox),
    scoped("left", T::Lightbox(LightboxKey::Previous), KeyScope::Lightbox), scoped("right", T::Lightbox(LightboxKey::Next), KeyScope::Lightbox),
    scoped("space", T::Review(R::Reveal), KeyScope::Review), scoped("enter", T::Review(R::Reveal), KeyScope::Review),
    scoped("1", T::Review(R::Again), KeyScope::Review), scoped("2", T::Review(R::Hard), KeyScope::Review),
    scoped("3", T::Review(R::Good), KeyScope::Review), scoped("4", T::Review(R::Easy), KeyScope::Review),
    stream("j", S::Next), stream("down", S::Next), stream("k", S::Previous), stream("up", S::Previous), // P14
    stream("enter", S::Open), stream("r", S::Reply), stream("l", S::Like), stream(".", S::Menu), stream("tab", S::Leave), stream("shift-tab", S::LeaveBack),
    reach("shift-f10", K::ContextMenu, W::Anywhere), reach("menu", K::ContextMenu, W::Anywhere), reach("alt-up", K::MoveUp, W::Reorder), reach("alt-down", K::MoveDown, W::Reorder), // P15
    reach("left", K::Mood(D::Left), W::MoodGrid), reach("right", K::Mood(D::Right), W::MoodGrid), reach("up", K::Mood(D::Up), W::MoodGrid), reach("down", K::Mood(D::Down), W::MoodGrid), reach("enter", K::MoodChoose, W::MoodGrid), reach("space", K::MoodChoose, W::MoodGrid),
    reach("left", K::Graph(D::Left), W::MindGraph), reach("right", K::Graph(D::Right), W::MindGraph), reach("up", K::Graph(D::Up), W::MindGraph), reach("down", K::Graph(D::Down), W::MindGraph), reach("enter", K::GraphOpen, W::MindGraph), reach("escape", K::GraphClear, W::MindGraph), reach("shift-left", K::GraphPan(D::Left), W::MindGraph), reach("shift-right", K::GraphPan(D::Right), W::MindGraph), reach("shift-up", K::GraphPan(D::Up), W::MindGraph), reach("shift-down", K::GraphPan(D::Down), W::MindGraph),
    reach("secondary-=", K::ZoomIn, W::Canvas), reach("secondary--", K::ZoomOut, W::Canvas), reach("secondary-0", K::ZoomReset, W::Canvas), reach("secondary-=", K::ZoomIn, W::MindGraph), reach("secondary--", K::ZoomOut, W::MindGraph), reach("secondary-0", K::ZoomReset, W::MindGraph),
    reach("left", K::Emoji(D::Left), W::EmojiGrid), reach("right", K::Emoji(D::Right), W::EmojiGrid), reach("up", K::Emoji(D::Up), W::EmojiGrid), reach("down", K::Emoji(D::Down), W::EmojiGrid), reach("down", K::EmojiEnter, W::EmojiSearch), reach("enter", K::EmojiPickFirst, W::EmojiSearch), reach("down", K::SimilarNext, W::Similar), reach("up", K::SimilarPrevious, W::Similar), reach("enter", K::SimilarOpen, W::Similar),
];
