//! Guarded closing of Settings (U-03): the AI pane saves itself (`settings_autosave.rs`), but
//! an open credential form waits for its own Save, so Close, Esc and the gear ask before
//! throwing a credential being typed away, and a click on the scrim leaves the window open
//! while it waits. When the app itself moves on (a docs link, replaying the tour) it asks the
//! same way.

use super::super::credential_state::form_has_changes;
use super::super::view::AppView;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::dialog::DialogFooter;
use gpui_kit::component::WindowExt;
use gpui_kit::*;
use rust_i18n::t;
use std::rc::Rc;

/// Ids of the three answers to "Discard unsaved changes?".
const KEEP_ID: &str = "btn-settings-unsaved-keep";
const DISCARD_ID: &str = "btn-settings-unsaved-discard";
const SAVE_ID: &str = "btn-settings-unsaved-save";

/// What the app does once Settings closed.
pub(crate) type AfterClose = Rc<dyn Fn(&mut AppView, &mut Window, &mut Context<AppView>) + 'static>;

impl AppView {
    /// Whether closing Settings now would lose a credential being typed (the AI pane's own
    /// fields are saved on the way out).
    fn credential_form_unsaved(&self, cx: &App) -> bool {
        let form = &self.llm_inputs.credential;
        form.editing.as_ref().is_some_and(|edit| {
            let existing = edit.id.as_deref().and_then(|id| self.state.credentials.get(id));
            form_has_changes(edit, existing, &form.values(cx))
        })
    }

    /// Close, Esc, the gear and Ctrl+,: closes at once when nothing would be lost, else asks.
    pub(crate) fn request_close_settings(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.close_settings_then(None, window, cx);
    }

    /// Closes Settings as [`Self::request_close_settings`] does, then runs `then`. "Keep
    /// editing" leaves Settings open and `then` undone.
    pub(crate) fn close_settings_then(&mut self, then: Option<AfterClose>, window: &mut Window, cx: &mut Context<Self>) {
        if !self.credential_form_unsaved(cx) {
            self.close_settings(window, cx);
            return then.into_iter().for_each(|then| then(self, window, cx));
        }
        if window.has_active_dialog(cx) {
            return;
        }
        let view = cx.entity().downgrade();
        window.open_alert_dialog(cx, move |alert, _, _| {
            let answer = |id: &'static str, save: bool| {
                let (view, then) = (view.clone(), then.clone());
                Button::new(id).on_click(move |_, window, cx| {
                    window.close_dialog(cx);
                    let _ = view.update(cx, |view, cx| view.finish_close_settings(save, then.clone(), window, cx));
                })
            };
            let keep = Button::new(KEEP_ID).ghost().label(t!("prefs.ui.unsaved.keep").to_string()).on_click(|_, window, cx| window.close_dialog(cx));
            alert
                .title(t!("prefs.ui.unsaved.title").to_string())
                .description(t!("prefs.ui.unsaved.credential_desc").to_string())
                .footer(
                    DialogFooter::new()
                        .child(keep)
                        .child(answer(DISCARD_ID, false).danger().label(t!("prefs.ui.unsaved.discard").to_string()))
                        .child(answer(SAVE_ID, true).primary().label(t!("prefs.ui.unsaved.save").to_string())),
                )
        });
    }

    /// A click on the scrim closes Settings only when nothing would be lost.
    pub(crate) fn backdrop_close_settings(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.credential_form_unsaved(cx) {
            self.close_settings(window, cx);
        }
    }

    /// The answer to "Discard unsaved changes?": saves the open credential first when `save`,
    /// then closes (keeping the AI pane) and runs `then`.
    fn finish_close_settings(&mut self, save: bool, then: Option<AfterClose>, window: &mut Window, cx: &mut Context<Self>) {
        if save && self.credential_form_unsaved(cx) {
            self.commit_credential(window, cx);
        }
        self.close_settings(window, cx);
        then.into_iter().for_each(|then| then(self, window, cx));
    }
}
