//! The AI & Models pane saves itself (U-03), like every other pane: a moment after the last
//! change to the service, key, model or address, and at once when Settings closes. Before, it
//! waited for "Save & Apply", and closing threw a pasted key away.

use super::super::view::AppView;
use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::*;

impl AppView {
    /// Saves the pane a moment after each change to its fields.
    pub(in crate::ui::features::shell) fn autosave_ai_fields(fields: [&Entity<InputState>; 3], cx: &mut Context<Self>) -> Vec<Subscription> {
        let watch = |field: &Entity<InputState>, cx: &mut Context<Self>| {
            cx.subscribe(field, |this, _, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
                    this.touch_ai_settings(cx);
                }
            })
        };
        fields.into_iter().map(|field| watch(field, cx)).collect()
    }

    /// Something in the pane changed: it saves once the short interval has passed.
    pub(crate) fn touch_ai_settings(&mut self, cx: &mut Context<Self>) {
        self.llm_inputs.autosave.touch(cx, |this, cx| {
            this.llm_inputs.autosave.saved();
            this.save_ai_settings(cx);
        });
        cx.notify();
    }

    /// Saves what the pane shows when it differs from the stored settings, and forgets past
    /// model failures so the scheduler retries and reports afresh. Whether it saved.
    pub(crate) fn save_ai_settings(&mut self, cx: &mut Context<Self>) -> bool {
        let typed = self.llm_inputs.values(cx);
        if !self.chrome.settings_draft.is_unsaved(&self.state.llm_settings, typed.clone()) {
            self.chrome.settings_draft.discard();
            return false;
        }
        let settings = self.chrome.settings_draft.apply(&self.state.llm_settings, typed);
        let mut credentials = self.state.credentials.clone();
        credentials.sync_default(&settings);
        self.state.update_llm_settings(settings);
        self.state.update_credentials(credentials);
        self.reset_llm_failures();
        cx.notify();
        true
    }
}
