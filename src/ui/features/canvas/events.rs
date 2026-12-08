//! What the canvas screen is given (the open canvas, its cards, the shelf) and what it asks
//! the shell to do.

use crate::domain::canvas::{CanvasSpec, PropertyLink, Template};
use crate::domain::frames::ToolKey;
use crate::domain::{PostId, Profile};
use gpui_kit::SharedString;
use std::collections::HashMap;
use std::rc::Rc;

/// What a card shows of its post.
#[derive(Debug, Clone, PartialEq)]
pub struct CardInfo {
    /// The first line.
    pub title: SharedString,
    /// The rest of the text.
    pub body: SharedString,
    pub author: Option<Profile>,
    pub author_name: SharedString,
    /// Locale key of the kind badge (`canvas.badge.<kind>`), when the post is not ordinary.
    pub badge: Option<&'static str>,
    /// The board of a frame post, shown as a small preview of it.
    pub frame: Option<FrameNode>,
}

/// What a frame's card shows of its board: the thinking tool and how many pieces it holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FrameNode {
    pub tool: ToolKey,
    pub pieces: usize,
}

/// One post on the shelf.
#[derive(Debug, Clone, PartialEq)]
pub struct ShelfRow {
    pub post: PostId,
    pub text: SharedString,
    pub author: SharedString,
}

/// The posts the shelf offers.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ShelfData {
    pub recent: Vec<ShelfRow>,
    /// Every post of the network, newest first (the search tab narrows it).
    pub everything: Rc<Vec<ShelfRow>>,
    /// Each collection's name and posts.
    pub collections: Vec<(SharedString, Vec<ShelfRow>)>,
    /// The thread open in the inspector.
    pub thread: Vec<ShelfRow>,
}

/// The canvas on screen.
#[derive(Debug, Clone, PartialEq)]
pub struct OpenCanvas {
    pub id: PostId,
    pub name: SharedString,
    pub spec: CanvasSpec,
}

/// Everything the screen shows.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CanvasData {
    pub canvas: Option<OpenCanvas>,
    pub cards: HashMap<PostId, CardInfo>,
    /// The network's canvases, most recent first.
    pub canvases: Vec<(PostId, SharedString)>,
    pub shelf: ShelfData,
    /// Post properties pointing at other posts, drawn as labelled connections.
    pub properties: Vec<PropertyLink>,
}

/// What the canvas asks the shell to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CanvasEvent {
    /// Keep this board for the canvas.
    Save(PostId, CanvasSpec),
    /// Show the post's thread.
    OpenPost(PostId),
    /// Open the full board of the frame post.
    OpenFrame(PostId),
    /// Show another canvas.
    Switch(PostId),
    /// Make a canvas, blank or from a starter board.
    New(Option<Template>),
    /// Rename the canvas (its post's edit).
    Rename(PostId),
    /// Write a sticky note at this board point.
    AddSticky((i32, i32)),
    /// Bring in the post's replies and quotes beside it.
    Expand(PostId),
    /// Write the "why" note of connection `u32` on this canvas.
    WriteWhy(PostId, u32),
    /// Save the board as an image.
    Export,
}
