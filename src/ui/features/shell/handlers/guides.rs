//! "How this works": the guide card of the screen in front, putting it away (remembered), and
//! bringing guides back from Help and the settings.

use super::super::binder::Binder;
use super::super::view::AppView;
use crate::state::NavigationTab;
use crate::ui::features::guides::{GuideCard, GuideScreen};
use crate::ui::responsive::LayoutClass;
use gpui_kit::component::notification::Notification;
use gpui_kit::*;
use rust_i18n::t;
use std::rc::Rc;

impl AppView {
    /// The screen the center column shows, when it has a guide.
    pub(in crate::ui::features::shell) fn center_guide(&self) -> Option<GuideScreen> {
        if self.forge.is_some() {
            return Some(GuideScreen::Forge);
        }
        if self.workspaces.welcome {
            return Some(GuideScreen::Workspaces); // workspaces: the welcome
        }
        if self.state.active_tab == NavigationTab::Timeline && self.frames.board.is_some() {
            return Some(GuideScreen::Frames); // frames: the open board
        }
        if self.state.active_tab == NavigationTab::Knowledge && self.data.showing_saved {
            return Some(GuideScreen::Saved);
        }
        GuideScreen::of_tab(self.state.active_tab)
    }

    /// The card of `screen`, unless it was put away (or guides are switched off).
    pub(in crate::ui::features::shell) fn guide_card(&self, screen: GuideScreen, bind: &Binder, class: LayoutClass) -> Option<GuideCard> {
        let enabled = self.state.preferences().appearance.guides;
        self.guides.cards.shows(screen, enabled).then(|| {
            let dismiss = Rc::new(bind.act(move |this: &mut Self, window, cx| this.dismiss_guide(screen, window, cx)));
            GuideCard::new(screen, class.is_compact(), self.guides.card_focus.clone(), dismiss, &self.theme)
        })
    }

    /// Puts the card of `screen` away; the keyboard goes back to the screen (or the settings).
    fn dismiss_guide(&mut self, screen: GuideScreen, window: &mut Window, cx: &mut Context<Self>) {
        let keys = self.guides.cards.dismiss(screen).clone();
        self.state.set_dismissed_guides(&keys);
        let focus = if screen == GuideScreen::Settings { &self.settings_ui.rail_focus } else { &self.palette.shell_focus };
        window.focus(focus, cx);
        cx.notify();
    }

    /// Help › "How this screen works": shows the guide of the screen in front (the settings when
    /// they are open), or puts it away again.
    pub(crate) fn toggle_screen_guide(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let screen = if self.chrome.is_settings_open { Some(GuideScreen::Settings) } else { self.center_guide() };
        let Some(screen) = screen else { return };
        if self.guides.cards.shows(screen, self.state.preferences().appearance.guides) {
            return self.dismiss_guide(screen, window, cx);
        }
        self.guides.cards.ask(screen);
        window.focus(&self.guides.card_focus, cx);
        cx.notify();
    }

    /// "Show guides again": every card and "?" mark is back.
    pub(crate) fn show_guides_again(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let keys = self.guides.cards.reset().clone();
        self.state.set_dismissed_guides(&keys);
        if !self.state.preferences().appearance.guides {
            let mut prefs = self.state.preferences().clone();
            prefs.appearance.guides = true;
            self.apply_preferences(prefs, window, cx);
        }
        let note = Notification::success(t!("guides.shown_again").to_string());
        self.toast(crate::domain::preferences::ToastKind::Confirmation, note, window, cx);
        cx.notify();
    }
}
