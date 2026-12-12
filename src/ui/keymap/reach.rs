//! P15 (U-26): the keys of features that used to need a mouse: the mood grid, the Mind Graph,
//! the canvas's zoom, Move up / Move down in ordered lists, the context menu of the focused
//! item, the emoji picker and the "Find similar" sheet. Each is one row of the central keymap
//! (`super::SHORTCUTS`) bound in the key context of its surface; the surface answers the one
//! [`Reach`] action, matching on its key.

use gpui_kit::component::menu::ShowContextMenu;
use super::ShortcutGroup;
use gpui_kit::Action;

/// A direction of an arrow key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dir {
    Left,
    Right,
    Up,
    Down,
}

impl Dir {
    /// The step of one press: x grows to the right, y downwards.
    pub const fn delta(self) -> (i32, i32) {
        match self {
            Self::Left => (-1, 0),
            Self::Right => (1, 0),
            Self::Up => (0, -1),
            Self::Down => (0, 1),
        }
    }
}

/// A key of a surface that used to need a mouse.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReachKey {
    /// Opens the context menu of the focused item, as a right click on it would.
    ContextMenu,
    MoveUp,
    MoveDown,
    /// Moves the mood point on the affect grid.
    Mood(Dir),
    /// Puts the mood point in the middle, or saves the check-in once it is placed.
    MoodChoose,
    /// Goes to the nearest node of the Mind Graph that way.
    Graph(Dir),
    GraphPan(Dir),
    GraphOpen,
    GraphClear,
    ZoomIn,
    ZoomOut,
    ZoomReset,
    /// Moves between the emoji of the picker's grid.
    Emoji(Dir),
    /// From the picker's search field down into its emoji.
    EmojiEnter,
    /// Picks the first emoji the picker shows (Enter in its search field).
    EmojiPickFirst,
    SimilarNext,
    SimilarPrevious,
    SimilarOpen,
}

/// Where a P15 key works.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReachScope {
    /// Anywhere in the main window.
    Anywhere,
    MoodGrid,
    MindGraph,
    Canvas,
    /// A row of an ordered list (a publication's outline, an argument, a collection).
    Reorder,
    EmojiGrid,
    EmojiSearch,
    Similar,
}

/// Key contexts of the surfaces.
pub const MOOD_GRID_KEY_CONTEXT: &str = "MoodGrid";
pub const MIND_GRAPH_KEY_CONTEXT: &str = "MindGraph";
pub const CANVAS_KEY_CONTEXT: &str = "CanvasBoard";
pub const REORDER_KEY_CONTEXT: &str = "Reorderable";
pub const EMOJI_GRID_KEY_CONTEXT: &str = "EmojiGrid";
pub const EMOJI_SEARCH_KEY_CONTEXT: &str = "EmojiSearch";
pub const SIMILAR_KEY_CONTEXT: &str = "SimilarSheet";

impl ReachScope {
    /// The key context predicate the scope's rows are bound in (never while a text field of
    /// the surface has the keyboard, except the emoji search field itself).
    pub const fn predicate(self) -> &'static str {
        match self {
            Self::Anywhere => super::SHELL_KEY_CONTEXT,
            Self::MoodGrid => MOOD_GRID_KEY_CONTEXT,
            Self::MindGraph => MIND_GRAPH_KEY_CONTEXT,
            Self::Canvas => "CanvasBoard && !Input",
            Self::Reorder => "Reorderable && !Input",
            Self::EmojiGrid => EMOJI_GRID_KEY_CONTEXT,
            Self::EmojiSearch => "EmojiSearch > Input",
            Self::Similar => SIMILAR_KEY_CONTEXT,
        }
    }
}

/// The action every P15 key dispatches; its surface matches on the key.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Action)]
#[action(namespace = simulacra, no_json)]
pub struct Reach(pub ReachKey);

/// The gpui action of `key`: the kit's own "open the context menu" for the menu key (as the
/// posts' "." is), else [`Reach`].
pub fn reach_action(key: ReachKey) -> Box<dyn Action> {
    match key {
        ReachKey::ContextMenu => Box::new(ShowContextMenu),
        key => Box::new(Reach(key)),
    }
}

/// The sheet section of `key`.
pub const fn reach_group(key: ReachKey) -> ShortcutGroup {
    match key {
        ReachKey::ContextMenu | ReachKey::MoveUp | ReachKey::MoveDown | ReachKey::SimilarNext | ReachKey::SimilarPrevious | ReachKey::SimilarOpen => ShortcutGroup::Menus,
        ReachKey::Mood(_) | ReachKey::MoodChoose | ReachKey::Emoji(_) | ReachKey::EmojiEnter | ReachKey::EmojiPickFirst => ShortcutGroup::Pickers,
        _ => ShortcutGroup::Canvas,
    }
}

/// Locale key of what `key` does, shared by every arrow of one family so the sheet shows
/// them on one row.
pub const fn reach_label_key(key: ReachKey) -> &'static str {
    match key {
        ReachKey::ContextMenu => "keymap.target.context_menu",
        ReachKey::MoveUp => "keymap.target.move_up",
        ReachKey::MoveDown => "keymap.target.move_down",
        ReachKey::Mood(_) => "keymap.target.mood_move",
        ReachKey::MoodChoose => "keymap.target.mood_choose",
        ReachKey::Graph(_) => "keymap.target.graph_move",
        ReachKey::GraphPan(_) => "keymap.target.graph_pan",
        ReachKey::GraphOpen => "keymap.target.graph_open",
        ReachKey::GraphClear => "keymap.target.graph_clear",
        ReachKey::ZoomIn => "keymap.target.zoom_in",
        ReachKey::ZoomOut => "keymap.target.zoom_out",
        ReachKey::ZoomReset => "keymap.target.zoom_reset",
        ReachKey::Emoji(_) => "keymap.target.emoji_move",
        ReachKey::EmojiEnter => "keymap.target.emoji_enter",
        ReachKey::EmojiPickFirst => "keymap.target.emoji_pick_first",
        ReachKey::SimilarNext => "keymap.target.similar_next",
        ReachKey::SimilarPrevious => "keymap.target.similar_previous",
        ReachKey::SimilarOpen => "keymap.target.similar_open",
    }
}
