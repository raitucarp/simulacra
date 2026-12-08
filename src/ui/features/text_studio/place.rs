//! The Text studio place (the Shape workspace): its picture and what it does, then the posts it
//! can open, the ones already carrying a stack first. A click opens the panel on that post.

use super::{send, tr, StudioEvent, StudioTab};
use crate::state::store::StudioPostRow;
use crate::theme::ThemeTokens;
use crate::ui::components::DevId;
use crate::ui::dev_ids;
use crate::ui::features::data::DataAction;
use crate::ui::features::guides::GuideScreen;
use crate::ui::icons::LucideIcon;
use crate::ui::illustration::{EmptyKey, Illustration};
use gpui_kit::component::Icon;
use gpui_kit::*;

/// What the place shows.
pub struct PlaceView<'a> {
    pub rows: &'a [StudioPostRow],
    pub on_event: DataAction,
}

fn heading(theme: &ThemeTokens) -> Div {
    let art = GuideScreen::TextStudio.art().illustration(theme.guide_card_art_height);
    let title = div().font_family(theme.font_family_display.clone()).text_size(theme.font_size_xl).font_weight(FontWeight::BOLD).text_color(theme.text_primary).child(tr("studio.title"));
    let about = div().text_size(theme.font_size_sm).text_center().text_color(theme.text_secondary).child(tr("studio.place.about"));
    div().flex().flex_col().items_center().gap(theme.spacing_sm).child(art).child(title).child(about)
}

fn row(post: &StudioPostRow, on_event: &DataAction, theme: &ThemeTokens) -> Stateful<Div> {
    let shaped = post.modifiers > 0;
    let icon = Icon::new(if shaped { LucideIcon::Layers } else { LucideIcon::FileText }).size(theme.icon_size_sm);
    let excerpt = div().flex_1().min_w_0().truncate().text_size(theme.font_size_sm).text_color(theme.text_primary).child(post.excerpt.clone());
    let count = shaped.then(|| div().flex_none().px(theme.spacing_xs).rounded(theme.radius_full).bg(theme.accent_brand_subtle).text_size(theme.font_size_2xs).text_color(theme.accent_brand_text).child(rust_i18n::t!("studio.place.modifiers", count = post.modifiers).to_string()));
    let open = send(on_event, StudioEvent::Open(post.id.clone(), StudioTab::Modifiers));
    div()
        .id(dev_ids::item(dev_ids::STUDIO_PLACE_ROW, post.id.as_str()))
        .flex()
        .items_center()
        .gap(theme.control_gap)
        .p(theme.spacing_sm)
        .rounded(theme.radius_md)
        .bg(theme.bg_card)
        .border(theme.border_width_hairline)
        .border_color(theme.border_subtle)
        .cursor_pointer()
        .hover(|style| style.bg(theme.bg_elevated))
        .on_click(open)
        .child(div().flex_none().text_color(if shaped { theme.accent_brand_text } else { theme.text_muted }).child(icon))
        .child(excerpt)
        .children(count)
}

fn empty(theme: &ThemeTokens) -> Div {
    let art = Illustration::empty(EmptyKey::StudioEmpty).width(theme.review_empty_art_width);
    let note = div().text_size(theme.font_size_sm).text_center().text_color(theme.text_muted).child(tr("studio.place.empty"));
    div().flex().flex_col().items_center().gap(theme.spacing_sm).py(theme.section_gap).child(art).child(note)
}

/// The place: heading, then the posts (or the empty picture).
pub fn render_studio_place(view: &PlaceView<'_>, theme: &ThemeTokens) -> AnyElement {
    let pick = div().text_size(theme.font_size_xs).font_weight(FontWeight::SEMIBOLD).text_color(theme.text_secondary).child(tr("studio.place.pick"));
    let body = match view.rows.is_empty() {
        true => div().child(empty(theme)),
        false => div().flex().flex_col().gap(theme.spacing_xs).child(pick).children(view.rows.iter().map(|post| row(post, &view.on_event, theme))),
    };
    let column = div().w_full().max_w(theme.tasks_page_max_width).flex().flex_col().gap(theme.section_gap).child(heading(theme)).child(body);
    div().dev_id(dev_ids::STUDIO_PLACE).size_full().overflow_y_scroll().bg(theme.bg_app).flex().justify_center().items_start().p(theme.panel_padding).child(column).into_any_element()
}
