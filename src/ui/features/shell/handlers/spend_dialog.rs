//! The "Ask before spending" confirm (sb P16, P12): how many AI requests the action sends, about
//! how many tokens and to which model, what is left of today's budget, and "Don't ask again
//! this session" for actions of up to this size, and what such a request carries (U-18). It reuses the app's alert dialog, like the
//! delete confirmations.

use super::super::view::AppView;
use super::spend::SpendResume;
use crate::domain::spend::SpendEstimate;
use crate::i18n::t_count;
use gpui_kit::component::button::ButtonVariant;
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::WindowExt;
use gpui_kit::*;
use rust_i18n::t;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

const REMEMBER_ID: &str = "spend-confirm-remember";

/// One confirm: what it asks for, and what runs when it is accepted or closed without sending.
pub(super) struct SpendAsk {
    pub estimate: SpendEstimate,
    /// Requests today's budget still allows (`None` without a daily limit).
    pub left: Option<u32>,
    /// Gap between the sentence and the checkbox.
    pub gap: Pixels,
    pub resume: SpendResume,
    pub decline: Option<SpendResume>,
}

/// The sentence under the title: the request count, the tokens and model, then what today's
/// budget has left.
pub(super) fn spend_summary(estimate: &SpendEstimate, left: Option<u32>) -> String {
    let requests = t_count("spend.confirm.requests", estimate.requests as usize);
    let model = estimate.model.as_str();
    let target = match estimate.tokens {
        0 => t!("spend.confirm.model", model = model).to_string(),
        tokens => t!("spend.confirm.tokens", tokens = crate::ui::format::count(tokens), model = model).to_string(),
    };
    let line = if model.is_empty() { requests } else { format!("{requests} {target}") };
    match left {
        Some(left) => format!("{line} {}", t_count("spend.confirm.left", left as usize)),
        None => line,
    }
}

/// Opens the confirm; its answer goes back to the shell through `view`.
pub(super) fn open_spend_dialog(view: WeakEntity<AppView>, ask: SpendAsk, window: &mut Window, cx: &mut App) {
    let SpendAsk { estimate, left, gap, resume, decline } = ask;
    let (remember, resume, decline) = (Rc::new(Cell::new(false)), Rc::new(RefCell::new(Some(resume))), Rc::new(RefCell::new(decline)));
    let (summary, size) = (spend_summary(&estimate, left), estimate.requests as usize);
    let privacy = t!("spend.confirm.privacy").to_string();
    window.open_alert_dialog(cx, move |alert, _, _| {
        let (ok_view, close_view, accepted, pending, declined) = (view.clone(), view.clone(), resume.clone(), resume.clone(), decline.clone());
        let (tick, checked, estimate) = (remember.clone(), remember.clone(), estimate.clone());
        let remember_box = Checkbox::new(REMEMBER_ID).checked(checked.get()).label(t_count("spend.confirm.remember", size)).on_click(move |on, window, _| {
            tick.set(*on);
            window.refresh();
        });
        let body = div().flex().flex_col().gap(gap).child(summary.clone()).child(privacy.clone()).child(remember_box); // P13: what is sent, where it is sent
        alert
            .confirm()
            .title(t!("spend.confirm.title").to_string())
            .description(body)
            .ok_text(t!("spend.confirm.send").to_string())
            .ok_variant(ButtonVariant::Primary)
            .cancel_text(t!("composer.cancel").to_string())
            .on_ok(move |_, window, cx| {
                if let Some(resume) = accepted.borrow_mut().take() {
                    let remembered = checked.get();
                    let _ = ok_view.update(cx, |this, cx| this.accept_spend(&estimate, remembered, resume, window, cx));
                }
                true
            })
            .on_close(move |_, window, cx| {
                // Closed without sending (Cancel, Escape): the action that asked is told so.
                let declined = pending.borrow_mut().take().and_then(|_| declined.borrow_mut().take());
                let _ = close_view.update(cx, |this, cx| this.close_spend(declined, window, cx));
            })
    });
}
