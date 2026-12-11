//! Settings and theme handlers: tabs, theme palette, LLM provider/model and persistence.
//! Provider and model picks live in `chrome.settings_draft` until the pane saves itself a
//! moment later, or Settings closes (U-03, see `settings_autosave.rs`).

use super::super::settings_draft::provider_key;
use super::super::view::AppView;
use crate::agent::LlmProvider;
use crate::theme::ThemeSettings;
use crate::ui::features::settings::{AppearanceEvent, AppearancePanel, SettingsTab};
use gpui_kit::*;

impl AppView {
    /// Shows a category (from the rail), clearing the search.
    pub(crate) fn select_settings_tab(&mut self, tab: SettingsTab, window: &mut Window, cx: &mut Context<Self>) {
        self.open_settings_section(tab, window, cx);
    }

    /// Applies every theme change made in the Appearance pane.
    pub(crate) fn on_appearance_event(
        &mut self,
        _: &Entity<AppearancePanel>,
        event: &AppearanceEvent,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let AppearanceEvent::Changed(settings) = event;
        self.apply_theme_settings(settings.clone(), cx);
    }

    /// Persists `settings`, re-derives the tokens and pushes them to every view and the kit.
    pub(crate) fn apply_theme_settings(&mut self, settings: ThemeSettings, cx: &mut Context<Self>) {
        self.state.update_theme_settings(settings);
        self.theme = self.state.theme_tokens.clone();
        crate::theme::sync_kit_theme(&self.theme, cx);
        let palette = self.state.theme_settings.effective_palette();
        for stale in crate::ui::illustration::set_active_palette(&palette.colors) {
            stale.remove_asset(cx);
        }
        self.feed.stream.remeasure();
        cx.notify();
    }

    /// Picks a provider in the draft, resets the model input to the provider default and shows
    /// that provider's stored key (never the previous provider's).
    pub(crate) fn select_provider(&mut self, provider: LlmProvider, window: &mut Window, cx: &mut Context<Self>) {
        let def_model = self.chrome.settings_draft.select_provider(&self.state.llm_settings, provider);
        let key = provider_key(&self.state.llm_settings, &self.state.credentials, provider);
        self.llm_inputs.model.update(cx, |st, cx| st.set_value(def_model, window, cx));
        self.llm_inputs.api_key.update(cx, |st, cx| st.set_value(key, window, cx));
        self.touch_ai_settings(cx);
    }

    /// Fills the model input with a preset identifier (draft only).
    pub(crate) fn select_preset_model(&mut self, preset: &'static str, window: &mut Window, cx: &mut Context<Self>) {
        self.llm_inputs.model.update(cx, |st, cx| st.set_value(preset, window, cx));
        self.chrome.settings_draft.select_model(&self.state.llm_settings, preset);
        self.touch_ai_settings(cx);
    }

    /// Closes the modal, keeping what the AI pane shows (U-03) and dropping an open credential
    /// form (the user's own ways to close go through `request_close_settings`, which asks first
    /// while a credential waits).
    pub(crate) fn close_settings(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.save_ai_settings(cx);
        self.revert_settings_draft(window, cx);
        self.cancel_credential(window, cx);
        self.settings_ui.confirming = None;
        self.chrome.is_settings_open = false;
        cx.notify();
    }

    /// Drops the draft and refills the inputs from the persisted settings.
    pub(crate) fn revert_settings_draft(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.chrome.settings_draft.discard();
        let saved = &self.state.llm_settings;
        let fields = [
            (&self.llm_inputs.api_key, saved.api_key.clone()),
            (&self.llm_inputs.model, saved.model.clone()),
            (&self.llm_inputs.endpoint, saved.custom_endpoint.clone()),
        ];
        for (input, value) in fields {
            input.update(cx, |st, cx| st.set_value(value, window, cx));
        }
    }
}
