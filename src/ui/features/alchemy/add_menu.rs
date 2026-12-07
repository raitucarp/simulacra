//! The Add menu, nested Family ▸ Shelf ▸ Node (Transmute: ▸ Text studio family ▸ operator), every
//! entry with its icon, under a search field that lists matching nodes instead; and a node's
//! own menu (mute, bypass, duplicate, group, delete).

use super::icons::{family_icon, node_icon, shelf_icon};
use super::labels::{family_name, node_name, shelf_name};
use super::panel::AlchemyPanel;
use crate::domain::alchemy::transmute::operators;
use crate::domain::alchemy::{Family, NodeKind};
use crate::domain::text_ops::Family as TextFamily;
use crate::ui::icons::LucideIcon;
use crate::ui::menus::{MenuItem, MenuSection, MenuSpec, MenuText, Submenu};
use gpui_kit::*;

/// Most matches the search lists.
pub const MAX_MATCHES: usize = 10;

/// What an Add entry makes: a node kind, or a Transmute node for an operator key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Addable {
    Kind(NodeKind),
    Operator(&'static str),
}

type Pick = std::rc::Rc<dyn Fn(Addable, &mut Window, &mut App)>;

fn node_item(kind: NodeKind, pick: &Pick) -> MenuItem {
    let pick = pick.clone();
    MenuItem::new(format!("alchemy.add.node.{}", kind.key()), MenuText::plain(node_name(kind))).icon(node_icon(kind)).on_click(move |window, cx| pick(Addable::Kind(kind), window, cx))
}

fn operator_item(key: &'static str, pick: &Pick) -> MenuItem {
    let pick = pick.clone();
    let name = super::labels::tr(&format!("studio.op.{key}.name"));
    MenuItem::new(format!("alchemy.add.op.{key}"), MenuText::plain(name)).icon(crate::ui::features::text_studio::op_icon(key)).on_click(move |window, cx| pick(Addable::Operator(key), window, cx))
}

/// The Transmute family: one submenu per Text studio family, or a disabled line while no
/// operator is registered.
fn transmute_spec(pick: &Pick) -> MenuSpec {
    let mut groups: Vec<TextFamily> = Vec::new();
    for op in operators() {
        if !groups.contains(&op.family()) {
            groups.push(op.family());
        }
    }
    if groups.is_empty() {
        let empty = MenuItem::new("alchemy.add.no_operators", MenuText::key("alchemy.add.no_operators")).icon(LucideIcon::FlaskRound).disabled_because(MenuText::key("alchemy.add.no_operators_reason"));
        return MenuSpec::new().section(MenuSection::new().entry(empty));
    }
    let submenus = groups.into_iter().map(|group| {
        let items = operators().iter().filter(|op| op.family() == group).map(|op| operator_item(op.key(), pick));
        Submenu::new(format!("alchemy.add.ops.{}", group.key()), MenuText::key(format!("studio.family.{}", group.key())), MenuSpec::of(items)).icon(crate::ui::features::text_studio::family_icon(group))
    });
    MenuSpec::new().section(MenuSection::new().entries(submenus))
}

fn family_spec(family: Family, pick: &Pick) -> MenuSpec {
    if family == Family::Transmute {
        return transmute_spec(pick);
    }
    let shelves = family.shelves().iter().map(|shelf| {
        let items = NodeKind::on_shelf(family, *shelf).map(|kind| node_item(kind, pick));
        Submenu::new(format!("alchemy.add.{}.{}", family.key(), shelf.key()), MenuText::plain(shelf_name(*shelf)), MenuSpec::of(items)).icon(shelf_icon(*shelf))
    });
    MenuSpec::new().section(MenuSection::new().entries(shelves))
}

/// The whole Add menu; `pick` runs with what was picked.
pub fn add_spec(pick: Pick) -> MenuSpec {
    let families = Family::ALL.iter().map(|family| Submenu::new(format!("alchemy.add.{}", family.key()), MenuText::plain(family_name(*family)), family_spec(*family, &pick)).icon(family_icon(*family)));
    MenuSpec::new().section(MenuSection::new().entries(families))
}

/// The node kinds and operators whose name holds `query` (case ignored), at most [`MAX_MATCHES`].
pub fn matches(query: &str) -> Vec<Addable> {
    let query = query.trim().to_lowercase();
    if query.is_empty() {
        return Vec::new();
    }
    let kinds = NodeKind::ALL.iter().filter(|kind| **kind != NodeKind::Transmute).filter(|kind| node_name(**kind).to_lowercase().contains(&query)).map(|kind| Addable::Kind(*kind));
    let ops = operators().iter().filter(|op| super::labels::tr(&format!("studio.op.{}.name", op.key())).to_lowercase().contains(&query)).map(|op| Addable::Operator(op.key()));
    kinds.chain(ops).take(MAX_MATCHES).collect()
}

/// A node's menu, for the selection.
pub fn node_spec(panel: WeakEntity<AlchemyPanel>) -> MenuSpec {
    let item = |id: &'static str, icon: LucideIcon, run: fn(&mut AlchemyPanel, &mut Context<AlchemyPanel>)| {
        let panel = panel.clone();
        MenuItem::new(id, MenuText::key(id)).icon(icon).on_click(move |_, cx| {
            let _ = panel.update(cx, |this, cx| {
                this.menu.close();
                run(this, cx)
            });
        })
    };
    let change = MenuSection::new()
        .entry(item("alchemy.node_menu.mute", LucideIcon::EyeOff, |this, cx| this.toggle_selected(false, cx)))
        .entry(item("alchemy.node_menu.bypass", LucideIcon::Spline, |this, cx| this.toggle_selected(true, cx)))
        .entry(item("alchemy.node_menu.duplicate", LucideIcon::Copy, AlchemyPanel::duplicate_selected))
        .entry(item("alchemy.node_menu.group", LucideIcon::Boxes, AlchemyPanel::group_selected));
    let delete = MenuSection::new().entry(item("alchemy.node_menu.delete", LucideIcon::Trash, AlchemyPanel::delete_selected).destructive());
    MenuSpec::new().section(change).section(delete)
}
