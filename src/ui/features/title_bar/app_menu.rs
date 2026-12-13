//! M1 (U3.5): the title bar's ☰ app menu: File, Post, View, Go, Tools, Insights and Help,
//! every entry a registry command dispatched to the shell (so each shows its shortcut). It
//! gathers the palette's commands where a desktop app keeps them, for people who browse
//! rather than type.

use crate::ui::components::NamedButton;
use crate::domain::frames::Family;
use crate::ui::features::command_palette::CommandId;
use crate::ui::features::frames::commands::TOOL_COMMANDS;
use crate::ui::icons::LucideIcon;
use crate::ui::menus::{command_item, command_items, named_command_items, render_menu, MenuSection, MenuSpec, MenuText, Submenu};
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::menu::DropdownMenu;
use gpui_kit::component::Icon;
use gpui_kit::{FocusHandle, IntoElement};
use rust_i18n::t;

use CommandId as C;

const APP_MENU_ID: &str = crate::ui::dev_ids::TITLE_BAR_APP_MENU;

fn section(label: Option<&'static str>, ids: &[CommandId]) -> MenuSection {
    let section = label.map_or_else(MenuSection::new, MenuSection::labelled);
    section.entries(command_items(ids))
}

/// [`section`] of places or views by their own names.
fn named(label: &'static str, ids: &[CommandId]) -> MenuSection {
    MenuSection::labelled(label).entries(named_command_items(ids))
}

fn submenu(id: &'static str, key: &'static str, icon: LucideIcon, spec: MenuSpec) -> Submenu {
    Submenu::new(id, MenuText::key(key), spec).icon(icon)
}

fn file() -> Submenu {
    let more = submenu("app.file.more", "menus.new.more", LucideIcon::Plus, MenuSpec::of(command_items(&[C::NewAgent, C::NewAgentFromDescription, C::NewPublication, C::CreateNetwork, C::NewJournalEntry, C::NewTimeCapsule, C::NewDebate, C::NewThoughtExperiment, C::NewConnectionMap, C::NewWorkspace])));
    let new = section(None, &[C::NewThread, C::NewNote, C::NewVoiceNote, C::NewDrawing]).entry(more);
    let spec = MenuSpec::new().section(new).section(section(None, &[C::ImportFile])).section(section(None, &[C::ExportBundle, C::EncryptedSnapshot, C::RestoreSnapshot]));
    submenu("app.file", "menus.app.file", LucideIcon::FileText, spec)
}

/// The commands of `ids`, without the Journey's while it is off (WS4).
fn shown(ids: &[CommandId], journey: bool) -> Vec<CommandId> {
    ids.iter().copied().filter(|id| journey || !id.is_journey()).collect()
}

fn go(journey: bool) -> Submenu {
    let places = [C::GoTimeline, C::GoKnowledge, C::GoAgents, C::GoPersonas, C::GoMindGraph, C::GoInsights, C::GoArena];
    let making = [C::GoTasks, C::GoRules, C::GoPublications, C::GoTextStudio];
    let practice = shown(&[C::GoReview, C::GoJournal, C::GoJourney], journey);
    let spec = MenuSpec::new()
        .section(section(Some("menus.app.history"), &[C::GoBack, C::GoForward])) // P17
        .section(named("menus.app.places", &places))
        .section(named("palette.category.create", &making))
        .section(named("palette.category.practice", &practice))
        .section(section(Some("menus.app.lists"), &[C::OpenInbox, C::OpenCollection, C::ScheduledPosts, C::OpenQuestions, C::GoVersions, C::OpenTrash]))
        .section(section(Some("menus.app.switch"), &[C::SwitchNetwork, C::ManageNetworks, C::SwitchPersona]))
        .section(named("workspaces.menu.title", &[C::WorkspaceWrite, C::WorkspaceThink, C::WorkspaceShape, C::WorkspaceMap, C::WorkspaceKnow, C::WorkspaceAgents, C::WorkspacePublish, C::WorkspaceAutomate]));
    submenu("app.go", "menus.app.go", LucideIcon::Compass, spec)
}

/// Think it through ▸: the gallery, then Decide ▸, Solve ▸ … each with its ready tools (a
/// family with none is left out).
fn frames() -> Submenu {
    let family = |family: Family| {
        let ids: Vec<CommandId> = TOOL_COMMANDS.iter().filter(|(_, tool)| tool.family() == family).map(|(id, _)| *id).collect();
        let label = MenuText::key(format!("frames.family.{}", family.key()));
        (!ids.is_empty()).then(|| Submenu::new(format!("app.tools.frames.{}", family.key()), label, MenuSpec::of(command_items(&ids))))
    };
    let spec = MenuSpec::new().section(section(None, &[C::GoFrames, C::ThinkItThrough])).section(MenuSection::new().entries(Family::ALL.iter().filter_map(|f| family(*f))));
    submenu("app.tools.frames", "frames.menu.section", LucideIcon::LayoutGrid, spec)
}

fn tools(journey: bool) -> Submenu {
    let journey_tools = shown(&[C::JourneyQuests, C::JourneyCabinet, C::JourneyForest, C::PomodoroToggle, C::PomodoroSkip, C::PomodoroVoid], journey);
    let search = section(Some("menus.app.search"), &[C::GoSearch, C::SemanticSearch]).entry(command_item(C::OpenPalette));
    let spec = MenuSpec::new()
        .section(search)
        .section(section(Some("palette.category.thinking"), &[C::ResolveDuePredictions, C::SymbolKey, C::ImageIdeas, C::GoCanvas]).entry(frames()))
        .section(section(Some("palette.category.practice"), &[C::LogMood, C::StartFocus, C::MigrationReview]))
        .section(section(Some("nav.rules"), &[C::NewRule, C::PauseRules]))
        .section(section(Some("nav.alchemy"), &[C::GoAlchemy, C::NewAlchemy])) // the node editor for text
        .section(section(Some("palette.category.journey"), &journey_tools)); // WS4
    submenu("app.tools", "menus.app.tools", LucideIcon::Puzzle, spec)
}

fn insights() -> Submenu {
    let network = [C::InsightsOverview, C::InsightsNetwork, C::InsightsSets, C::InsightsSymmetry, C::InsightsCategories, C::InsightsEmbedding, C::InsightsActivity];
    let thinking = [C::InsightsCalibration, C::InsightsTensions, C::InsightsTimeline, C::InsightsDiversity, C::InsightsReadability];
    let spec = MenuSpec::new().section(named("menus.app.insights_network", &network)).section(named("menus.app.insights_thinking", &thinking));
    submenu("app.insights", "palette.category.insights", LucideIcon::ChartColumn, spec)
}

/// The whole app menu (its actions go to the shell once the button sets the context);
/// `journey`: with the Journey's commands.
pub fn app_menu_spec(journey: bool) -> MenuSpec {
    let post = MenuSpec::new().section(section(None, &[C::FocusPosts])).section(section(None, &[C::PostActions, C::FindSimilar, C::LearnPost, C::BookmarkPost, C::PinThread, C::DebateOpenThought, C::ExperimentOpenThought])); // P14: first, the keyboard to the posts
    let post = submenu("app.post", "menus.app.post", LucideIcon::MessageSquare, post);
    let view = MenuSpec::new().section(section(None, &[C::ToggleSidebar, C::ToggleRightSidebar])).section(section(None, &[C::ToggleOutline, C::ShowArgumentMap])).section(section(None, &[C::OpenAppearance]));
    let guides = section(Some("menus.app.guides"), &[C::ScreenGuide, C::ReplayWelcome, C::ShowGuides]);
    let help = MenuSpec::new().section(section(None, &[C::OpenDocs, C::SearchDocs])).section(guides).section(section(None, &[C::ShowShortcuts, C::OpenSettings])).section(section(None, &[C::SupportSimulacra]));
    let top = MenuSection::new().entry(file()).entry(post).entry(submenu("app.view", "menus.post.view", LucideIcon::Eye, view)).entry(go(journey)).entry(tools(journey)).entry(insights());
    MenuSpec::new().section(top).section(MenuSection::new().entry(submenu("app.help", "menus.app.help", LucideIcon::HelpCircle, help)))
}

/// The ☰ button opening the app menu, its commands run from `shell_focus`.
pub(super) fn render_app_menu(shell_focus: FocusHandle, journey: bool) -> impl IntoElement {
    Button::new(APP_MENU_ID)
        .ghost()
        .compact()
        .icon(Icon::new(LucideIcon::Menu))
        .named(t!("menus.app.tooltip").to_string())
        .dropdown_menu(move |menu, window, cx| render_menu(menu, &app_menu_spec(journey).action_context(shell_focus.clone()), window, cx))
}
