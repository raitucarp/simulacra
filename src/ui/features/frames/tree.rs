//! The tree renderer ([`Shape::Tree`](crate::domain::frames::Shape)), drawn sideways: the root
//! (the question) on the left, then each fixed place of the mode shown, its pieces branching
//! to the right ([`super::branch`]), the whole scrolling sideways when it grows wide. The
//! fishbone draws its own way ([`super::fishbone`]); a chain mode (five whys) is the problem
//! then its steps in a row. A tool worked two ways shows its modes above the board.
//!
//! Mode words are `frames.tool.<tool>.mode.<mode>.{name,hint}`.

use super::board::BoardView;
use super::shape::ShapeRenderer;
use super::{send, FrameEvent};
use crate::domain::frames::{is_chain, modes, regions_in, ToolKey};
use crate::theme::ThemeTokens;
use crate::ui::components::DevId;
use crate::ui::dev_ids;
use crate::ui::features::data::tr;
use crate::ui::icons::LucideIcon;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::{Icon, Sizable};
use gpui_kit::*;

/// The Tree renderer.
pub struct Tree;

/// How a tree board is drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Layout {
    /// The problem as the head, the cause categories as bones (Ishikawa).
    Fishbone,
    /// The problem, then each step answering the one before (five whys).
    Chain,
    /// The question, then each place, its pieces branching to the right.
    Branches,
}

/// The layout of a `tool` board showing `mode`.
pub fn layout(tool: ToolKey, mode: Option<&str>) -> Layout {
    match tool {
        ToolKey::Ishikawa => Layout::Fishbone,
        _ if is_chain(tool, mode) => Layout::Chain,
        _ => Layout::Branches,
    }
}

impl ShapeRenderer for Tree {
    fn render(&self, board: &BoardView<'_>, theme: &ThemeTokens) -> AnyElement {
        let body = match layout(board.tool, board.mode) {
            Layout::Fishbone => super::fishbone::fishbone(board, theme),
            Layout::Chain => sideways(board, "problem", theme),
            Layout::Branches => sideways(board, "root", theme),
        };
        let scroller = div().dev_id(dev_ids::FRAME_TREE).w_full().overflow_x_scroll().child(body.pb(theme.spacing_sm));
        div().w_full().flex().flex_col().gap(theme.spacing_sm).children(mode_switch(board, theme)).child(scroller).into_any_element()
    }
}

/// The root card: the question, under a small label (`frames.tree.<label>`).
pub fn root_card(board: &BoardView<'_>, label: &str, theme: &ThemeTokens) -> impl IntoElement {
    let label = div().text_size(theme.font_size_2xs).font_weight(FontWeight::SEMIBOLD).text_color(theme.accent_brand_text).child(tr(&format!("frames.tree.{label}")));
    let text = div().text_size(theme.font_size_sm).font_weight(FontWeight::SEMIBOLD).line_height(relative(theme.line_height_body)).text_color(theme.text_primary).child(board.question.clone());
    div()
        .dev_id(dev_ids::FRAME_TREE_ROOT)
        .w(theme.frame_gallery_card_width)
        .flex_none()
        .p(theme.card_padding)
        .rounded(theme.radius_md)
        .bg(theme.bg_callout)
        .border(theme.border_width_hairline)
        .border_color(theme.accent_brand)
        .flex()
        .flex_col()
        .gap(theme.spacing_3xs)
        .child(label)
        .child(text)
}

/// The arrow from one stage of a tree to the next.
pub fn arrow(theme: &ThemeTokens) -> Div {
    div().flex_none().pt(theme.spacing_lg).child(Icon::new(LucideIcon::ArrowRight).size(theme.icon_size_sm).text_color(theme.text_muted))
}

/// The root (under `label`), then each place of the mode shown, left to right.
fn sideways(board: &BoardView<'_>, label: &str, theme: &ThemeTokens) -> Div {
    let places = regions_in(board.tool, board.mode).flat_map(|region| {
        let slot = div().flex_none().min_w(theme.frame_gallery_card_width).child(super::slot::render_slot(region, board, theme));
        [arrow(theme), slot]
    });
    div().flex().items_start().gap(theme.spacing_sm).child(root_card(board, label, theme)).children(places)
}

fn mode_words(tool: ToolKey, mode: &str, part: &str) -> String {
    tr(&format!("frames.tool.{}.mode.{mode}.{part}", tool.key()))
}

/// One button per mode, the shown one filled, and what the shown mode does.
fn mode_switch(board: &BoardView<'_>, theme: &ThemeTokens) -> Option<Div> {
    let all = modes(board.tool);
    if all.len() < 2 {
        return None;
    }
    let buttons = all.into_iter().map(|mode| {
        let event = FrameEvent::SetMode { frame: board.frame.clone(), mode };
        let button = Button::new(dev_ids::item(dev_ids::FRAME_MODE, mode)).small().label(mode_words(board.tool, mode, "name")).on_click(send(&board.on_event, event));
        if Some(mode) == board.mode { button.primary() } else { button.ghost() }
    });
    let hint = board.mode.map(|mode| div().text_size(theme.font_size_2xs).text_color(theme.text_muted).child(mode_words(board.tool, mode, "hint")));
    Some(div().flex().flex_wrap().items_center().gap(theme.control_gap).children(buttons).children(hint))
}
