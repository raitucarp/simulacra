//! The one way to show a toast: [`show`] checks the toast kind against Settings ›
//! Notifications (a render-side copy the shell keeps current, so a toast from a button deep in
//! a card needs no state passed to it) and reports it to developer API subscribers.

use crate::domain::preferences::{NotificationPrefs, ToastKind};
use gpui_kit::component::notification::Notification;
use gpui_kit::component::WindowExt;
use gpui_kit::{App, SharedString, Window};
use std::cell::RefCell;

thread_local! {
    static PREFS: RefCell<NotificationPrefs> = RefCell::new(NotificationPrefs::default());
}

/// Takes the toast preferences in force (at startup and on every change).
pub(crate) fn set_toast_prefs(prefs: &NotificationPrefs) {
    PREFS.with(|current| *current.borrow_mut() = prefs.clone());
}

fn allows(kind: ToastKind) -> bool {
    PREFS.with(|current| current.borrow().allows(kind))
}

/// Shows `note` unless the user silenced toasts of `kind`; whether it was shown.
pub(crate) fn show(kind: ToastKind, note: Notification, window: &mut Window, cx: &mut App) -> bool {
    let shown = allows(kind);
    if shown {
        crate::devapi::hooks::toast(&format!("{kind:?}")); // WS1: reported to developer API subscribers
        window.push_notification(note, cx);
    }
    shown
}

/// An error toast that stays until the user closes it (WCAG 2.2.1: no time limit on reading
/// what went wrong).
pub(crate) fn failure_note(text: impl Into<SharedString>) -> Notification {
    Notification::error(text).autohide(false)
}

/// Shows a failure of something the user asked for: never silenced, kept until closed.
pub(crate) fn failure(text: impl Into<SharedString>, window: &mut Window, cx: &mut App) {
    show(ToastKind::Failure, failure_note(text), window, cx);
}

/// Shows `note` (a warning or titled error the caller built) as a failure: never silenced and
/// kept until closed.
pub(crate) fn alert(note: Notification, window: &mut Window, cx: &mut App) {
    show(ToastKind::Failure, note.autohide(false), window, cx);
}

#[cfg(test)]
mod tests {
    use super::{allows, set_toast_prefs};
    use crate::domain::preferences::{NotificationPrefs, ToastKind};

    #[test]
    fn the_copy_follows_the_settings() {
        set_toast_prefs(&NotificationPrefs { confirmations: false, ..NotificationPrefs::default() });
        assert!(!allows(ToastKind::Confirmation));
        assert!(allows(ToastKind::Failure) && allows(ToastKind::Notice));
        set_toast_prefs(&NotificationPrefs::default());
        assert!(allows(ToastKind::Confirmation));
    }
}
