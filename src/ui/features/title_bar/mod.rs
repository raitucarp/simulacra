//! Dedicated frameless window title bar organism.
//! Features 100% Lucide SVG icons and decoupled drag/interactive zones.

mod agents_chips; // P13: can agents speak, who is writing
mod app_menu; // M1
mod appearance_toggle;
mod dev_badge; // WS1
mod history_buttons; // P17
mod render;
mod sections;
mod window_controls;

use crate::domain::Network;
use crate::i18n::Language;
use crate::theme::{AppearanceMode, ThemeTokens};
use crate::ui::features::workspaces::{WorkspaceHandler, WorkspacePrefs};
use gpui_kit::{App, IntoElement, Window};

pub use appearance_toggle::{mode_label, mode_label_key};
pub use agents_chips::{AgentsChipActions, AgentsChips};
pub use app_menu::app_menu_spec;
pub use history_buttons::HistoryButtons;

pub type TitleBarAction = Box<dyn Fn(&mut Window, &mut App) + 'static>;

/// Atomic Window Titlebar component.
#[derive(IntoElement)]
pub struct AppTitleBar {
    active_network: Option<Network>,
    current_language: Language,
    theme: ThemeTokens,
    on_toggle_left_sidebar: TitleBarAction,
    on_toggle_right_sidebar: TitleBarAction,
    on_select_lang: crate::ui::features::popovers::language::SelectLangCallback,
    on_toggle_settings: TitleBarAction,
    /// Current appearance mode and the toggle cycling it.
    appearance: Option<(AppearanceMode, TitleBarAction)>,
    /// The shell focus the app menu's commands run from (M1); `None` hides the menu.
    app_menu: Option<gpui_kit::FocusHandle>,
    /// Whether the app menu lists the Journey (WS4).
    journey: bool,
    /// `DEV API · :47613` while the developer API runs (WS1).
    dev_badge: Option<String>,
    /// The Pomodoro's small timer (WS4).
    mini_timer: Option<gpui_kit::Entity<crate::ui::features::journey::PomodoroClock>>,
    /// The workspace tabs and their handler.
    workspaces: Option<(WorkspacePrefs, WorkspaceHandler)>,
    /// Whether agents can speak, and who is writing (P13).
    agents: Option<AgentsChips>,
    /// The Back and Forward arrows (P17).
    history: Option<HistoryButtons>,
}

impl AppTitleBar {
    /// Creates a new AppTitleBar with sidebar toggles and Lucide icon controls.
    pub fn new(
        active_network: Option<Network>,
        current_language: Language,
        theme: ThemeTokens,
        on_toggle_left_sidebar: impl Fn(&mut Window, &mut App) + 'static,
        on_toggle_right_sidebar: impl Fn(&mut Window, &mut App) + 'static,
        on_select_lang: impl Fn(Language, &mut Window, &mut App) + 'static,
        on_toggle_settings: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            active_network,
            current_language,
            theme,
            on_toggle_left_sidebar: Box::new(on_toggle_left_sidebar),
            on_toggle_right_sidebar: Box::new(on_toggle_right_sidebar),
            on_select_lang: std::rc::Rc::new(on_select_lang),
            on_toggle_settings: Box::new(on_toggle_settings),
            appearance: None,
            app_menu: None,
            journey: false,
            dev_badge: None,
            mini_timer: None,
            workspaces: None,
            agents: None,
            history: None,
        }
    }

    /// Adds the Dark / Light / System toggle showing `mode`.
    pub fn appearance_toggle(mut self, mode: AppearanceMode, on_cycle: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.appearance = Some((mode, Box::new(on_cycle)));
        self
    }

    /// Adds the ☰ app menu, its commands run from `shell_focus`; `journey`: with its commands.
    pub fn app_menu(mut self, shell_focus: gpui_kit::FocusHandle, journey: bool) -> Self {
        (self.app_menu, self.journey) = (Some(shell_focus), journey);
        self
    }

    /// Shows the Pomodoro's small timer (nothing for `None`, WS4).
    pub fn mini_timer(mut self, timer: Option<gpui_kit::Entity<crate::ui::features::journey::PomodoroClock>>) -> Self {
        self.mini_timer = timer;
        self
    }

    /// Shows the workspace tabs of `prefs` between two drag zones.
    pub fn workspaces(mut self, prefs: WorkspacePrefs, on: WorkspaceHandler) -> Self {
        self.workspaces = Some((prefs, on));
        self
    }

    /// Shows the agent chips (P13).
    pub fn agents_chips(mut self, chips: AgentsChips) -> Self {
        self.agents = Some(chips);
        self
    }

    /// Shows the developer API badge with `text` (nothing for `None`).
    pub fn dev_api_badge(mut self, text: Option<String>) -> Self {
        self.dev_badge = text;
        self
    }
}

impl AppTitleBar {
    /// Shows the Back and Forward arrows beside the sidebar toggle (P17).
    pub fn history(mut self, buttons: HistoryButtons) -> Self {
        self.history = Some(buttons);
        self
    }
}
