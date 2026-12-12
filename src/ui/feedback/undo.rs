//! The shared Undo toast (U-41; the undo work of U-09 builds on it): "what happened · Undo"
//! that stays at least [`UNDO_TIME`] and does not run down while the pointer rests on its text
//! or its Undo button, or while that button has the keyboard.
//!
//! The kit's own countdown is a fixed five seconds (it pauses while the toast stack is hovered
//! or focused, but its length can't be set), so this toast opts out of it and keeps its own
//! clock: four ticks a second, each skipped while the toast is held.

use super::toast::show;
use crate::domain::preferences::ToastKind;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::notification::{Notification, NotificationType};
use gpui_kit::component::{Sizable, WindowExt};
use gpui_kit::*;
use rust_i18n::t;
use std::cell::Cell;
use std::rc::Rc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

/// The least time an Undo toast stays (WCAG 2.2.1 asks for time to act; ten seconds at rest).
pub(crate) const UNDO_TIME: Duration = Duration::from_secs(10);
/// How often the clock looks whether the toast is held.
const TICK: Duration = Duration::from_millis(250);
const UNDO_ID: &str = crate::ui::dev_ids::TOAST_UNDO;
const MESSAGE_ID: &str = "toast-undo-message";
const LINK_ID: &str = crate::ui::dev_ids::TOAST_UNDO_VIEW;

/// The id family of Undo toasts; each toast has its own key, so several can stand together.
struct UndoNotice;
static NEXT_KEY: AtomicUsize = AtomicUsize::new(0);

/// What an Undo toast says, and what its button takes back.
pub(crate) struct UndoToast {
    pub message: String,
    /// The message size (`theme.font_size_sm`, as the other toasts).
    pub text_size: Pixels,
    pub on_undo: Rc<dyn Fn(&mut Window, &mut App) + 'static>,
    /// A second, optional action beside the message ("View").
    pub link: Option<ToastLink>,
}

/// A small action beside an Undo toast's message.
pub(crate) struct ToastLink {
    pub label: String,
    pub on_click: Rc<dyn Fn(&mut Window, &mut App) + 'static>,
}

/// Whether the pointer rests on the toast, and whether it closed (by Undo, × or the clock).
#[derive(Default)]
struct Hold {
    pointed: Cell<bool>,
    closed: Cell<bool>,
}

/// Time left after one tick.
fn after_tick(left: Duration, held: bool) -> Duration {
    if held { left } else { left.saturating_sub(TICK) }
}

/// Shows `toast` unless toasts of `kind` are silenced.
pub(crate) fn undo_toast(kind: ToastKind, toast: UndoToast, window: &mut Window, cx: &mut App) {
    let key = NEXT_KEY.fetch_add(1, Ordering::Relaxed);
    let (hold, focus) = (Rc::new(Hold::default()), cx.focus_handle());
    let note = build(key, toast, hold.clone(), focus.clone());
    if show(kind, note, window, cx) {
        run_clock(key, hold, focus, window, cx);
    }
}

fn build(key: usize, toast: UndoToast, hold: Rc<Hold>, focus: FocusHandle) -> Notification {
    let (pointed, closed) = (hold.clone(), hold.clone());
    let UndoToast { message, text_size, on_undo, link } = toast;
    let link = link.map(Rc::new);
    let content = move |_: &mut Notification, _: &mut Window, _: &mut Context<Notification>| {
        let pointed = pointed.clone();
        let view = link.clone().map(|link| Button::new(LINK_ID).small().ghost().label(link.label.clone()).on_click(move |_, window, cx| (link.on_click)(window, cx)));
        // A long message wraps instead of pushing the link out of the toast (U-10: book titles).
        let text = div().flex_1().min_w_0().child(message.clone());
        div().id(MESSAGE_ID).flex().items_center().text_size(text_size).on_hover(move |hovered, _, _| pointed.pointed.set(*hovered)).child(text).children(view.map(|view| view.flex_none())).into_any_element()
    };
    Notification::new()
        .with_type(NotificationType::Info)
        .id1::<UndoNotice>(key)
        .content(content)
        .action(move |_, _, _| undo_button(key, on_undo.clone(), hold.clone(), &focus))
        .on_close(move |_, _| closed.closed.set(true))
}

fn undo_button(key: usize, on_undo: Rc<dyn Fn(&mut Window, &mut App)>, hold: Rc<Hold>, focus: &FocusHandle) -> Button {
    let pointed = hold.clone();
    Button::new(UNDO_ID)
        .small()
        .ghost()
        .label(t!("feedback.undo").to_string())
        .track_focus(focus)
        .on_hover(move |hovered, _, _| pointed.pointed.set(*hovered))
        .on_click(move |_, window, cx| {
            hold.closed.set(true);
            window.remove_notification1::<UndoNotice>(key, cx);
            on_undo(window, cx);
        })
}

/// Closes toast `key` once it has run [`UNDO_TIME`] unheld; stops when it closed earlier.
fn run_clock(key: usize, hold: Rc<Hold>, focus: FocusHandle, window: &Window, cx: &App) {
    window
        .spawn(cx, async move |cx| {
            let mut left = UNDO_TIME;
            while !left.is_zero() {
                cx.background_executor().timer(TICK).await;
                let Ok(focused) = cx.update(|window, _| focus.is_focused(window)) else { return };
                if hold.closed.get() {
                    return;
                }
                left = after_tick(left, focused || hold.pointed.get());
            }
            let _ = cx.update(|window, cx| window.remove_notification1::<UndoNotice>(key, cx));
        })
        .detach();
}

#[cfg(test)]
mod tests {
    use super::{after_tick, TICK, UNDO_TIME};

    #[test]
    fn a_held_toast_keeps_its_time() {
        assert_eq!(after_tick(UNDO_TIME, true), UNDO_TIME);
        assert_eq!(after_tick(UNDO_TIME, false), UNDO_TIME - TICK);
        assert!(after_tick(TICK / 2, false).is_zero());
        assert!(UNDO_TIME.as_secs() >= 10, "WCAG 2.2.1 wants time to act");
    }
}
