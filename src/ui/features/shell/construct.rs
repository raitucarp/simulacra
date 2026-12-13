//! Construction of the root view.

use super::feed_state::FeedState;
use super::graph_state::GraphState;
use super::image_ideas_state::ImageIdeasUi;
use super::import_state::ImportUi;
use super::inspector_state::InspectorState;
use super::lab_state::{LabState, LlmInputs};
use super::media_state::MediaHost;
use super::panels::ShellPanels;
use super::post_actions_state::PostActionsUi;
use super::scheduler_state::SchedulerState;
use super::semantic_state::SemanticState;
use super::settings_ui::SettingsUi;
use super::vault_host::VaultHost;
use super::review_host::ReviewHost;
use super::insights_host::InsightsHost;
use super::journal_host::JournalHost;
use super::journey_host::JourneyHost;
use super::arena_host::ArenaHost;
use super::thinking_host::ThinkingHost;
use super::data_host::DataHost;
use super::view::{AppView, ChromeState};
use crate::state::AppState;
use crate::ui::features::command_palette::PaletteHost;
use crate::ui::features::composer::ComposerModalPanel;
use crate::ui::features::settings::AppearancePanel;
use crate::ui::features::sidebar_left::SidebarState;
use gpui_kit::*;

// Interface language at startup.

impl AppView {
    /// Constructs a new AppView, loading the store from the default vault synchronously.
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self::with_state(AppState::new(), window, cx)
    }

    /// Constructs the AppView around an already loaded store (the splash screen loads it in
    /// stages): points the render globals at it, restores the saved panel layouts and builds
    /// every section.
    pub fn with_state(mut state: AppState, window: &mut Window, cx: &mut Context<Self>) -> Self {
        super::handlers::appearance::resolve_startup_appearance(&mut state, window);
        let initial_lang = state.preferences().general.language;
        register_render_globals(&state);
        crate::ui::components::persisted_split::init_panel_layouts(state.db.as_ref(), cx);
        Self::install_compose_sources(cx); let feed = FeedState::new(&state, window, cx); // the composers' suggestion popover reads the store
        let profile = state.current_profile().cloned();
        let composer_modal = cx.new(|cx| ComposerModalPanel::new(state.theme_tokens.clone(), profile, window, cx));
        let ((graph, graph_subscription), (vault, vault_subscription)) = (GraphState::new(&state, window, cx), VaultHost::new(&state, window, cx));
        let appearance = cx.new(|cx| AppearancePanel::new(state.theme_settings.clone(), window, cx));
        let (settings_ui, settings_subscriptions) = SettingsUi::new(state.preferences(), window, cx);
        let ((import, import_subscriptions), (journey, journey_subscriptions)) = (ImportUi::new(window, cx), JourneyHost::new(&state, window, cx)); // WS4
        let ((review, review_subscriptions), (insights, insights_subscription), (journal, journal_subscription), (thinking, thinking_subscription), (arena, arena_subscriptions)) = (ReviewHost::new(&state, window, cx), InsightsHost::new(&state, window, cx), JournalHost::new(&state, window, cx), ThinkingHost::new(&state, window, cx), ArenaHost::new(&state, window, cx));
        let mut subscriptions = vec![
            feed.subscribe_search(cx), feed.subscribe_answer(window, cx), Self::stream_focus_in(&feed, window, cx), // N4; P14
            cx.subscribe_in(&composer_modal, window, Self::publish_composer_draft),
            graph_subscription, vault_subscription, insights_subscription, journal_subscription, thinking_subscription,
            cx.subscribe_in(&appearance, window, Self::on_appearance_event),
            Self::observe_own_changes(cx), Self::observe_window_width(window, cx), Self::refocus_on_focus_loss(window, cx),
            cx.observe_window_appearance(window, |this, window, cx| this.follow_system_appearance(window, cx)),
        ];
        subscriptions.extend(settings_subscriptions.into_iter().chain(journey_subscriptions).chain(import_subscriptions).chain(review_subscriptions).chain(arena_subscriptions).chain(Self::keep_drafts_on_exit(cx))); // U-02: drafts kept on exit
        let llm_inputs = LlmInputs::new(&state, window, cx); subscriptions.extend(Self::autosave_ai_fields([&llm_inputs.api_key, &llm_inputs.model, &llm_inputs.endpoint], cx)); // U-03: the AI pane saves itself
        let (lab, onboarding, data, reactions, symbols) = (LabState::new(&state), state.should_offer_onboarding(), DataHost::new(&state, window, cx), super::reactions_host::ReactionsHost::new(&state, window, cx), super::symbols_host::SymbolsHost::new(&state, &composer_modal, cx)); // sb F2: data; epic R: reactions; epic S: symbols
        let scheduler = SchedulerState::new(state.scheduler_enabled(), state.preferences().agents.max_concurrent as usize);
        let (sidebar, palette) = (SidebarState::load(state.db.as_ref(), window.viewport_size().width), PaletteHost::new(state.db.as_ref(), cx));
        let (workspaces, workspaces_subscription) = super::workspaces_host::WorkspacesHost::new(&state, window, cx); subscriptions.push(workspaces_subscription);
        let mut view = Self {
            guides: super::guides_host::GuidesHost::load(&state, cx), code: super::code_host::CodeHost::new(&state), theme: state.theme_tokens.clone(), post_actions: PostActionsUi::new(window, cx), image_ideas: ImageIdeasUi::new(window, cx), conjure: super::conjure_state::ConjureUi::new(window, cx), inspector: InspectorState::load(state.db.as_ref(), cx),
            state, chrome: ChromeState { is_onboarding_open: onboarding, ..ChromeState::new(initial_lang) },
            feed, composer_modal, appearance, llm_inputs, settings_ui,
            lab, scheduler, graph, vault, import, review, insights, journal, journey, thinking, arena, data, semantic: SemanticState::new(cx), recommend: Default::default(), media: MediaHost::new(cx), spend: super::spend_host::SpendHost::new(window.window_handle()),
            reactions, symbols, packs: Default::default(), tasks: Default::default(), rules: Default::default(), frames: Default::default(), publish: Default::default(), studio: Default::default(), alchemy: None, versions: Default::default(), search: None, canvas: None, docs: Default::default(), forge: None, sidebar, palette, workspaces, history: Default::default(),
            panels: ShellPanels::new(cx), _subscriptions: subscriptions,
        };
        view.start_background_work(window, cx);
        view.open_startup_screen(window, cx);
        view.follow_place(view.state.active_tab, cx); view.history.jump = None; // the startup screen's workspace, and its columns (no "Moved to" at launch)
        view
    }

    /// Shows the startup screen chosen in Settings › General (and gives a tour that opens by
    /// itself its name step, U-59).
    fn open_startup_screen(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.chrome.is_onboarding_open {
            self.ask_name_in_tour(window, cx);
        }
        let screen = self.state.preferences().general.startup_screen;
        let tab = crate::state::NavigationTab::of_startup(screen);
        if tab != self.state.active_tab {
            self.select_nav(tab, window, cx);
        }
    }

    /// The long-running tasks every window needs (key bindings are the central keymap's).
    fn start_background_work(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        crate::ui::motion::apply_reduced_motion(self.state.preferences().appearance.reduced_motion, cx);
        crate::ui::features::import::keys::init_key_bindings(cx);
        crate::ui::features::feed::inspector_outline::init_key_bindings(cx);
        crate::ui::features::docs::init_key_bindings(cx); // WS6
        self.import_command_line_files(window, cx);
        self.start_scheduler_heartbeat(window, cx);
        self.watch_vault_failures(window, cx);
        self.nudge_migration_review(window, cx); // S16
    }
}

/// Points the render-side globals at the store: the interface language and date settings,
/// the vault folder (relative avatar photos), the active palette (themed illustrations), the icon store
/// (custom symbols) and the illustration packs.
fn register_render_globals(state: &AppState) {
    crate::i18n::set_locale(state.preferences().general.language);
    crate::ui::format::set_clock(crate::ui::format::Clock::of(&state.preferences().general));
    crate::ui::feedback::set_toast_prefs(&state.preferences().notifications); // U-41: toasts from anywhere obey Settings
    crate::storage::avatars::register_vault_dir(state.vault_dir());
    let _ = crate::ui::illustration::set_active_palette(&state.theme_settings.effective_palette().colors);
    crate::ui::assets::set_symbol_store(Some(state.symbols_dir())); // S14: custom symbols
    let _ = crate::ui::illustration::configure_packs(&state.packs_dir(), &state.preferences().appearance.illustration_pack); // WS5
}
