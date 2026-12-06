//! The World tab (Text World Theory): the world-builders the text sets up (time, place,
//! enactors, objects), editable, and its propositions, each marked as advancing the world or
//! not. Edits are kept with the studio; the text itself is untouched.

use super::readings::tab_heading;
use super::{send, tr, StudioEvent, StudioTab, StudioView};
use crate::domain::text_ops::lens::world::{text_world, Proposition, TextWorld, WorldKind};
use crate::ui::dev_ids;
use crate::ui::icons::LucideIcon;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::input::Input;
use gpui_kit::component::{Icon, Selectable, Sizable};
use gpui_kit::*;

fn kind_icon(kind: WorldKind) -> LucideIcon {
    match kind {
        WorldKind::Time => LucideIcon::Clock,
        WorldKind::Place => LucideIcon::MapPin,
        WorldKind::Enactor => LucideIcon::Users,
        WorldKind::Object => LucideIcon::Package,
    }
}

/// The four kinds, each with how many builders it has.
fn kind_picker(world: &TextWorld, view: &StudioView) -> Div {
    let buttons = WorldKind::ALL.map(|kind| {
        let label = format!("{} · {}", tr(&format!("studio.world.{}", kind.key())), world.of(kind).count());
        Button::new(dev_ids::item(dev_ids::STUDIO_LENS, kind.key())).ghost().small().selected(kind == view.world_kind).icon(Icon::new(kind_icon(kind))).label(label).on_click(send(&view.on_event, StudioEvent::WorldKind(kind)))
    });
    div().flex().flex_wrap().gap(view.theme.spacing_3xs).children(buttons)
}

/// The builders of the open kind as chips, each with a cross, and the field adding one.
fn builders(world: &TextWorld, view: &StudioView) -> Div {
    let theme = &view.theme;
    let kind = view.world_kind;
    let chips = world.of(kind).enumerate().map(|(index, entry)| {
        let remove = StudioEvent::WorldRemove(kind, entry.text.clone());
        Button::new(dev_ids::item(dev_ids::STUDIO_WORLD_ADD, &format!("{}-{index}", kind.key()))).outline().xsmall().label(entry.text.clone()).icon(Icon::new(LucideIcon::X)).tooltip(tr("studio.world.remove")).on_click(send(&view.on_event, remove))
    });
    let none = (world.of(kind).count() == 0).then(|| div().text_size(theme.font_size_xs).text_color(theme.text_muted).child(tr("studio.world.none")));
    let field = view.world_input.as_ref().map(|input| div().flex_1().min_w_0().child(Input::new(input).small()));
    let add = Button::new(dev_ids::STUDIO_WORLD_ADD).ghost().small().icon(Icon::new(LucideIcon::Plus)).label(tr("studio.world.add")).on_click(send(&view.on_event, StudioEvent::WorldAdd));
    let row = div().flex().items_center().gap(theme.control_gap).children(field).child(add);
    div().flex().flex_col().gap(theme.spacing_sm).child(div().flex().flex_wrap().gap(theme.control_gap).children(chips).children(none)).child(row)
}

fn proposition_row(index: usize, proposition: &Proposition, view: &StudioView) -> Div {
    let theme = &view.theme;
    let (icon, tip) = if proposition.advancing { (LucideIcon::ArrowRight, "studio.world.advancing") } else { (LucideIcon::Minus, "studio.world.held") };
    let toggle = Button::new(dev_ids::item(dev_ids::STUDIO_LENS_TEXT, &format!("proposition-{index}")))
        .ghost()
        .xsmall()
        .selected(proposition.advancing)
        .icon(Icon::new(icon))
        .tooltip(tr(tip))
        .accessibility_label(tr(tip))
        .on_click(send(&view.on_event, StudioEvent::WorldHold(proposition.text.clone())));
    let colour = if proposition.advancing { theme.text_primary } else { theme.text_muted };
    let text = div().flex_1().min_w_0().text_size(theme.font_size_xs).text_color(colour).child(proposition.text.clone());
    div().flex().items_start().gap(theme.control_gap).child(toggle).child(text)
}

fn section(title: &str, body: Div, view: &StudioView) -> Div {
    let theme = &view.theme;
    let title = div().text_size(theme.font_size_xs).font_weight(FontWeight::SEMIBOLD).text_color(theme.text_secondary).child(tr(title));
    div().flex().flex_col().gap(theme.spacing_sm).p(theme.card_padding).rounded(theme.radius_md).bg(theme.bg_card).border(theme.border_width_hairline).border_color(theme.border_subtle).child(title).child(body)
}

pub(super) fn world_tab(view: &StudioView) -> Div {
    let theme = &view.theme;
    let world = text_world(&view.run.output, &view.studio.world);
    let advancing = world.propositions.iter().filter(|proposition| proposition.advancing).count();
    let rows = world.propositions.iter().enumerate().map(|(index, proposition)| proposition_row(index, proposition, view));
    let propositions = div().flex().flex_col().gap(theme.spacing_xs).children(rows);
    let count = div().text_size(theme.font_size_2xs).text_color(theme.text_muted).child(rust_i18n::t!("studio.world.advancing_count", count = advancing, total = world.propositions.len()).to_string());
    div()
        .flex()
        .flex_col()
        .gap(theme.stack_gap)
        .child(tab_heading(StudioTab::World, view))
        .child(section("studio.world.builders", div().flex().flex_col().gap(theme.spacing_sm).child(kind_picker(&world, view)).child(builders(&world, view)), view))
        .child(section("studio.world.propositions", propositions.child(count), view))
}
