//! The primary places: Timeline, Knowledge Vault, Personas & Agents, Mind Graph and Review, each with
//! its count. Preferences (Appearance) live in the footer instead.

use super::nav_button::{render_nav_button, NavButtonSpec};
use super::SidebarCallbacks;
use crate::state::{AppState, NavigationTab};
use crate::theme::ThemeTokens;
use crate::ui::features::command_palette::CommandId;
use crate::ui::components::observed;
use crate::ui::dev_ids;
use crate::ui::icons::LucideIcon;
use crate::ui::menus::render_menu;
use gpui_kit::component::menu::ContextMenuExt;
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;
use rust_i18n::t;
use std::rc::Rc;

/// One place: its tab, label key, icon and the command that opens it (for the shortcut).
struct Place {
    tab: NavigationTab,
    /// Its developer API id suffix (`nav:<key>`, the tab ids of `nav.go`).
    key: &'static str,
    label_key: &'static str,
    icon: LucideIcon,
    command: CommandId,
}

const PLACES: [Place; 13] = [
    Place { tab: NavigationTab::Timeline, key: "timeline", label_key: "nav.home", icon: LucideIcon::Activity, command: CommandId::GoTimeline },
    Place { tab: NavigationTab::Knowledge, key: "knowledge", label_key: "nav.knowledge", icon: LucideIcon::BookOpen, command: CommandId::GoKnowledge },
    Place { tab: NavigationTab::AgentLab, key: "agents", label_key: "nav.agent_lab", icon: LucideIcon::Users, command: CommandId::GoAgents },
    Place { tab: NavigationTab::MindGraph, key: "mind_graph", label_key: "nav.mind_graph", icon: LucideIcon::Share2, command: CommandId::GoMindGraph },
    Place { tab: NavigationTab::Review, key: "review", label_key: "nav.review", icon: LucideIcon::GraduationCap, command: CommandId::GoReview },
    Place { tab: NavigationTab::Insights, key: "insights", label_key: "nav.insights", icon: LucideIcon::ChartColumn, command: CommandId::GoInsights },
    Place { tab: NavigationTab::Journal, key: "journal", label_key: "nav.journal", icon: LucideIcon::NotebookPen, command: CommandId::GoJournal },
    Place { tab: NavigationTab::Journey, key: "journey", label_key: "nav.journey", icon: LucideIcon::Compass, command: CommandId::GoJourney }, // WS4
    Place { tab: NavigationTab::Arena, key: "arena", label_key: "nav.arena", icon: LucideIcon::Swords, command: CommandId::GoArena },
    Place { tab: NavigationTab::Tasks, key: "tasks", label_key: "nav.tasks", icon: LucideIcon::ListChecks, command: CommandId::GoTasks }, // D9
    Place { tab: NavigationTab::Rules, key: "rules", label_key: "nav.rules", icon: LucideIcon::Zap, command: CommandId::GoRules }, // if-then posts
    Place { tab: NavigationTab::Publications, key: "publications", label_key: "nav.publications", icon: LucideIcon::Library, command: CommandId::GoPublications }, // publications
    Place { tab: NavigationTab::Search, key: "search", label_key: "nav.search", icon: LucideIcon::Search, command: CommandId::GoSearch }, // Q4
];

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

/// `review_due`: cards waiting on the Review page (sb C1).
pub(super) fn render_nav_list(state: &AppState, review_due: Option<usize>, is_rail: bool, callbacks: &SidebarCallbacks, theme: &ThemeTokens) -> Div {
    let journey = state.preferences().journey.enabled; // WS4: hidden while off
    let buttons = PLACES.iter().filter(|place| journey || place.tab != NavigationTab::Journey).map(|place| {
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
