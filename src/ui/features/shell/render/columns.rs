//! The three resizable columns: left navigation, center content, right intelligence panel.
//! While the Agent Forge is open, or in the compact layout class (where the right panel is a
//! drawer), the right column is dropped; the forge and the medium class use their own layout
//! ids so each arrangement keeps its own column sizes, per workspace. Sizes persist per layout id (see
//! `persisted_split`).

use super::super::consts::{
    LAYOUT_ID_COLLAPSED, LAYOUT_ID_EXPANDED, LAYOUT_ID_FORGE_COLLAPSED, LAYOUT_ID_FORGE_EXPANDED,
    LAYOUT_ID_MEDIUM_COLLAPSED, LAYOUT_ID_MEDIUM_EXPANDED,
};
use super::super::panels::ShellSection;
use super::super::view::AppView;
use crate::ui::components::{persisted_h_resizable, DevId, SplitPane};
use crate::ui::dev_ids;
use crate::ui::responsive::LayoutClass;
use gpui_kit::*;

/// Layout id of the columns for (forge open, medium class, left sidebar collapsed).
fn layout_id(forge: bool, medium: bool, collapsed: bool) -> &'static str {
    match (forge, medium, collapsed) {
        (true, _, true) => LAYOUT_ID_FORGE_COLLAPSED,
        (true, _, false) => LAYOUT_ID_FORGE_EXPANDED,
        (false, true, true) => LAYOUT_ID_MEDIUM_COLLAPSED,
        (false, true, false) => LAYOUT_ID_MEDIUM_EXPANDED,
        (false, false, true) => LAYOUT_ID_COLLAPSED,
        (false, false, false) => LAYOUT_ID_EXPANDED,
    }
}

impl AppView {
    /// A cached column, registered under its stable id (WS1).
    fn region(&self, id: &'static str, section: ShellSection) -> impl IntoElement {
        div().dev_id(id).size_full().child(self.panels.cached(section))
    }

    /// Layout id, width and resize range of the left sidebar.
    fn left_column(&self, class: LayoutClass) -> (&'static str, Pixels, Pixels, Pixels) {
        let collapsed = self.is_left_rail();
        let id = layout_id(self.forge.is_some(), class == LayoutClass::Medium, collapsed);
        let t = &self.theme;
        if collapsed {
            (id, t.left_sidebar_collapsed_width, t.left_sidebar_collapsed_min, t.left_sidebar_collapsed_max)
        } else {
            (id, t.left_sidebar_expanded_width, t.left_sidebar_expanded_min, t.left_sidebar_expanded_max)
        }
    }

    /// Resizable layout of the left sidebar, the center panel and (without the forge, outside
    /// the compact class) the right sidebar.
    pub(super) fn render_columns(&self, class: LayoutClass, window_width: Pixels) -> impl IntoElement {
        let (layout_id, width, min, max) = self.left_column(class);
        let t = &self.theme;
        let columns = persisted_h_resizable(self.active_layout_id(layout_id), t) // each workspace keeps its widths
            // Panel 1: Left Navigation Sidebar
            .pane(SplitPane::sized(width, min..max).child(self.region(dev_ids::LEFT_SIDEBAR, ShellSection::LeftSidebar)))
            // Panel 2: Center: feed, roster, Mind Graph or the Agent Forge
            .pane(SplitPane::flex(t.split_flex_min).child(self.region(dev_ids::CENTER, ShellSection::Center)));
        if self.forge.is_some() || class.is_compact() {
            return columns;
        }
        // Panel 3: Unified Intelligence & Telemetry Sidebar
        let (right, right_min, right_max) = class.right_sidebar_size(t);
        columns.pane(
            SplitPane::sized(right, right_min..right_max)
                .visible(self.is_right_panel_shown(window_width))
                .child(self.region(dev_ids::RIGHT_SIDEBAR, ShellSection::RightSidebar)),
        )
    }
}
