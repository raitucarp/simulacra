//! Guarded dismiss (U-04, U-29, U-43): one rule for every sheet or dialog that holds the
//! user's input. A click on the scrim closes a clean sheet and is ignored once it is dirty;
//! Esc, Cancel and × close a clean sheet at once and ask "Discard your changes?" when it is
//! dirty.
//!
//! The scrim acts on a click (press and release on it), never on the press, so a press that
//! slides off is cancelled (WCAG 2.5.2). A press that starts in the card and ends on the scrim
//! never closes it either: the card stops the press, so the scrim never saw it begin.

use gpui_kit::component::button::ButtonVariant;
use gpui_kit::component::WindowExt;
use gpui_kit::*;
use rust_i18n::t;
use std::rc::Rc;

/// Closes a sheet.
pub(crate) type DismissFn = Rc<dyn Fn(&mut Window, &mut App) + 'static>;

/// The words of the discard question.
#[derive(Debug, Clone)]
pub(crate) struct DiscardPrompt {
    pub title: String,
    pub description: String,
    pub discard: String,
    pub keep: String,
}

impl Default for DiscardPrompt {
    fn default() -> Self {
        Self {
            title: t!("feedback.discard.title").to_string(),
            description: t!("feedback.discard.desc").to_string(),
            discard: t!("feedback.discard.ok").to_string(),
            keep: t!("feedback.discard.keep").to_string(),
        }
    }
}

/// Esc, Cancel and ×: `on_dismiss` at once while clean, after "Discard" while `dirty`.
pub(crate) fn request_dismiss(dirty: bool, prompt: DiscardPrompt, on_dismiss: DismissFn, window: &mut Window, cx: &mut App) {
    if !dirty {
        return on_dismiss(window, cx);
    }
    if window.has_active_dialog(cx) {
        return;
    }
    window.open_alert_dialog(cx, move |alert, _, _| {
        let on_dismiss = on_dismiss.clone();
        alert
            .confirm()
            .title(prompt.title.clone())
            .description(prompt.description.clone())
            .ok_text(prompt.discard.clone())
            .ok_variant(ButtonVariant::Danger)
            .cancel_text(prompt.keep.clone())
            .on_ok(move |_, window, cx| {
                on_dismiss(window, cx);
                true
            })
    });
}

/// A scrim that closes its sheet on a click.
pub(crate) trait ScrimExt: Sized {
    /// Calls `on_dismiss` on a click on the scrim itself, unless the sheet is `dirty`.
    fn dismiss_on_click(self, dirty: bool, on_dismiss: impl Fn(&mut Window, &mut App) + 'static) -> Self;
}

impl<E: StatefulInteractiveElement> ScrimExt for E {
    fn dismiss_on_click(self, dirty: bool, on_dismiss: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_click(move |_, window, cx| {
            if !dirty {
                on_dismiss(window, cx);
            }
        })
    }
}
