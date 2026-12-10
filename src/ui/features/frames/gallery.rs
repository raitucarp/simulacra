//! "Think it through…": the gallery of thinking tools, a tab per family (only families with a
//! ready tool), each tool an illustrated card. Picking one asks the question in one sentence,
//! then Start opens the new frame's board.

use super::{labels, press, send, FrameEvent};
use crate::domain::frames::{Family, ToolKey};
use crate::theme::ThemeTokens;
use crate::ui::components::{DevId, KeyboardStop};
use crate::ui::dev_ids;
use crate::ui::features::data::{sheet_footer, sheet_frame, sheet_heading, sheet_hint, tr, DataAction, DataEvent, SheetParts};
use crate::ui::features::guides::{coach_mark, CoachMark};
use crate::ui::icons::LucideIcon;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::component::Sizable;
use gpui_kit::*;
use std::rc::Rc;

/// What the gallery shows.
pub struct GalleryView<'a> {
    pub tab: Family,
    /// The tool picked: the question step shows.
    pub picked: Option<ToolKey>,
    pub question: &'a Entity<InputState>,
    /// The first line of the post the frame is about.
    pub about: Option<String>,
    pub problem: Option<String>,
    pub on_event: DataAction,
}

/// The families with a ready tool, in order.
pub fn shown_families() -> Vec<Family> {
    Family::ALL.iter().copied().filter(|family| ToolKey::ready_in(*family).next().is_some()).collect()
}

fn tabs(view: &GalleryView<'_>, theme: &ThemeTokens) -> Div {
    let tab = |family: Family| {
        let button = Button::new(dev_ids::item(dev_ids::FRAME_GALLERY_TAB, family.key())).small().label(labels::family_name(family)).on_click(send(&view.on_event, FrameEvent::GalleryTab(family)));
        if family == view.tab { button.primary() } else { button.ghost() }
    };
    div().flex().flex_wrap().items_center().gap(theme.control_gap).children(shown_families().into_iter().map(tab)).children(coach_mark(CoachMark::FrameGallery, theme))
}

fn tool_card(tool: ToolKey, view: &GalleryView<'_>, theme: &ThemeTokens) -> impl IntoElement {
    let picture = div().flex().justify_center().child(super::art::tool_picture(tool, theme.frame_gallery_card_width).height(theme.frame_gallery_art_height));
    let name = div().text_size(theme.font_size_sm).font_weight(FontWeight::SEMIBOLD).text_color(theme.text_primary).child(labels::tool_name(tool));
    let blurb = div().text_size(theme.font_size_2xs).line_height(relative(theme.line_height_body)).text_color(theme.text_muted).child(labels::tool_blurb(tool));
    let hover = theme.hover_bg;
    div()
        .dev_id(dev_ids::item(dev_ids::FRAME_GALLERY_CARD, tool.key()))
        .w(theme.frame_gallery_card_width)
        .p(theme.spacing_sm)
        .rounded(theme.radius_md)
        .bg(theme.bg_card)
        .border(theme.border_width_hairline)
        .border_color(theme.border_subtle)
        .hover(move |style| style.bg(hover))
        .cursor_pointer()
        .pressable(theme, labels::tool_name(tool), press(&view.on_event, FrameEvent::PickTool(Some(tool))))
        .flex()
        .flex_col()
        .gap(theme.spacing_xs)
        .child(picture)
        .child(name)
        .child(blurb)
}

fn question_step(tool: ToolKey, view: &GalleryView<'_>, theme: &ThemeTokens) -> Div {
    let card = div().flex().items_center().gap(theme.control_gap).child(super::art::tool_picture(tool, theme.frame_head_art_width)).child(div().flex_1().min_w_0().flex().flex_col().gap(theme.spacing_3xs).child(sheet_heading(labels::tool_name(tool), theme)).child(sheet_hint(labels::tool_blurb(tool), theme)));
    let about = view.about.clone().map(|title| sheet_hint(rust_i18n::t!("frames.gallery.about", title = title).to_string(), theme));
    let problem = view.problem.clone().map(|text| crate::ui::features::data::sheet_notice(LucideIcon::CircleAlert, text, theme.accent_danger, theme));
    div().flex().flex_col().gap(theme.spacing_sm).child(card).children(about).child(sheet_heading(tr("frames.gallery.question"), theme)).child(Input::new(view.question)).children(problem)
}

fn footer(view: &GalleryView<'_>, theme: &ThemeTokens) -> Div {
    let footer = sheet_footer(theme);
    if view.picked.is_none() {
        return footer.child(Button::new(dev_ids::FRAME_GALLERY_CLOSE).ghost().small().label(tr("frames.board.cancel")).on_click(send(&view.on_event, FrameEvent::CloseGallery)));
    }
    let back = Button::new(dev_ids::FRAME_GALLERY_BACK).ghost().small().label(tr("frames.board.back")).on_click(send(&view.on_event, FrameEvent::PickTool(None)));
    let start = Button::new(dev_ids::FRAME_GALLERY_START).primary().small().label(tr("frames.gallery.start")).on_click(send(&view.on_event, FrameEvent::StartFromGallery));
    footer.child(back).child(start)
}

/// The gallery sheet.
pub fn render_gallery(view: GalleryView<'_>, theme: &ThemeTokens) -> Stateful<Div> {
    let body = match view.picked {
        Some(tool) => question_step(tool, &view, theme),
        None => div().flex().flex_col().gap(theme.spacing_sm).child(tabs(&view, theme)).child(div().flex().flex_wrap().gap(theme.spacing_sm).children(ToolKey::ready_in(view.tab).map(|tool| tool_card(tool, &view, theme)))),
    };
    let on_event = view.on_event.clone();
    let on_close = Rc::new(move |window: &mut Window, cx: &mut App| on_event(DataEvent::Frame(FrameEvent::CloseGallery), window, cx));
    let parts = SheetParts { dirty: false, id: dev_ids::FRAME_GALLERY, icon: LucideIcon::LayoutGrid, title: tr("frames.gallery.title"), subtitle: Some(tr("frames.gallery.subtitle")), body, footer: footer(&view, theme), on_close };
    sheet_frame(parts, theme)
}
