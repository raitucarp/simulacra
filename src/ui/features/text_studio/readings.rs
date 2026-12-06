//! The Material and Camera tabs: what the text is made of and where its camera stands, read
//! from the stack's output as meters, with the family's modifiers one click away.

use super::{family_icon, op_icon, send, tab_art, picture, tr, StudioEvent, StudioTab, StudioView};
use crate::domain::text_ops::lens::camera::read_camera;
use crate::domain::text_ops::lens::material::read_material;
use crate::domain::text_ops::{by_family, Family};
use crate::ui::dev_ids;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::{Icon, Sizable};
use gpui_kit::*;

/// A tab's picture, name and what it shows.
pub(super) fn tab_heading(tab: StudioTab, view: &StudioView) -> Div {
    let theme = &view.theme;
    let art = tab_art(tab).map(|art| picture(art, theme.review_empty_art_width));
    let about = div().text_size(theme.font_size_xs).text_center().text_color(theme.text_muted).child(tr(&format!("studio.tab.{}.about", tab.key())));
    div().flex().flex_col().items_center().gap(theme.spacing_xs).children(art).child(about)
}

/// A labelled bar from `low` to `high`, filled to `level` (0–100).
fn meter(name: &str, low: &str, high: &str, level: u8, view: &StudioView) -> Div {
    let theme = &view.theme;
    let caption = |key: &str| div().text_size(theme.font_size_2xs).text_color(theme.text_muted).child(tr(key));
    let fill = div().h_full().w(relative(f32::from(level) / 100.0)).rounded(theme.radius_full).bg(theme.accent_brand);
    let bar = div().w_full().h(theme.review_progress_height).rounded(theme.radius_full).bg(theme.border_subtle).child(fill);
    let ends = div().flex().justify_between().child(caption(low)).child(caption(high));
    let title = div().text_size(theme.font_size_xs).font_weight(FontWeight::SEMIBOLD).text_color(theme.text_primary).child(tr(name));
    div().flex().flex_col().gap(theme.spacing_3xs).child(title).child(bar).child(ends)
}

/// A named value ("Tone: warm").
fn fact(name: &str, value: &str, view: &StudioView) -> Div {
    let theme = &view.theme;
    let name = div().text_size(theme.font_size_xs).text_color(theme.text_muted).child(tr(name));
    let value = div().text_size(theme.font_size_xs).font_weight(FontWeight::SEMIBOLD).text_color(theme.text_primary).child(tr(value));
    div().flex().items_center().justify_between().child(name).child(value)
}

/// The family's modifiers as buttons that add one to the stack.
pub(super) fn quick_adds(family: Family, view: &StudioView) -> Div {
    let theme = &view.theme;
    let title = div().flex().items_center().gap(theme.inline_gap).text_size(theme.font_size_xs).font_weight(FontWeight::SEMIBOLD).text_color(theme.text_secondary).child(Icon::new(family_icon(family)).size(theme.icon_size_xs)).child(tr("studio.shift_with"));
    let buttons = by_family(family).map(|op| {
        let label = tr(&format!("studio.op.{}.name", op.key()));
        Button::new(dev_ids::item(dev_ids::STUDIO_ADD, op.key())).outline().xsmall().icon(Icon::new(op_icon(op.icon()))).label(label).on_click(send(&view.on_event, StudioEvent::Add(op.key(), Vec::new())))
    });
    div().flex().flex_col().gap(theme.spacing_xs).child(title).child(div().flex().flex_wrap().gap(theme.control_gap).children(buttons))
}

fn card(view: &StudioView) -> Div {
    let theme = &view.theme;
    div().flex().flex_col().gap(theme.spacing_sm).p(theme.card_padding).rounded(theme.radius_md).bg(theme.bg_card).border(theme.border_width_hairline).border_color(theme.border_subtle)
}

pub(super) fn material_tab(view: &StudioView) -> Div {
    let reading = read_material(&view.run.output);
    let readings = card(view)
        .child(meter("studio.material.diction", "studio.material.plain", "studio.material.elevated", reading.diction, view))
        .child(meter("studio.material.texture", "studio.material.terse", "studio.material.ornate", reading.texture, view))
        .child(fact("studio.material.tone", &format!("studio.tone.{}", reading.tone.key()), view));
    div().flex().flex_col().gap(view.theme.stack_gap).child(tab_heading(StudioTab::Material, view)).child(readings).child(quick_adds(Family::Material, view))
}

pub(super) fn camera_tab(view: &StudioView) -> Div {
    let reading = read_camera(&view.run.output);
    let readings = card(view)
        .child(fact("studio.camera.person", &format!("studio.person.{}", reading.person.key()), view))
        .child(meter("studio.camera.distance", "studio.camera.far", "studio.camera.close", reading.closeness, view))
        .child(meter("studio.camera.zoom", "studio.camera.summary", "studio.camera.scene", reading.zoom, view));
    div().flex().flex_col().gap(view.theme.stack_gap).child(tab_heading(StudioTab::Camera, view)).child(readings).child(quick_adds(Family::Camera, view))
}
