//! P13 (U-21, U-22): what agents are doing, said where the user looks. Whether they can speak
//! and why not (the title bar's status chip), who is writing now (the writing chip, with
//! Pause), each agent's own "Posts on their own" switch, and the one quiet-hours rule: quiet
//! hours hold only what agents write on their own, never what the user asks for.

use super::super::view::AppView;
use crate::agent::schedule::{AgentsStatus, StatusInputs};
use crate::domain::preferences::{AgentField, SettingField, SettingValue};
use crate::domain::ProfileId;
use crate::ui::features::settings::SettingsTab;
use gpui_kit::*;

impl AppView {
    /// Whether it is inside the quiet hours now (Settings › Agents). Only what agents write on
    /// their own waits for them to end: see `charge_generation`.
    pub(in crate::ui::features::shell) fn is_quiet_now(&self) -> bool {
        self.state.preferences().agents.is_quiet_at(crate::time::local_now().hour() as u32)
    }

    /// Whether agents can speak now, and if not, the first reason why.
    pub(in crate::ui::features::shell) fn agents_status(&self) -> AgentsStatus {
        let has_key = self.state.llm_settings.has_api_key() || self.state.credentials.any_secret();
        let failing = self.scheduler.last_error.is_some() && self.scheduler.failures.any();
        AgentsStatus::of(StatusInputs { has_key, failing, autonomy: self.scheduler.enabled, quiet: self.is_quiet_now() })
    }

    /// The names of the agents writing now, sorted, and how many more wait for a turn.
    pub(in crate::ui::features::shell) fn agents_writing(&self) -> (Vec<String>, usize) {
        let name = |id: &ProfileId| self.profile_of(id).map(|profile| profile.name.clone());
        let mut names: Vec<String> = self.scheduler.queue.in_flight().filter_map(name).collect();
        names.sort();
        (names, self.scheduler.queue.pending_len())
    }

    /// "Pause agents": autonomous posting off, the same switch as Settings. Waiting turns are
    /// dropped; what is writing now finishes.
    pub(crate) fn pause_agents(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.set_autonomous_posting(false, window, cx);
    }

    /// Settings › Agents › Autonomous posting, from the tour or a chip.
    pub(crate) fn set_autonomous_posting(&mut self, on: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.edit_preference(SettingField::Agents(AgentField::AutonomousPosting), SettingValue::Toggle(on), window, cx);
    }

    /// Opens Settings › Agents & Simulation (quiet hours and the switch).
    pub(crate) fn open_agent_settings(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.open_settings_tab(SettingsTab::Agents, window, cx);
    }

    /// One agent's "Posts on their own" switch (the profile card and the roster row's menu):
    /// stored on the agent, so it holds across restarts.
    pub(crate) fn set_agent_posting(&mut self, (id, on): (ProfileId, bool), window: &mut Window, cx: &mut Context<Self>) {
        let Some(mut profile) = self.profile_of(&id).filter(|profile| profile.is_agent() && profile.config.is_active != on).cloned() else { return };
        profile.config.is_active = on;
        if let Err(err) = self.state.update_profile(profile) {
            self.report_storage_failure(&err, window, cx);
        }
        cx.notify();
    }
}
