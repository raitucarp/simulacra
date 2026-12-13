//! Title bar and the floating overlays: the network menu, composer modal.

use super::super::binder::Binder;
use super::super::view::AppView;
use crate::ui::components::DevId;
use crate::ui::features::composer::ComposerModalPanel;
use crate::ui::features::journey::celebration::CelebrationLayer;
use crate::ui::features::journey::PomodoroClock;
use crate::ui::features::popovers::workspace::MENU_ANCHOR_ID;
use crate::ui::features::title_bar::{AgentsChipActions, AgentsChips, AppTitleBar, HistoryButtons};
use std::rc::Rc;
use gpui_kit::*;

impl AppView {
    /// Window title bar with sidebar, language and settings controls.
    pub(super) fn title_bar(&self, bind: &Binder, cx: &App) -> AppTitleBar {
        AppTitleBar::new(
            self.state.current_network().cloned(),
            self.chrome.current_language,
            self.theme.clone(),
            bind.act(Self::toggle_left_sidebar),
            bind.act(Self::toggle_right_sidebar),
            bind.with(Self::select_language),
            bind.act(Self::toggle_settings),
        )
        .appearance_toggle(self.state.theme_settings.appearance, bind.act(Self::cycle_appearance))
        .app_menu(self.palette.shell_focus.clone(), self.journey_enabled()) // M1
        .dev_api_badge(self.dev_api_badge(cx)) // WS1
        .mini_timer(self.mini_timer(cx)) // WS4
        .workspaces(self.workspaces.prefs.clone(), self.workspace_handler(bind)) // the mode tabs
        .agents_chips(self.agents_chips(bind)) // P13
        .history(self.history_buttons(bind)) // P17
    }

    /// The title bar's Back and Forward, each greyed out with nowhere to go (P17).
    fn history_buttons(&self, bind: &Binder) -> HistoryButtons {
        let places = &self.history.places;
        let back = places.can_go_back().then(|| bind.boxed_act(Self::go_back));
        let forward = places.can_go_forward().then(|| bind.boxed_act(Self::go_forward));
        HistoryButtons { back, forward }
    }

    /// Whether agents can speak, who is writing, and what the chips' menus can do (P13).
    fn agents_chips(&self, bind: &Binder) -> AgentsChips {
        let on = AgentsChipActions {
            open_ai_settings: Rc::new(bind.act(Self::open_ai_settings)),
            open_agent_settings: Rc::new(bind.act(Self::open_agent_settings)),
            turn_on: Rc::new(bind.act(Self::enable_autonomous_posting)),
            pause: Rc::new(bind.act(Self::pause_agents)),
            test: Rc::new(bind.act(Self::test_ai_connection)),
        };
        let (writing, waiting) = self.agents_writing();
        AgentsChips { status: self.agents_status(), writing, waiting, on }
    }

    /// The Pomodoro's small timer, while a period is under way or a break waits (WS4).
    fn mini_timer(&self, cx: &App) -> Option<Entity<PomodoroClock>> {
        let clock = &self.journey.clock;
        (self.journey_enabled() && clock.read(cx).is_shown()).then(|| clock.clone())
    }

    /// The card of a level or an award, while there is one (WS4).
    pub(super) fn celebration_layer(&self, cx: &App) -> Option<Entity<CelebrationLayer>> {
        let layer = &self.journey.celebrations;
        layer.read(cx).is_showing().then(|| layer.clone())
    }

    /// The network menu while it is open: under the switcher (right of the icon rail when
    /// collapsed), over a scrim that closes it.
    pub(super) fn workspace_popover(&self, bind: &Binder) -> Option<Div> {
        let menu = self.chrome.workspace_menu.view()?;
        let theme = &self.theme;
        let left = if self.is_left_rail() { theme.left_sidebar_collapsed_width } else { theme.spacing_md };
        let dismiss = bind.act(Self::dismiss_workspace);
        let anchor = div().dev_id(MENU_ANCHOR_ID).absolute().top(theme.workspace_trigger_height).left(left).on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation()).child(menu);
        Some(div().absolute().inset_0().occlude().on_mouse_down(MouseButton::Left, move |_, window, cx| dismiss(window, cx)).child(anchor))
    }

    /// Threads-style composer modal panel, while open.
    pub(super) fn composer_modal_view(&self, cx: &App) -> Option<Entity<ComposerModalPanel>> {
        self.composer_modal.read(cx).is_open().then(|| self.composer_modal.clone())
    }
}
