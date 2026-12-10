//! The shell's short toast helpers, all through [`crate::ui::feedback`]: a notice after an
//! action, a failure that stays until closed, and both again from where no window is at hand
//! (a request that finished in the background).

use super::super::view::AppView;
use crate::domain::preferences::ToastKind;
use gpui_kit::component::notification::Notification;
use gpui_kit::*;

impl AppView {
    /// A confirmation (Settings › Notifications › Confirmations).
    pub(in crate::ui::features::shell) fn notify_data(&self, text: String, window: &mut Window, cx: &mut Context<Self>) {
        self.toast(ToastKind::Confirmation, Notification::info(text), window, cx);
    }

    /// A failure of what the user asked for: never silenced, kept until closed.
    pub(in crate::ui::features::shell) fn fail_data(&self, text: String, window: &mut Window, cx: &mut Context<Self>) {
        crate::ui::feedback::failure(text, window, cx);
    }

    /// [`Self::notify_data`] from where no window is at hand.
    pub(in crate::ui::features::shell) fn notify_soon(&self, text: String, cx: &mut Context<Self>) {
        self.soon(cx, move |window, cx| crate::ui::feedback::show(ToastKind::Confirmation, Notification::info(text), window, cx));
    }

    /// [`Self::fail_data`] from where no window is at hand.
    pub(in crate::ui::features::shell) fn fail_soon(&self, text: String, cx: &mut Context<Self>) {
        self.soon(cx, move |window, cx| {
            crate::ui::feedback::failure(text, window, cx);
        });
    }

    fn soon<R>(&self, cx: &mut Context<Self>, show: impl FnOnce(&mut Window, &mut App) -> R + 'static) {
        let handle = self.spend.window;
        cx.defer(move |cx| {
            let _ = handle.update(cx, |_, window, cx| {
                show(window, cx);
            });
        });
    }
}
