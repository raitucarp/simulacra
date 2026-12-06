//! The primary places of the active workspace (the registry of `features::workspaces`), each
//! with its count. Preferences (Appearance) live in the footer instead.

use super::nav_button::{render_nav_button, NavButtonSpec};
use super::state::SidebarState;
use super::SidebarCallbacks;
use crate::state::{AppState, NavigationTab};
use crate::theme::ThemeTokens;
use crate::ui::components::observed;
use crate::ui::dev_ids;
use crate::ui::features::workspaces::{place_by_key, Place, PLACES};
use crate::ui::menus::render_menu;
use gpui_kit::component::menu::ContextMenuExt;
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;
use rust_i18n::t;
use std::rc::Rc;

/// Whether `place` is the active screen (the Persona Lab counts as Personas & Agents).
fn is_active(place: &Place, active: NavigationTab) -> bool {
    place.tab == active || (place.tab == NavigationTab::AgentLab && active == NavigationTab::PersonaLab)
}

fn count_of(tab: NavigationTab, state: &AppState, review_due: Option<usize>) -> Option<usize> {
    match tab {
        NavigationTab::Review => review_due,
        NavigationTab::Timeline => Some(state.current_network_post_count()),
        NavigationTab::Knowledge => Some(state.current_documents().count()),
        NavigationTab::AgentLab => Some(state.current_network_agents().len() + state.current_network_personas().len()),
        _ => None,
    }
}

/// The places `sidebar` lists: the active workspace's, else every one.
fn shown_places(sidebar: &SidebarState) -> Vec<&'static Place> {
    match &sidebar.workspace_places {
        Some(keys) => keys.iter().filter_map(|key| place_by_key(key)).collect(),
        None => PLACES.iter().collect(),
    }
}

/// `review_due`: cards waiting on the Review page (sb C1).
pub(super) fn render_nav_list(state: &AppState, sidebar: &SidebarState, review_due: Option<usize>, is_rail: bool, callbacks: &SidebarCallbacks, theme: &ThemeTokens) -> Div {
    let journey = state.preferences().journey.enabled; // WS4: hidden while off
    let buttons = shown_places(sidebar).into_iter().filter(|place| journey || place.tab != NavigationTab::Journey).map(|place| {
        let spec = NavButtonSpec {
            id: dev_ids::item(dev_ids::NAV, place.key),
            label: t!(place.label_key).to_string(),
            icon: place.icon,
            is_active: is_active(place, state.active_tab),
            count: count_of(place.tab, state, review_due),
            command: Some(place.command),
        };
        let (nav, tab) = (callbacks.on_select_nav.clone(), place.tab);
        let menu = super::nav_menu::nav_menu_spec(place.command, callbacks); // M1: open it, and its jump list
        observed(render_nav_button(spec, is_rail, theme, Rc::new(move |window, cx| nav(tab, window, cx)))).context_menu(move |popup, window, cx| render_menu(popup, &menu, window, cx))
    });
    div().flex().flex_col().gap(theme.spacing_2xs).when(is_rail, |list| list.items_center()).children(buttons)
}
