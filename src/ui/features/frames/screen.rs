//! The Frames screen, a place of the Think workspace: every frame of the network, the one
//! changed last first, each as its question, when it last changed and its frame card (the
//! tool's picture, name and pieces). Clicking a frame opens its board; New frame opens the
//! gallery. With no frame yet, a picture says what a frame is for.

use super::{frame_card, press, send, FrameEvent};
use crate::domain::Post;
use crate::state::store::FrameListing;
use crate::theme::ThemeTokens;
use crate::ui::components::{art_state, hero_band, ArtState, DevId, KeyboardStop};
use crate::ui::dev_ids;
use crate::ui::features::data::{tr, DataAction};
use crate::ui::icons::LucideIcon;
use crate::ui::illustration::{EmptyKey, Illustration};
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::{Icon, Sizable};
use gpui_kit::*;

/// One frame as the screen lists it: its listing and its post (for the card).
pub struct FrameRow<'a> {
    pub listing: FrameListing,
    pub post: &'a Post,
}

/// What the Frames screen shows.
pub struct FramesScreenView<'a> {
    pub rows: Vec<FrameRow<'a>>,
    pub on_event: DataAction,
}

/// The picture of the screen with no frame yet.
pub const EMPTY_ART: EmptyKey = EmptyKey::FramesEmpty;

/// The empty state: the picture, its title and its hint.
pub fn empty_state() -> ArtState {
    ArtState::titled(Illustration::empty(EMPTY_ART), tr("frames.screen.empty.title"), tr("frames.screen.empty.hint"))
}

/// "Changed <when>" under a frame's question.
pub fn changed_line(listing: &FrameListing) -> String {
    rust_i18n::t!("frames.screen.changed", when = crate::ui::format::date_time(listing.changed)).to_string()
}

fn new_button(on_event: &DataAction) -> Button {
    Button::new(dev_ids::FRAMES_NEW).primary().small().icon(Icon::new(LucideIcon::Plus)).label(tr("frames.screen.new")).on_click(send(on_event, FrameEvent::OpenGallery(None)))
}

fn header(view: &FramesScreenView<'_>, theme: &ThemeTokens) -> Div {
    let title = div().text_size(theme.font_size_xl).font_weight(FontWeight::SEMIBOLD).text_color(theme.text_primary).child(tr("frames.screen.title"));
    let count = div().text_size(theme.font_size_sm).text_color(theme.text_muted).child(crate::i18n::t_count("frames.screen.count", view.rows.len()));
    let titles = div().flex().items_baseline().gap(theme.control_gap).child(title).child(count);
    hero_band(theme).flex().items_center().gap(theme.control_gap).child(titles).child(div().ml_auto().child(new_button(&view.on_event)))
}

fn frame_row(row: &FrameRow<'_>, on_event: &DataAction, theme: &ThemeTokens) -> impl IntoElement {
    let question = div().text_size(theme.font_size_md).font_weight(FontWeight::SEMIBOLD).text_color(theme.text_primary).child(row.listing.question.clone());
    let changed = div().text_size(theme.font_size_2xs).text_color(theme.text_muted).child(changed_line(&row.listing));
    let hover = theme.hover_bg;
    div()
        .dev_id(dev_ids::item(dev_ids::FRAMES_ROW, row.listing.id.as_str()))
        .p(theme.spacing_sm)
        .rounded(theme.radius_md)
        .bg(theme.bg_card)
        .border(theme.border_width_hairline)
        .border_color(theme.border_subtle)
        .hover(move |style| style.bg(hover))
        .cursor_pointer()
        .pressable(theme, row.listing.question.clone(), press(on_event, FrameEvent::Open(row.listing.id.clone())))
        .flex()
        .flex_col()
        .gap(theme.spacing_xs)
        .child(question)
        .child(changed)
        .children(frame_card(row.post, row.listing.pieces, None, theme))
}

fn body(view: &FramesScreenView<'_>, theme: &ThemeTokens) -> Div {
    if view.rows.is_empty() {
        let start = press(&view.on_event, FrameEvent::OpenGallery(None));
        let new = crate::ui::components::ArtAction::new(dev_ids::FRAMES_EMPTY_NEW, LucideIcon::Plus, tr("frames.screen.new"), move |window, cx| start(window, cx)); // P18
        return art_state(empty_state().action(new), theme).py(theme.section_gap);
    }
    let rows = view.rows.iter().map(|row| frame_row(row, &view.on_event, theme));
    div().child(div().dev_id(dev_ids::FRAMES_LIST).flex().flex_col().gap(theme.stack_gap).children(rows))
}

/// The whole screen.
pub fn render_frames_screen(view: FramesScreenView<'_>, theme: &ThemeTokens) -> AnyElement {
    let column = div().w_full().max_w(theme.tasks_page_max_width).flex().flex_col().gap(theme.section_gap).child(header(&view, theme)).child(body(&view, theme));
    div().dev_id(dev_ids::FRAMES_SCREEN).size_full().overflow_y_scroll().bg(theme.bg_app).flex().justify_center().items_start().px(theme.panel_padding).py(theme.panel_padding).child(column).into_any_element()
}
