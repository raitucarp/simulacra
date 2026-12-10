//! What the user asks of the Journey (WS4): its commands, the requests of its screen, and
//! "Reset progress".

use super::super::view::AppView;
use crate::domain::preferences::{JourneyField, SettingField, SettingValue};
use crate::state::NavigationTab;
use crate::ui::features::command_palette::CommandId;
use crate::ui::features::journey::{JourneyAction, JourneyPanel, JourneyTab};
use crate::ui::features::settings::{SettingsCommand, SettingsTab};
use gpui_kit::component::notification::Notification;
use gpui_kit::*;
use rust_i18n::t;

impl AppView {
    /// Runs a Journey or Pomodoro command (nothing while the Journey is off).
    pub(in crate::ui::features::shell) fn run_journey_command(&mut self, id: CommandId, window: &mut Window, cx: &mut Context<Self>) {
        if !self.journey_enabled() {
            return;
        }
        let tab = match id {
            CommandId::PomodoroToggle => return self.journey.clock.update(cx, |clock, cx| clock.toggle(cx)),
            CommandId::PomodoroSkip => return self.journey.clock.update(cx, |clock, cx| clock.skip_break(cx)),
            CommandId::PomodoroVoid => return self.journey.clock.update(cx, |clock, cx| clock.void(cx)),
            CommandId::JourneyQuests => Some(JourneyTab::Quests),
            CommandId::JourneyCabinet => Some(JourneyTab::Cabinet),
            CommandId::JourneyForest => Some(JourneyTab::Forest),
            _ => None,
        };
        self.open_journey(tab, window, cx);
    }

    /// Opens the screen, on `tab` when one is asked for.
    pub(in crate::ui::features::shell) fn open_journey(&mut self, tab: Option<JourneyTab>, window: &mut Window, cx: &mut Context<Self>) {
        self.select_nav(NavigationTab::Journey, window, cx);
        if let Some(tab) = tab {
            self.journey.panel.update(cx, |panel, cx| panel.show(tab, cx));
        }
    }

    pub(in crate::ui::features::shell) fn handle_journey_action(&mut self, _: &Entity<JourneyPanel>, action: &JourneyAction, window: &mut Window, cx: &mut Context<Self>) {
        match action.clone() {
            JourneyAction::ChooseClass(class) => {
                let key = crate::domain::preferences::Choice::key(class);
                self.edit_preference(SettingField::Journey(JourneyField::Class), SettingValue::Choice(key), window, cx);
            }
            JourneyAction::TakeRoad { line, node, choice } => {
                let step = self.journey.journey.take_road(line, &node, &choice, crate::time::now());
                if let Some(db) = self.state.db.as_ref() {
                    let _ = db.save_journey_quests(step.records);
                }
                self.journey_changed(cx);
            }
            JourneyAction::OpenLink(link) => self.open_pomodoro_link(link, window, cx),
            JourneyAction::OpenSettings => self.open_settings_tab(SettingsTab::Journey, window, cx),
        }
    }

    /// "Reset progress": the first click asks, the second forgets everything earned.
    pub(in crate::ui::features::shell) fn reset_journey_asking(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.settings_ui.confirming.replace(SettingsCommand::ResetJourney) != Some(SettingsCommand::ResetJourney) {
            return;
        }
        self.settings_ui.confirming = None;
        self.journey.journey.reset(crate::time::now());
        if let Some(db) = self.state.db.as_ref() {
            let _ = db.reset_journey(self.journey.journey.profile.clone());
        }
        self.journey.clock.update(cx, |clock, cx| clock.reset(cx));
        self.read_journey(window, cx);
        crate::ui::feedback::show(crate::domain::preferences::ToastKind::Confirmation, Notification::success(t!("prefs.ui.journey_reset_done").to_string()), window, cx);
    }
}
