//! The place registry: every primary place of the navigation and the workspace it belongs to.
//!
//! **Adding a place** is one line in [`PLACES`]: its tab, key, label, icon, the command that
//! opens it and its home workspace, e.g.
//! `place(NavigationTab::Canvas, "canvas", "nav.canvas", I::Frame, C::GoCanvas, K::Map),`.
//! The sidebar lists it under that workspace, the Places ▸ menu offers it everywhere, and a
//! workspace whose places the user never changed picks it up at once (stored lists only name
//! the places the user chose, so nothing has to migrate).

use super::kind::WorkspaceKind;
use crate::state::NavigationTab;
use crate::ui::features::command_palette::CommandId;
use crate::ui::icons::LucideIcon;

/// One place: its tab, key, label, icon, the command that opens it and its home workspace.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Place {
    pub tab: NavigationTab,
    /// Stable key: stored in the workspace settings and the developer API id (`nav:<key>`).
    pub key: &'static str,
    pub label_key: &'static str,
    pub icon: LucideIcon,
    pub command: CommandId,
    /// The workspace that lists it by default.
    pub home: WorkspaceKind,
}

const fn place(tab: NavigationTab, key: &'static str, label_key: &'static str, icon: LucideIcon, command: CommandId, home: WorkspaceKind) -> Place {
    Place { tab, key, label_key, icon, command, home }
}

use CommandId as C;
use LucideIcon as I;
use NavigationTab as T;
use WorkspaceKind as K;

/// Every place, in the order the sidebar lists them within a workspace.
pub const PLACES: &[Place] = &[
    place(T::Timeline, "timeline", "nav.home", I::Activity, C::GoTimeline, K::Write),
    place(T::Journal, "journal", "nav.journal", I::NotebookPen, C::GoJournal, K::Write),
    place(T::Tasks, "tasks", "nav.tasks", I::ListChecks, C::GoTasks, K::Write), // D9
    place(T::Journey, "journey", "nav.journey", I::Compass, C::GoJourney, K::Write), // WS4
    place(T::MindGraph, "mind_graph", "nav.mind_graph", I::Share2, C::GoMindGraph, K::Think),
    place(T::Arena, "arena", "nav.arena", I::Swords, C::GoArena, K::Think),
    place(T::Frames, "frames", "nav.frames", I::LayoutGrid, C::GoFrames, K::Think), // thinking tools
    place(T::Search, "search", "nav.search", I::Search, C::GoSearch, K::Know), // Q4
    place(T::Knowledge, "knowledge", "nav.knowledge", I::BookOpen, C::GoKnowledge, K::Know),
    place(T::Review, "review", "nav.review", I::GraduationCap, C::GoReview, K::Know),
    place(T::Insights, "insights", "nav.insights", I::ChartColumn, C::GoInsights, K::Know),
    place(T::Versions, "versions", "nav.versions", I::RotateCcwClock, C::GoVersions, K::Know), // immutable posts
    place(T::AgentLab, "agents", "nav.agent_lab", I::Users, C::GoAgents, K::Agents),
    place(T::Rules, "rules", "nav.rules", I::Zap, C::GoRules, K::Automate), // if-then posts
    place(T::Publications, "publications", "nav.publications", I::Library, C::GoPublications, K::Publish), // publications
    place(T::Canvas, "canvas", "nav.canvas", I::Map, C::GoCanvas, K::Map), // research canvases
    place(T::Alchemy, "alchemy", "nav.alchemy", I::FlaskConical, C::GoAlchemy, K::Shape), // the node editor for text
    place(T::TextStudio, "text_studio", "nav.text_studio", I::Layers, C::GoTextStudio, K::Shape), // the Text studio
];

/// The place with `key`.
pub fn place_by_key(key: &str) -> Option<&'static Place> {
    PLACES.iter().find(|place| place.key == key)
}

/// The place showing `tab` (the Persona Lab belongs to Personas & Agents).
pub fn place_of_tab(tab: NavigationTab) -> Option<&'static Place> {
    let tab = if tab == T::PersonaLab { T::AgentLab } else { tab };
    PLACES.iter().find(|place| place.tab == tab)
}

/// The keys of the places `kind` lists until the user changes them.
pub fn default_places(kind: WorkspaceKind) -> Vec<&'static str> {
    PLACES.iter().filter(|place| place.home == kind).map(|place| place.key).collect()
}

/// The workspace `key` belongs to by default.
pub fn home_of(key: &str) -> Option<WorkspaceKind> {
    place_by_key(key).map(|place| place.home)
}
