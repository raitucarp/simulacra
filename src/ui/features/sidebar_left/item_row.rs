//! One row of the Pinned, Recent, Sources and Members sections: an icon or avatar, a label,
//! an optional detail and a pin toggle that appears on hover (always shown once pinned).

use super::prefs::NavRef;
use super::tooltip::with_tooltip;
use super::SidebarCallbacks;
use crate::domain::Profile;
use crate::theme::ThemeTokens;
use crate::ui::components::keyboard_stop::focus_ring_shadow;
use crate::ui::components::{focus_tip, observed, profile_avatar, truncated, KeyboardStop};
use crate::ui::icons::LucideIcon;
use crate::ui::menus::{render_menu, MenuItem, MenuSpec, MenuText};
use gpui_kit::component::menu::ContextMenuExt;
use gpui_kit::component::Icon;
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;
use rust_i18n::t;
use std::rc::Rc;

/// Hover group shared by a row and its pin toggle.
const ROW_GROUP: &str = "sidebar-item-row";
/// Suffix of the pin toggle's element id.
const PIN_ID_SUFFIX: &str = "-pin";
/// Opacity of an unpinned row's pin toggle until the row is hovered or the toggle focused (it
/// stays in the Tab order, unlike an invisible element).
const PIN_HIDDEN_OPACITY: f32 = 0.0;
const PIN_SHOWN_OPACITY: f32 = 1.0;

/// What a row starts with.
pub(super) enum Leading {
    Icon(LucideIcon),
    Avatar(Box<Profile>),
}

/// The content of one row.
pub(super) struct ItemRow {
    pub id: SharedString,
    pub reference: NavRef,
    pub label: String,
    pub detail: Option<String>,
    pub leading: Leading,
    pub is_pinned: bool,
}

fn render_leading(leading: &Leading, scope: &str, theme: &ThemeTokens) -> Div {
    match leading {
        Leading::Icon(icon) => div().w(theme.nav_icon_slot_width).flex().flex_none().justify_center().text_color(theme.text_muted).child(Icon::new(*icon).size(theme.icon_size_xs)),
        Leading::Avatar(profile) => div().flex_none().child(profile_avatar(scope, profile, theme.avatar_size_sm, theme)),
    }
}

/// M1: the row's right-click menu: open it, pin or unpin it.
fn row_menu(row: &ItemRow, callbacks: &SidebarCallbacks) -> MenuSpec {
    let (on_open, on_pin, open_ref, pin_ref) = (callbacks.on_open.clone(), callbacks.on_toggle_pin.clone(), row.reference.clone(), row.reference.clone());
    let (icon, key) = if row.is_pinned { (LucideIcon::PinOff, "sidebar.unpin") } else { (LucideIcon::Pin, "sidebar.pin") };
    let open = MenuItem::new("sidebar.item.open", MenuText::key("data.saved.open")).icon(LucideIcon::ExternalLink).on_click(move |window, cx| on_open(open_ref.clone(), window, cx));
    let pin = MenuItem::new("sidebar.item.pin", MenuText::key(key)).icon(icon).on_click(move |window, cx| on_pin(pin_ref.clone(), window, cx));
    MenuSpec::of([open, pin])
}

pub(super) fn render_item_row(row: ItemRow, callbacks: &SidebarCallbacks, theme: &ThemeTokens) -> AnyElement {
    let menu = row_menu(&row, callbacks);
    observed(render_row_body(row, callbacks, theme)).context_menu(move |popup, window, cx| render_menu(popup, &menu, window, cx)).into_any_element()
}

fn render_row_body(row: ItemRow, callbacks: &SidebarCallbacks, theme: &ThemeTokens) -> Stateful<Div> {
    let hover_bg = theme.hover_bg;
    let (on_open, open_ref) = (callbacks.on_open.clone(), row.reference.clone());
    let detail = row.detail.clone().map(|text| {
        div().flex_none().font_family(theme.font_family_mono.clone()).text_size(theme.font_size_2xs).text_color(theme.text_muted).child(text)
    });
    div()
        .id(row.id.clone())
        .group(ROW_GROUP)
        .w_full()
        .h(theme.nav_row_height)
        .px(theme.spacing_sm)
        .flex()
        .flex_none()
        .items_center()
        .gap(theme.inline_gap)
        .rounded(theme.radius_md)
        .cursor_pointer()
        .hover(move |style| style.bg(hover_bg))
        .pressable(theme, row.label.clone(), Rc::new(move |window, cx| on_open(open_ref.clone(), window, cx)))
        .child(render_leading(&row.leading, &row.id, theme))
        .child(truncated(SharedString::from(format!("{}-label", row.id)), row.label.clone()).flex_1().text_size(theme.font_size_label).text_color(theme.text_secondary))
        .children(detail)
        .child(render_pin_toggle(&row, callbacks, theme))
}

/// The pin toggle: shown on a pinned row, else while the row is hovered or the toggle has
/// keyboard focus (U-24), 24 px, named and tooltipped on hover and focus.
fn render_pin_toggle(row: &ItemRow, callbacks: &SidebarCallbacks, theme: &ThemeTokens) -> impl IntoElement {
    let (on_toggle, reference) = (callbacks.on_toggle_pin.clone(), row.reference.clone());
    let (icon, label_key) = if row.is_pinned { (LucideIcon::PinOff, "sidebar.unpin") } else { (LucideIcon::Pin, "sidebar.pin") };
    let (accent, label, id) = (theme.accent_brand, t!(label_key).to_string(), SharedString::from(format!("{}{PIN_ID_SUFFIX}", row.id)));
    let ring = focus_ring_shadow(theme);
    let toggle = div()
        .id(id.clone())
        .flex_none()
        .min_w(theme.hit_target_min)
        .min_h(theme.hit_target_min)
        .flex()
        .items_center()
        .justify_center()
        .rounded(theme.radius_sm)
        .text_color(theme.text_muted)
        .hover(move |style| style.text_color(accent))
        .pressable(theme, label.clone(), Rc::new(move |window, cx| on_toggle(reference.clone(), window, cx)))
        .when(!row.is_pinned, |toggle| {
            toggle.opacity(PIN_HIDDEN_OPACITY).group_hover(ROW_GROUP, |style| style.opacity(PIN_SHOWN_OPACITY)).focus_visible(move |style| style.opacity(PIN_SHOWN_OPACITY).shadow(ring))
        })
        .child(Icon::new(icon).size(theme.icon_size_xs));
    let tip = label.clone();
    // the developer API finds it as `<row>-pin`
    focus_tip(id, label, move |handle| observed(with_tooltip(toggle.track_focus(handle), tip, None)).into_any_element())
}
