//! A link's chip, halfway along it: its sign (+ or −) or its relation in words, opening the
//! link's menu: Flip the sign (signed links), Relation ▸ the canvas connection types and Your
//! own words… (labelled links), then Remove the link.

use super::board::BoardView;
use super::map::MapEvent;
use super::map_geometry::{chip_spot, Pt};
use super::FrameEvent;
use crate::domain::canvas::LinkKind;
use crate::domain::frames::PieceLink;
use crate::theme::ThemeTokens;
use crate::ui::dev_ids;
use crate::ui::features::data::{tr, DataAction, DataEvent};
use crate::ui::icons::LucideIcon;
use crate::ui::menus::{render_menu, MenuItem, MenuSection, MenuSpec, MenuText, Submenu};
use gpui_kit::component::button::Button;
use gpui_kit::component::menu::DropdownMenu;
use gpui_kit::component::Sizable;
use gpui_kit::*;

/// Menu ids of a link's menu.
pub const MENU_FLIP: &str = "frame.link.flip";
pub const MENU_RELATION: &str = "frame.link.relation";
pub const MENU_RELATION_PREFIX: &str = "frame.link.relation.";
pub const MENU_NAME: &str = "frame.link.name";
pub const MENU_REMOVE: &str = "frame.link.remove";

/// The relations offered: every canvas connection type but the user's own words.
pub fn relations() -> impl Iterator<Item = LinkKind> {
    LinkKind::ALL.iter().copied().filter(|kind| *kind != LinkKind::Custom)
}

/// The words of a link's chip: its sign, its own words, or its relation's name.
pub fn chip_words(edge: &PieceLink) -> String {
    match (edge.sign, edge.kind) {
        (Some(sign), _) => sign.mark().to_string(),
        (None, Some(LinkKind::Custom)) if !edge.label.is_empty() => edge.label.clone(),
        (None, Some(kind)) => tr(&format!("canvas.link.kind.{}", kind.key())),
        (None, None) => tr("canvas.link.custom_default"),
    }
}

fn item(id: impl Into<SharedString>, label: MenuText, icon: LucideIcon, event: MapEvent, on_event: &DataAction) -> MenuItem {
    let on_event = on_event.clone();
    MenuItem::new(id, label).icon(icon).on_click(move |window, cx| on_event(DataEvent::Frame(FrameEvent::Map(event.clone())), window, cx))
}

/// The menu of `edge`.
pub fn link_menu(edge: &PieceLink, on_event: &DataAction) -> MenuSpec {
    let flip = edge.sign.map(|_| item(MENU_FLIP, MenuText::key("frames.map.flip"), LucideIcon::Repeat, MapEvent::Flip(edge.id), on_event));
    let relations = (edge.sign.is_none()).then(|| {
        let items: Vec<MenuItem> = relations().map(|kind| item(format!("{MENU_RELATION_PREFIX}{}", kind.key()), MenuText::key(format!("canvas.link.kind.{}", kind.key())), LucideIcon::ArrowRight, MapEvent::Relation(edge.id, kind), on_event)).collect();
        Submenu::new(MENU_RELATION, MenuText::key("frames.map.relation"), MenuSpec::of(items)).icon(LucideIcon::Waypoints)
    });
    let name = edge.sign.is_none().then(|| item(MENU_NAME, MenuText::key("frames.map.own_words"), LucideIcon::Pencil, MapEvent::Name(edge.id), on_event));
    let remove = item(MENU_REMOVE, MenuText::key("frames.map.remove"), LucideIcon::Minus, MapEvent::Remove(edge.id), on_event);
    MenuSpec::new().section(MenuSection::new().entry_opt(flip).entry_opt(relations).entry_opt(name)).section(MenuSection::new().entry(remove))
}

/// The chip of `edge` drawn along `path` (nothing for a link too short to draw).
pub fn chip(edge: &PieceLink, path: &[Pt], board: &BoardView<'_>, theme: &ThemeTokens) -> AnyElement {
    let Some((x, y)) = chip_spot(path) else { return div().into_any_element() };
    let (menu_edge, on_event) = (edge.clone(), board.on_event.clone());
    let button = Button::new(dev_ids::item(dev_ids::FRAME_MAP_CHIP, &edge.id.to_string()))
        .outline()
        .xsmall()
        .label(chip_words(edge))
        .tooltip(tr("frames.map.chip"))
        .dropdown_menu(move |menu, window, cx| render_menu(menu, &link_menu(&menu_edge, &on_event), window, cx));
    let colour = super::map_paint::link_colour(edge, theme);
    let holder = div().max_w(theme.frame_chip_max_width).overflow_hidden().rounded(theme.radius_full).bg(theme.bg_card).text_color(colour).child(button);
    // Centred on the spot: shifted back by half its largest size, then centred inside it.
    let half = theme.frame_chip_max_width.as_f32() / 2.0;
    let box_ = div().absolute().left(px(x - half)).top(px(y - theme.frame_node_height.as_f32() / 4.0)).w(theme.frame_chip_max_width).flex().justify_center();
    box_.child(holder).into_any_element()
}
