//! One row of the chain: a grip, its outline number, its title, its role chip (a menu of
//! roles), its pin (a menu of the post's versions), indent and outdent, and remove.

use crate::ui::components::NamedButton;
use super::chain::drop_target;
use super::menus::{pin_menu, role_menu};
use super::{send, ChainEvent, ChainRow, PublishAction, PublishEvent, RowKind};
use crate::theme::ThemeTokens;
use crate::ui::components::observed;
use crate::ui::dev_ids;
use crate::ui::features::data::tr;
use crate::ui::icons::LucideIcon;
use crate::ui::menus::render_menu;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::menu::DropdownMenu;
use gpui_kit::component::Sizable;
use gpui_kit::*;
use rust_i18n::t;

/// A chain row being dragged.
#[derive(Clone)]
pub struct DraggedEntry {
    pub index: usize,
    pub title: String,
    pub theme: ThemeTokens,
}

impl Render for DraggedEntry {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let theme = &self.theme;
        div().max_w(theme.saved_chip_max_width).px(theme.spacing_sm).py(theme.spacing_xs).rounded(theme.radius_md).bg(theme.bg_elevated).border(theme.border_width_hairline).border_color(theme.accent_brand).text_size(theme.font_size_2xs).text_color(theme.text_primary).truncate().child(self.title.clone())
    }
}

fn icon_button(id: String, icon: LucideIcon, tip: &str, event: ChainEvent, on_event: &PublishAction) -> Button {
    let send = send(on_event, PublishEvent::Chain(event));
    Button::new(SharedString::from(id)).ghost().small().icon(icon.icon()).named(t!(tip).to_string()).on_click(move |_, window, cx| send(window, cx))
}

fn title_of(row: &ChainRow, theme: &ThemeTokens) -> Div {
    let words = match row.kind {
        RowKind::Separator => t!("publish.chain.separator").to_string(),
        _ if row.missing => t!("publish.chain.missing").to_string(),
        _ => row.title.clone(),
    };
    let tone = if row.missing || row.kind == RowKind::Separator { theme.text_muted } else { theme.text_primary };
    let number = row.number.as_ref().map(|n| div().text_color(theme.text_muted).child(n.clone()));
    div().flex_1().min_w_0().flex().items_center().gap(theme.inline_gap).text_size(theme.font_size_sm).text_color(tone).children(number).child(div().truncate().child(words))
}

fn role_chip(row: &ChainRow, on_event: &PublishAction, theme: &ThemeTokens) -> impl IntoElement {
    let spec = role_menu(row, on_event);
    let label = tr(&format!("publish.role.{}", row.role.key()));
    let id = SharedString::from(format!("publish-role-{}", row.index));
    let _ = theme;
    Button::new(id).ghost().xsmall().label(label).dropdown_caret(true).dropdown_menu(move |menu, window, cx| render_menu(menu, &spec, window, cx))
}

fn pin_chip(row: &ChainRow, on_event: &PublishAction) -> Option<impl IntoElement> {
    (row.kind == RowKind::Post && !row.missing).then(|| {
        let spec = pin_menu(row, on_event);
        let (icon, tip) = match row.pinned {
            Some(version) => (LucideIcon::Pin, t!("publish.chain.pinned", version = version.to_string()).to_string()),
            None => (LucideIcon::PinOff, t!("publish.chain.follows").to_string()),
        };
        Button::new(SharedString::from(format!("publish-pin-{}", row.index))).ghost().small().icon(icon.icon()).named(tip).dropdown_menu(move |menu, window, cx| render_menu(menu, &spec, window, cx))
    })
}

/// The row of `row`, a drop target for moves and shelf posts.
pub(super) fn render_row(row: &ChainRow, on_event: &PublishAction, theme: &ThemeTokens) -> impl IntoElement {
    let i = row.index;
    let grip = LucideIcon::GripVertical.icon().size(theme.icon_size_sm).text_color(theme.text_muted);
    let outdent = icon_button(format!("publish-outdent-{i}"), LucideIcon::ArrowLeft, "publish.chain.outdent", ChainEvent::Outdent(i), on_event);
    let indent = icon_button(format!("publish-indent-{i}"), LucideIcon::ArrowRight, "publish.chain.indent", ChainEvent::Indent(i), on_event);
    let remove = icon_button(format!("publish-remove-{i}"), LucideIcon::X, "publish.chain.remove", ChainEvent::Remove(i), on_event);
    let card = div().flex_1().min_w_0().flex().items_center().gap(theme.inline_gap).px(theme.spacing_sm).py(theme.spacing_xs).rounded(theme.radius_md).bg(theme.bg_card).border(theme.border_width_hairline).border_color(theme.border_subtle);
    let card = card.child(grip).child(title_of(row, theme)).child(role_chip(row, on_event, theme)).children(pin_chip(row, on_event)).child(outdent).child(indent).child(remove);
    let body = div().id(dev_ids::item(dev_ids::PUBLISH_CHAIN_ROW, &i.to_string())).w_full().pl(theme.publish_indent * f32::from(row.depth)).flex().child(card);
    let dragged = DraggedEntry { index: i, title: row.title.clone(), theme: theme.clone() };
    observed(drop_target(body.on_drag(dragged, |dragged, _, _, cx| cx.new(|_| dragged.clone())), i, on_event, theme))
}
