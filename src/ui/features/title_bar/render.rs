//! Title bar root layout: brand breadcrumb, drag zone, and action cluster.

use super::sections::{render_action_cluster, render_brand_section, ActionCallbacks};
use super::AppTitleBar;
use gpui_kit::{
    div, AnyElement, App, Div, InteractiveElement, IntoElement, ParentElement, RenderOnce, Styled, Window,
    WindowControlArea,
};
use crate::ui::components::DevId;
use crate::ui::dev_ids;
use crate::ui::features::workspaces::{render_workspace_tabs, WorkspaceHandler, WorkspacePrefs};
use crate::ui::responsive::LayoutClass;
use rust_i18n::t;

impl RenderOnce for AppTitleBar {
    fn render(self, window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let active_net_name = self
            .active_network
            .map(|n| n.name)
            .unwrap_or_else(|| t!("feed.general_timeline").to_string());
        let is_maximized = window.is_maximized();
        let theme = self.theme;
        let middle = render_middle(self.workspaces, LayoutClass::of_window(window, &theme), &theme);
        let callbacks = ActionCallbacks {
            on_toggle_right: self.on_toggle_right_sidebar,
            on_select_lang: self.on_select_lang,
            on_toggle_settings: self.on_toggle_settings,
            appearance: self.appearance,
        };

        div()
            .dev_id(dev_ids::TITLE_BAR)
            .w_full()
            .h(theme.titlebar_height)
            .bg(theme.bg_card)
            .border_b(theme.border_width_hairline)
            .border_color(theme.border)
            .flex()
            .items_center()
            .justify_between()
            .px(theme.spacing_md)
            // 1. Left Section: Sidebar Toggle + Brand & Breadcrumbs
            .child(render_brand_section(self.on_toggle_left_sidebar, self.app_menu.map(|focus| (focus, self.journey)), self.history, active_net_name, &theme))
            // 2. Center: the workspace tabs between two drag zones, so the window moves from either side
            .children(middle)
            .children(self.agents.map(|chips| super::agents_chips::render_agents_chips(chips, &theme))) // P13
            .children(self.mini_timer) // WS4
            .children(self.dev_badge.map(|text| super::dev_badge::render_dev_badge(text, &theme)))
            // 3. Right Section: PanelRight Toggle + Language + Settings + Window Controls
            .child(render_action_cluster(callbacks, self.current_language, is_maximized, &theme))
    }
}

/// Empty title bar space that drags the window; it never shrinks away entirely.
fn drag_zone(theme: &crate::theme::ThemeTokens) -> Div {
    div().flex_1().min_w(theme.titlebar_drag_min_width).h_full().window_control_area(WindowControlArea::Drag)
}

/// The middle of the bar: the workspace tabs between two drag zones (one zone without them).
fn render_middle(workspaces: Option<(WorkspacePrefs, WorkspaceHandler)>, class: LayoutClass, theme: &crate::theme::ThemeTokens) -> Vec<AnyElement> {
    match workspaces {
        Some((prefs, on)) => vec![drag_zone(theme).into_any_element(), render_workspace_tabs(&prefs, class, &on, theme).into_any_element(), drag_zone(theme).into_any_element()],
        None => vec![drag_zone(theme).into_any_element()],
    }
}
