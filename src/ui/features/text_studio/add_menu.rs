//! "Add modifier": a dropdown of the operator families, each a short submenu of its operators
//! (an AI one says so beside its name).

use super::{family_icon, op_icon, tr, StudioEvent, StudioView};
use crate::domain::text_ops::{by_family, Family, TextOp};
use crate::ui::dev_ids;
use crate::ui::features::data::{DataAction, DataEvent};
use crate::ui::icons::LucideIcon;
use crate::ui::menus::{render_menu, MenuItem, MenuSpec, MenuText, Submenu};
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::menu::DropdownMenu;
use gpui_kit::component::{Icon, Sizable};
use gpui_kit::IntoElement;
use std::rc::Rc;

fn op_item(op: &'static dyn TextOp, on_event: &DataAction) -> MenuItem {
    let on_event = on_event.clone();
    let event = DataEvent::TextStudio(StudioEvent::Add(op.key(), Vec::new()));
    let item = MenuItem::new(format!("studio.add.op.{}", op.key()), MenuText::key(format!("studio.op.{}.name", op.key())))
        .icon(op_icon(op.icon()))
        .on_click(move |window, cx| on_event(event.clone(), window, cx));
    if op.is_ai() { item.detail(MenuText::key("studio.ai")) } else { item }
}

fn family_submenu(family: Family, on_event: &DataAction) -> Submenu {
    let spec = MenuSpec::of(by_family(family).map(|op| op_item(op, on_event)));
    Submenu::new(format!("studio.add.{}", family.key()), MenuText::key(format!("studio.family.{}", family.key())), spec).icon(family_icon(family))
}

/// The menu: one submenu per family.
pub(super) fn add_menu(on_event: &DataAction) -> MenuSpec {
    MenuSpec::of(Family::ALL.iter().map(|family| family_submenu(*family, on_event)))
}

/// The button opening it.
pub(super) fn add_button(view: &StudioView) -> impl IntoElement {
    let menu = Rc::new(add_menu(&view.on_event));
    Button::new(dev_ids::STUDIO_ADD).outline().small().icon(Icon::new(LucideIcon::Plus)).label(tr("studio.add")).dropdown_caret(true).dropdown_menu(move |popup, window, cx| render_menu(popup, &menu, window, cx))
}
