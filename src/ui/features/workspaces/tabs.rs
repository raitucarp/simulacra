//! The row of workspace tabs in the title bar: a few tabs inline (the active one always among
//! them), a chevron opening the rest, and "+". The row sits between two drag zones, so the
//! window still moves from either side of it.

use super::icons::workspace_icon;
use super::menu::tab_menu_spec;
use super::model::Workspace;
use super::overflow::overflow_menu_spec;
use super::prefs::WorkspacePrefs;
use super::{display_name, WorkspaceAction, WorkspaceHandler};
use crate::theme::ThemeTokens;
use crate::ui::components::DevId;
use crate::ui::dev_ids;
use crate::ui::icons::LucideIcon;
use crate::ui::keymap::{RunCommand, SHELL_KEY_CONTEXT};
use crate::ui::menus::render_menu;
use crate::ui::motion::{MotionExt, Speed};
use crate::ui::responsive::LayoutClass;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::menu::{ContextMenuExt, DropdownMenu};
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::Icon;
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;
use rust_i18n::t;

/// How many tabs show inline in a window of each layout class.
pub const fn inline_capacity(class: LayoutClass) -> usize {
    match class {
        LayoutClass::Wide => 6,
        LayoutClass::Medium => 3,
        LayoutClass::Compact => 1,
    }
}

/// The ids shown inline: the first `capacity` shown workspaces, the active one swapped in
/// for the last of them when it would not be.
pub fn inline_ids(prefs: &WorkspacePrefs, capacity: usize) -> Vec<String> {
    let mut ids: Vec<String> = prefs.visible().take(capacity.max(1)).map(|ws| ws.id.clone()).collect();
    if !ids.contains(&prefs.active) {
        ids.pop();
        ids.push(prefs.active.clone());
    }
    ids
}

/// The underline of the active tab, fading in when the tab becomes active.
fn underline(id: &str, theme: &ThemeTokens) -> impl IntoElement {
    let bar = div().absolute().bottom_0().left(theme.spacing_sm).right(theme.spacing_sm).h(theme.focus_ring_width).rounded(theme.radius_full).bg(theme.accent_brand);
    bar.fade_in(SharedString::from(format!("workspace-underline-{id}")), Speed::Base)
}

/// One tab: icon and name, accented while active; click switches, right-click customizes.
fn render_tab(ws: &Workspace, is_active: bool, can_hide: bool, on: &WorkspaceHandler, theme: &ThemeTokens) -> impl IntoElement {
    let (label, menu, hover_bg) = (display_name(ws), tab_menu_spec(ws, can_hide, on), theme.hover_bg);
    let (switch, id) = (on.clone(), ws.id.clone());
    let command = ws.is_builtin().then(|| ws.kind.command());
    let tip = label.clone();
    div()
        .dev_id(dev_ids::item(dev_ids::WORKSPACE_TAB, &ws.id))
        .relative()
        .flex_none()
        .flex()
        .items_center()
        .gap(theme.inline_gap)
        .px(theme.spacing_sm)
        .py(theme.spacing_2xs)
        .rounded(theme.radius_md)
        .text_size(theme.font_size_label)
        .cursor_pointer()
        .when(is_active, |tab| tab.bg(theme.accent_brand_subtle).text_color(theme.accent_brand_text).font_weight(FontWeight::MEDIUM))
        .when(!is_active, |tab| tab.text_color(theme.text_secondary).hover(move |style| style.bg(hover_bg)))
        .child(Icon::new(workspace_icon(ws)).size(theme.icon_size_sm))
        .child(label)
        .children(is_active.then(|| underline(&ws.id, theme)))
        .on_click(move |_, window, cx| switch(WorkspaceAction::Switch(id.clone()), window, cx))
        .tooltip(move |window, cx| {
            let tooltip = Tooltip::new(tip.clone());
            match command {
                Some(command) => tooltip.action(&RunCommand(command), Some(SHELL_KEY_CONTEXT)),
                None => tooltip,
            }
            .build(window, cx)
        })
        .context_menu(move |popup, window, cx| render_menu(popup, &menu, window, cx))
}

/// The tab row for a window of layout class `class`.
pub fn render_workspace_tabs(prefs: &WorkspacePrefs, class: LayoutClass, on: &WorkspaceHandler, theme: &ThemeTokens) -> impl IntoElement {
    let inline = inline_ids(prefs, inline_capacity(class));
    let can_hide = prefs.visible().count() > 1;
    let tabs = inline.iter().filter_map(|id| prefs.get(id)).map(|ws| render_tab(ws, ws.id == prefs.active, can_hide, on, theme).into_any_element()).collect::<Vec<_>>();
    let overflow = overflow_menu_spec(prefs, &inline, on);
    let add = on.clone();
    div()
        .dev_id(dev_ids::WORKSPACE_TABS)
        .flex_none()
        .flex()
        .items_center()
        .gap(theme.spacing_2xs)
        .children(tabs)
        .child(
            Button::new(dev_ids::WORKSPACE_OVERFLOW)
                .ghost()
                .compact()
                .icon(Icon::new(LucideIcon::ChevronDown))
                .tooltip(t!("workspaces.overflow").to_string())
                .dropdown_menu_with_anchor(Anchor::TopRight, move |menu, window, cx| render_menu(menu, &overflow, window, cx)),
        )
        .child(
            Button::new(dev_ids::WORKSPACE_ADD)
                .ghost()
                .compact()
                .icon(Icon::new(LucideIcon::Plus))
                .tooltip(t!("workspaces.add").to_string())
                .on_click(move |_, window, cx| add(WorkspaceAction::Add, window, cx)),
        )
}
