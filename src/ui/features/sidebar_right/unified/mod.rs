//! Unified Right Sidebar combining Mind & Cadence and Vault & Telemetry
//! into a modular, segmented panel to maximize center feed breathing room.

mod panes;
mod tabs;

use crate::ui::components::DevId;
use crate::ui::dev_ids;
use std::rc::Rc;

use super::dot_graph::OpenGraphCallback;
use super::heatmap::HeatmapParams;
use super::trending::trending_elements;
use crate::domain::Post;
use crate::state::graph::GraphScene;
use crate::state::AppState;
use crate::theme::ThemeTokens;
use gpui_kit::component::input::InputState;
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;
use panes::{render_mind_cadence_pane, render_vault_telemetry_pane, MindPaneParams};

const UNIFIED_SIDEBAR_ID: &str = dev_ids::RIGHT_SIDEBAR_SCROLL;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RightSidebarTab {
    MindCadence,
    VaultTelemetry,
}

/// Callback fired when a segmented tab is selected.
pub(crate) type SelectTabCallback = Box<dyn Fn(RightSidebarTab, &mut Window, &mut App) + 'static>;

#[allow(clippy::type_complexity)]
pub struct UnifiedRightSidebarParams<'a> {
    pub active_tab: RightSidebarTab,
    pub on_select_tab: Box<dyn Fn(RightSidebarTab, &mut Window, &mut App) + 'static>,
    pub state: &'a AppState,
    pub posts: &'a [Post],
    /// The cadence card: its days, the day the feed is filtered to, its view.
    pub cadence: HeatmapParams<'a>,
    /// WS4: the Journey card, while the Journey is on.
    pub journey: Option<crate::ui::features::journey::widget::JourneyWidget>,
    /// Cached graph scene shared with the full Mind Graph view.
    pub graph: Rc<GraphScene>,
    pub on_open_graph: OpenGraphCallback,
    /// Opens a spark's post in the stream and the inspector.
    pub on_open_spark: super::spark_feed::OpenSparkCallback,
    pub search_input: &'a Entity<InputState>,
    pub on_click_topic: Box<dyn Fn(&str, &mut Window, &mut App) + 'static>,
    /// Imports a text file into the active network's vault.
    pub on_import_document: Box<dyn Fn(&mut Window, &mut App) + 'static>,
    pub theme: &'a ThemeTokens,
}

pub fn render_unified_right_sidebar(params: UnifiedRightSidebarParams<'_>) -> impl IntoElement {
    let theme = params.theme;
    let active_tab = params.active_tab;
    let trending = trending_elements(params.state, Rc::new(params.on_click_topic), theme);
    let mind = MindPaneParams {
        state: params.state,
        posts: params.posts,
        cadence: params.cadence,
        journey: params.journey,
        graph: params.graph,
        on_open_graph: params.on_open_graph,
        on_open_spark: params.on_open_spark,
    };

    div()
        .dev_id(UNIFIED_SIDEBAR_ID)
        .w_full()
        .h_full()
        .overflow_hidden()
        .bg(theme.bg_sidebar)
        .border_l(theme.border_width_hairline)
        .border_color(theme.border)
        .flex()
        .flex_col()
        .gap(theme.stack_gap)
        .child(tabs::render_tab_switcher(active_tab, Rc::new(params.on_select_tab), theme))
        .when(active_tab == RightSidebarTab::MindCadence, |this| {
            this.child(render_mind_cadence_pane(mind, theme))
        })
        .when(active_tab == RightSidebarTab::VaultTelemetry, |this| {
            let extras = (trending, params.on_import_document);
            this.child(render_vault_telemetry_pane(params.state, params.search_input, extras, theme))
        })
}
