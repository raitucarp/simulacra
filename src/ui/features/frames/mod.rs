//! Frames (the untools.co thinking tools, posts as pieces): the board a frame opens on, the
//! shape renderers that draw it, the gallery of tools, the frame card on the timeline, the Frames screen and the
//! post-menu entries. Every interaction travels to the shell as one
//! [`DataEvent::Frame`](crate::ui::features::data::DataEvent).
//!
//! Adding a tool on the UI side: a renderer for its [`Shape`](crate::domain::frames::Shape) in
//! [`shape::renderer`] if it has none yet, its words in the locale files
//! (`frames.tool.<key>.*`), its part pictures in [`art::region_art`], a palette command in
//! [`commands::TOOL_COMMANDS`], and its menu place is already in [`menus::TREE`].

pub mod art;
pub mod board;
pub mod branch;
pub mod card;
pub mod circles;
pub mod commands;
pub mod concept;
pub mod conflict;
pub mod drag;
pub mod fishbone;
pub mod gallery;
pub mod grid;
pub mod labels;
pub mod loop_map;
pub mod map;
pub mod map_chip;
pub mod map_drag;
pub mod map_geometry;
pub mod map_loops;
pub mod map_node;
pub mod map_paint;
pub mod map_panel;
pub mod levels;
pub mod matrix_view;
pub mod menus;
pub mod perspectives;
pub mod piece;
pub mod post_menu;
pub mod screen;
pub mod shape;
pub mod slot;
pub mod steps;
#[cfg(test)]
mod steps_tests;
pub mod table;
pub mod tree;
pub mod zwicky_view;
#[cfg(test)]
mod grid_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_views;
#[cfg(test)]
#[path = "tests/maps.rs"]
mod tests_maps;
#[cfg(test)]
mod tests_screen;
#[cfg(test)]
mod tests_tree;

pub use board::{render_board, BoardView, PieceView, Writing};
pub use card::frame_card;
pub use gallery::{render_gallery, GalleryView};
pub use screen::{render_frames_screen, FrameRow, FramesScreenView};
pub use map::{MapEvent, MapView};

use crate::domain::frames::{Family, Place, TableEdit, ToolKey};
use crate::domain::PostId;
use crate::ui::features::data::{DataAction, DataEvent};
use gpui_kit::{App, ClickEvent, Window};

/// One interaction with a frame, its board or the gallery.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FrameEvent {
    /// The gallery, about a post or blank; its tab; picking a tool; starting; closing.
    OpenGallery(Option<PostId>),
    GalleryTab(Family),
    PickTool(Option<ToolKey>),
    StartFromGallery,
    CloseGallery,
    /// Starts a frame about a post at once (its first line is the question).
    Start { tool: ToolKey, about: PostId },
    /// Opens the board of a frame; Back closes it.
    Open(PostId),
    Close,
    /// Opens the board's version timeline in the Versions place.
    History(PostId),
    /// Shows a piece's thread in the inspector.
    Select(PostId),
    /// The inline "write a piece here" of a slot, sending it, putting it away.
    WriteIn(Place),
    SubmitPiece,
    CancelWrite,
    Move { frame: PostId, piece: PostId, place: Place },
    Remove { frame: PostId, piece: PostId },
    /// Links an existing post in.
    Link { frame: PostId, post: PostId, place: Place },
    /// Turns a piece into a to-do.
    Todo { frame: PostId, piece: PostId },
    /// Opens the composer on the reply a piece drafts (an SBI frame's feedback).
    Draft { frame: PostId, piece: PostId },
    /// Asks agents to fill the frame in (`None`: every place) or one place.
    AskAgents { frame: PostId, place: Option<Place> },
    /// Changes a table's numbers or picks (a weight, a score, a Zwicky pick).
    Table { frame: PostId, edit: TableEdit },
    /// Publishes the combination picked on a Zwicky box as a post.
    SaveCombination(PostId),
    /// Folds or unfolds the branches under a tree piece.
    Toggle(PostId),
    /// Shows another mode of the board (First principles, Five whys).
    SetMode { frame: PostId, mode: &'static str },
    /// Links between the pieces of a map-shaped board, and where its pieces sit.
    Map(MapEvent),
}

/// A click that sends `event` to the shell.
pub(crate) fn send(on_event: &DataAction, event: FrameEvent) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
    let on_event = on_event.clone();
    move |_, window, cx| on_event(DataEvent::Frame(event.clone()), window, cx)
}

/// What pressing a custom control does: sends `event` to the shell (click, Enter or Space).
pub(crate) fn press(on_event: &DataAction, event: FrameEvent) -> crate::ui::components::Activate {
    let on_event = on_event.clone();
    std::rc::Rc::new(move |window, cx| on_event(DataEvent::Frame(event.clone()), window, cx))
}
