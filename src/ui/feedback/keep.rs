//! Guarded dismiss with a third answer (U-02): where the work can be kept for later, closing
//! it asks "Keep editing · Discard · Save draft" instead of the plain discard question.

use super::guard::{DiscardPrompt, DismissFn};
use crate::ui::dev_ids;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::dialog::DialogFooter;
use gpui_kit::component::WindowExt;
use gpui_kit::*;

/// The third answer: its label, and what keeping the work does (it closes the sheet too).
pub(crate) struct KeepChoice {
    pub label: String,
    pub on_keep: DismissFn,
}

/// Asks before closing dirty work that can be kept: Keep editing leaves it open, Discard runs
/// `on_dismiss`, the keep answer runs `keep.on_keep`.
pub(crate) fn request_dismiss_or_keep(prompt: DiscardPrompt, keep: KeepChoice, on_dismiss: DismissFn, window: &mut Window, cx: &mut App) {
    if window.has_active_dialog(cx) {
        return;
    }
    window.open_alert_dialog(cx, move |alert, _, _| {
        let answer = |id: &'static str, then: DismissFn| {
            Button::new(id).on_click(move |_, window, cx| {
                window.close_dialog(cx);
                then(window, cx);
            })
        };
        let stay = Button::new(dev_ids::DISMISS_KEEP_EDITING).ghost().label(prompt.keep.clone()).on_click(|_, window, cx| window.close_dialog(cx));
        let discard = answer(dev_ids::DISMISS_DISCARD, on_dismiss.clone()).danger().label(prompt.discard.clone());
        let save = answer(dev_ids::DISMISS_SAVE_DRAFT, keep.on_keep.clone()).primary().label(keep.label.clone());
        alert.title(prompt.title.clone()).description(prompt.description.clone()).footer(DialogFooter::new().child(stay).child(discard).child(save))
    });
}
