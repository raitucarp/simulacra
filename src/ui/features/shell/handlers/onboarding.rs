//! The onboarding tour: showing it, moving through it, ending it, opening the forge from it and
//! replaying it (Help, Settings › General). Completing or skipping is remembered in the settings
//! table.

use super::super::binder::Binder;
use super::super::view::AppView;
use crate::state::NavigationTab;
use crate::agent::runtime::model_label;
use crate::ui::features::onboarding::{tour, ConnectActions, ConnectView, TourActions, TourOverlay, TourView, NAME_STEP};
use gpui_kit::*;
use std::rc::Rc;

impl AppView {
    /// Whether the tour shows: open, and neither the forge nor Settings over it (the "Connect a
    /// model" step opens Settings; the tour waits behind it at the same step).
    fn tour_shows(&self) -> bool {
        self.chrome.is_onboarding_open && self.forge.is_none() && !self.chrome.is_settings_open
    }

    /// The tour, while it shows.
    pub(in crate::ui::features::shell) fn welcome_overlay(&self, bind: &Binder) -> Option<TourOverlay> {
        self.tour_shows().then(|| {
            let connect = ConnectActions { setup: Rc::new(bind.act(Self::open_ai_settings)), test: Rc::new(bind.act(Self::test_ai_connection)), autonomy: Rc::new(bind.with(Self::set_autonomous_posting)) };
            let actions = TourActions {
                on_step: Rc::new(bind.with(Self::show_tour_step)),
                on_start: Rc::new(bind.act(Self::start_from_welcome)),
                on_end: Rc::new(bind.act(Self::skip_welcome)),
                connect,
            };
            let view = TourView { step: self.guides.tour_step, steps: tour(self.guides.name.is_some()), connect: self.connect_view(), name: self.guides.name.clone() };
            TourOverlay::new(&self.theme, view, self.guides.tour_focus.clone(), actions)
        })
    }

    /// What the "Connect a model" step shows.
    fn connect_view(&self) -> ConnectView {
        let settings = &self.state.llm_settings;
        let model = settings.has_api_key().then(|| model_label(settings));
        ConnectView { model, provider: settings.provider.to_string(), test: self.guides.connect_test.clone(), autonomy: self.scheduler.enabled }
    }

    /// Gives an open tour the keyboard while nothing in the shell has it (at startup, and when
    /// a menu that opened it closes).
    pub(in crate::ui::features::shell) fn focus_open_tour(&self, window: &mut Window, cx: &mut Context<Self>) {
        if self.tour_shows() && self.palette.shell_focus.is_focused(window) {
            window.focus(&self.guides.tour_focus, cx);
        }
    }

    /// Shows the tour's step at `index` (going on from the name step saves the name, or stays to
    /// say why not); the dialog keeps the keyboard, so its keys go on, and the name step gives it
    /// to the name field.
    fn show_tour_step(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        if self.leave_name_step((self.guides.tour_step, index), cx) {
            self.guides.tour_step = index;
        }
        let on_name = self.guides.name.as_ref().filter(|_| tour(true).get(self.guides.tour_step).is_some_and(|step| step.key == NAME_STEP));
        match on_name.map(|name| name.name.clone()) {
            Some(field) => field.update(cx, |field, cx| field.focus(window, cx)),
            None => window.focus(&self.guides.tour_focus, cx),
        }
        cx.notify();
    }

    /// "Create your first thinker": marks the tour done and opens the forge's class picker.
    pub(crate) fn start_from_welcome(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.finish_welcome(window, cx);
        self.state.active_tab = NavigationTab::AgentLab;
        self.open_forge_new(window, cx);
    }

    /// Skipped, or finished without making a thinker.
    pub(crate) fn skip_welcome(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.finish_welcome(window, cx);
    }

    /// Shows the tour again from its first step, closing the settings modal.
    pub(crate) fn replay_welcome(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.chrome.is_settings_open {
            let then = std::rc::Rc::new(|view: &mut AppView, window: &mut Window, cx: &mut Context<AppView>| view.replay_welcome(window, cx));
            return self.close_settings_then(Some(then), window, cx); // U-03: unsaved AI changes are asked about first
        }
        self.chrome.is_onboarding_open = true;
        self.guides.tour_step = 0;
        self.ask_name_in_tour(window, cx); // U-59
        self.show_tour_step(0, window, cx);
    }

    fn finish_welcome(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.chrome.is_onboarding_open = false;
        (self.guides.tour_step, self.guides.name) = (0, None);
        self.state.set_onboarding_done(true);
        window.focus(&self.palette.shell_focus, cx);
        cx.notify();
    }
}
