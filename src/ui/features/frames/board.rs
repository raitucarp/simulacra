//! The board a frame opens on: a header (Back, the tool's picture and name, the question,
//! "Version history", "Ask agents to fill in"), the board in the tool's shape, and the tray of pieces that sit in
//! no place. It fills the stream pane, beside the inspector showing the selected piece.

use super::{labels, send, FrameEvent};
use crate::domain::frames::{FrameSpec, PieceOutput, Place, ToolKey};
use crate::domain::PostId;
use crate::theme::ThemeTokens;
use crate::ui::components::DevId;
use crate::ui::dev_ids;
use crate::ui::features::data::DataAction;
use crate::ui::features::guides::{coach_mark, CoachMark};
use crate::ui::icons::LucideIcon;
use gpui_kit::base::Disableable;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::input::InputState;
use gpui_kit::component::{Icon, Sizable};
use gpui_kit::*;
use std::collections::HashSet;

/// One piece as the board shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PieceView {
    pub id: PostId,
    pub place: Place,
    /// Its first line.
    pub text: String,
    pub author: String,
    /// An existing post linked in.
    pub linked: bool,
    /// What its place can turn it into (a to-do, a drafted reply).
    pub output: Option<PieceOutput>,
}

/// The slot being written in, and its field.
pub struct Writing {
    pub place: Place,
    pub input: Entity<InputState>,
}

/// Everything the board shows.
pub struct BoardView<'a> {
    pub frame: PostId,
    pub tool: ToolKey,
    pub question: String,
    /// The frame's spec (its tool's numbers and picks, such as a table's weights).
    pub spec: &'a FrameSpec,
    pub pieces: Vec<PieceView>,
    pub selected: Option<PostId>,
    pub writing: Option<&'a Writing>,
    /// The mode shown, for a tool worked two ways (First principles, Five whys).
    pub mode: Option<&'static str>,
    /// Tree pieces whose branches are folded.
    pub collapsed: &'a HashSet<PostId>,
    /// Agents could be asked now (a key, not quiet hours).
    pub can_ask: bool,
    /// The links of a map-shaped board (empty for the others).
    pub map: super::MapView<'a>,
    pub on_event: DataAction,
}

impl BoardView<'_> {
    /// The pieces at `place`, in order.
    pub fn at<'b>(&'b self, place: &'b Place) -> impl Iterator<Item = &'b PieceView> {
        self.pieces.iter().filter(move |piece| &piece.place == place)
    }

    /// The field, when `place` is being written in.
    pub fn writing_at(&self, place: &Place) -> Option<&Entity<InputState>> {
        self.writing.filter(|writing| &writing.place == place).map(|writing| &writing.input)
    }
}

fn title_block(view: &BoardView<'_>, theme: &ThemeTokens) -> Div {
    let tool = div().text_size(theme.font_size_xs).font_weight(FontWeight::SEMIBOLD).text_color(theme.accent_brand_text).child(labels::tool_name(view.tool));
    let question = div().text_size(theme.font_size_xl).font_weight(FontWeight::SEMIBOLD).text_color(theme.text_primary).child(view.question.clone());
    let count = div().text_size(theme.font_size_xs).text_color(theme.text_muted).child(labels::piece_count(view.pieces.len()));
    div().flex_1().min_w_0().flex().flex_col().gap(theme.spacing_3xs).child(tool).child(question).child(count)
}

fn header(view: &BoardView<'_>, theme: &ThemeTokens) -> Div {
    let back = Button::new(dev_ids::FRAME_BACK).ghost().small().icon(Icon::new(LucideIcon::ArrowLeft)).label(crate::ui::features::data::tr("frames.board.back")).on_click(send(&view.on_event, FrameEvent::Close));
    let ask = Button::new(dev_ids::FRAME_ASK).outline().small().icon(Icon::new(LucideIcon::Sparkles)).label(crate::ui::features::data::tr("frames.board.ask")).disabled(!view.can_ask).on_click(send(&view.on_event, FrameEvent::AskAgents { frame: view.frame.clone(), place: None }));
    let history = Button::new(dev_ids::FRAME_HISTORY).ghost().small().icon(Icon::new(LucideIcon::RotateCcwClock)).label(crate::ui::features::data::tr("data.history.title")).on_click(send(&view.on_event, FrameEvent::History(view.frame.clone())));
    let picture = div().flex_none().child(super::art::tool_picture(view.tool, theme.frame_head_art_width));
    let actions = div().flex().items_center().gap(theme.control_gap).child(history).child(ask).children(coach_mark(CoachMark::FrameAsk, theme)).children(coach_mark(CoachMark::FrameBoard, theme));
    div().flex().flex_col().gap(theme.spacing_sm).child(div().flex().child(back)).child(div().flex().items_center().gap(theme.control_gap).child(picture).child(title_block(view, theme)).child(actions))
}

/// The pieces that sit in no place of the board (written by a newer version, or moved off).
fn tray(view: &BoardView<'_>, theme: &ThemeTokens) -> Option<Div> {
    let placed = |piece: &&PieceView| crate::domain::frames::tree::holds(view.tool, &view.pieces, &piece.place);
    let loose: Vec<&PieceView> = view.pieces.iter().filter(|piece| !placed(piece)).collect();
    if loose.is_empty() {
        return None;
    }
    let heading = div().text_size(theme.font_size_2xs).font_weight(FontWeight::SEMIBOLD).text_color(theme.text_muted).child(labels::place_name(view.tool, &Place::Unplaced));
    let cards = loose.into_iter().map(|piece| super::piece::piece_card(piece, view, theme));
    Some(div().flex().flex_col().gap(theme.spacing_xs).child(heading).child(div().flex().flex_wrap().gap(theme.spacing_xs).children(cards)))
}

/// The whole board of `view`.
pub fn render_board(view: BoardView<'_>, theme: &ThemeTokens) -> AnyElement {
    let shape = super::shape::renderer(view.tool.shape()).render(&view, theme);
    let column = div().w_full().flex().flex_col().gap(theme.section_gap).child(header(&view, theme)).child(shape).children(tray(&view, theme));
    div().dev_id(dev_ids::FRAME_BOARD).size_full().overflow_y_scroll().bg(theme.bg_app).p(theme.panel_padding).child(column).into_any_element()
}
