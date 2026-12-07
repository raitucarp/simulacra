//! What the map-shaped boards share (connection circles, feedback loops, concept maps): the
//! links and suggestions a board shows, every interaction with them as one [`MapEvent`], and
//! the diagram: a square holding each piece as a small card at its spot, the links painted
//! under them with a chip halfway along each. Each renderer picks the spots and the bend.

use super::board::{BoardView, PieceView};
use super::map_geometry::{edge_path, Bend, Pt};
use crate::domain::canvas::LinkKind;
use crate::domain::frames::{LinkSuggestion, PieceLink, Spot};
use crate::domain::PostId;
use crate::theme::ThemeTokens;
use crate::ui::components::DevId;
use crate::ui::dev_ids;
use gpui_kit::component::input::InputState;
use gpui_kit::*;

/// One interaction with a map's links or its pieces' spots.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MapEvent {
    /// Starts drawing a link from a piece; clicking another finishes it; Cancel stops.
    StartLink(PostId),
    FinishLink(PostId),
    CancelLink,
    Flip(u32),
    Relation(u32, LinkKind),
    /// Opens the field for a link's own words; saving or cancelling closes it.
    Name(u32),
    SaveName,
    CancelName,
    Remove(u32),
    /// Keeps or drops the link an agent suggested with a piece.
    Keep(PostId),
    Drop(PostId),
    /// Drags a concept-map piece: pressed at a window point, moved, let go.
    Grab(PostId, (i32, i32)),
    Drag((i32, i32)),
    Release,
}

/// The links of a map-shaped board and what is going on with them.
#[derive(Default)]
pub struct MapView<'a> {
    /// The links whose two ends are on the board.
    pub edges: Vec<PieceLink>,
    /// The piece a link is being drawn from.
    pub linking: Option<PostId>,
    /// The link whose own words are being written, and its field.
    pub naming: Option<(u32, &'a Entity<InputState>)>,
    /// Where the user put concept-map pieces (the one being dragged where it is now).
    pub spots: Vec<(PostId, Spot)>,
    /// The concept-map piece being dragged.
    pub dragging: Option<PostId>,
    /// Links agents suggested, by the piece they came with.
    pub suggestions: Vec<(PostId, LinkSuggestion)>,
}

impl MapView<'_> {
    /// Where the user put `post`, if they did.
    pub fn spot(&self, post: &PostId) -> Option<Spot> {
        self.spots.iter().find(|(id, _)| id == post).map(|(_, spot)| *spot)
    }
}

/// A piece on the diagram and its centre, in pixels from the square's top left.
pub struct Placed<'a> {
    pub piece: &'a PieceView,
    pub at: Pt,
}

/// The pieces of `board` placed by `spot_of(index, count, piece)` (a unit-square spot).
pub fn place<'a>(board: &'a BoardView<'_>, theme: &ThemeTokens, spot_of: impl Fn(usize, usize, &PieceView) -> Spot) -> Vec<Placed<'a>> {
    let side = theme.frame_map_size.as_f32();
    let count = board.pieces.len();
    board.pieces.iter().enumerate().map(|(index, piece)| {
        let (x, y) = spot_of(index, count, piece);
        Placed { piece, at: (x * side, y * side) }
    }).collect()
}

/// The path of every link whose ends are both placed, in square pixels.
pub fn paths(board: &BoardView<'_>, placed: &[Placed<'_>], bend: Bend, theme: &ThemeTokens) -> Vec<(PieceLink, Vec<Pt>)> {
    let at = |post: &PostId| placed.iter().find(|placed| &placed.piece.id == post).map(|placed| placed.at);
    let half = (theme.frame_node_width.as_f32() / 2.0, theme.frame_node_height.as_f32() / 2.0);
    let side = theme.frame_map_size.as_f32();
    let edges = &board.map.edges;
    edges.iter().filter_map(|edge| {
        let (from, to) = (at(&edge.from)?, at(&edge.to)?);
        let paired = edges.iter().any(|other| other.from == edge.to && other.to == edge.from);
        Some((edge.clone(), edge_path(from, to, (side / 2.0, side / 2.0), bend, paired, half)))
    }).collect()
}

/// The square diagram: the links painted under the cards, their chips, and `extra` on top
/// (a loop badge).
pub fn diagram(board: &BoardView<'_>, placed: &[Placed<'_>], bend: Bend, extra: Option<AnyElement>, theme: &ThemeTokens) -> impl IntoElement {
    let links = paths(board, placed, bend, theme);
    let chips: Vec<AnyElement> = links.iter().map(|(edge, path)| super::map_chip::chip(edge, path, board, theme)).collect();
    let cards = placed.iter().map(|placed| super::map_node::node_card(placed, board, theme));
    let paint = super::map_paint::surface(links, theme);
    let square = div()
        .dev_id(dev_ids::FRAME_MAP)
        .relative()
        .flex_none()
        .w(theme.frame_map_size)
        .h(theme.frame_map_size)
        .rounded(theme.radius_md)
        .bg(theme.bg_card)
        .border(theme.border_width_hairline)
        .border_color(theme.border_subtle)
        .child(paint)
        .children(extra)
        .children(cards)
        .children(chips);
    super::map_drag::draggable(square, board)
}

/// The square, then beside it the board's one place (its pieces, writing, agent) and the
/// panel of suggestions, the link being named and what the map shows (loops).
pub fn layout(square: impl IntoElement, notes: Option<AnyElement>, board: &BoardView<'_>, theme: &ThemeTokens) -> AnyElement {
    let slot = crate::domain::frames::regions(board.tool).first().map(|region| super::slot::render_slot(region, board, theme));
    let panel = super::map_panel::panel(board, theme);
    let side = div().flex_1().min_w(theme.frame_gallery_card_width).flex().flex_col().gap(theme.spacing_sm).children(slot).children(panel).children(notes);
    let left = div().flex().flex_col().gap(theme.spacing_xs).child(square).child(super::map_panel::hint(board, theme));
    div().w_full().flex().flex_wrap().items_start().gap(theme.spacing_sm).child(left).child(side).into_any_element()
}
