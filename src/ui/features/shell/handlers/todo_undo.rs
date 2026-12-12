//! Taking a tick back (U-09): ticking a to-do done says so with the shared Undo toast, and on
//! the Tasks page the row stays, struck through, for [`LINGER`] before it leaves the open
//! list, so the click is seen. Undo puts the post's ticks back as they were.

use super::super::view::AppView;
use crate::domain::preferences::ToastKind;
use crate::domain::todo::state::TodoState;
use crate::domain::PostId;
use crate::ui::features::composer::publish_error_message;
use crate::ui::feedback::{undo_toast, UndoToast};
use gpui_kit::*;
use std::rc::Rc;
use std::time::Duration;

/// How long a row just ticked done stays on the Tasks page.
const LINGER: Duration = Duration::from_secs(3);

impl AppView {
    /// `message` with Undo, which puts post `id`'s ticks back to `ticks`; the `index`-th row
    /// lingers on the Tasks page.
    pub(in crate::ui::features::shell) fn offer_tick_undo(&mut self, id: &PostId, index: usize, ticks: TodoState, message: String, window: &mut Window, cx: &mut Context<Self>) {
        self.linger_task(id.clone(), index, window, cx);
        let (shell, id) = (cx.entity().downgrade(), id.clone());
        let on_undo = Rc::new(move |window: &mut Window, cx: &mut App| {
            let ticks = ticks.clone();
            let _ = shell.update(cx, |view, cx| view.untick(&id, ticks, window, cx));
        });
        undo_toast(ToastKind::Confirmation, UndoToast { message, text_size: self.theme.font_size_sm, on_undo, link: None }, window, cx);
    }

    fn untick(&mut self, id: &PostId, ticks: TodoState, window: &mut Window, cx: &mut Context<Self>) {
        if let Err(err) = self.state.restore_todo_ticks(id, ticks) {
            self.fail_data(publish_error_message(&err), window, cx);
        }
        cx.notify();
    }

    /// Keeps the `index`-th to-do of `id` listed for a moment.
    fn linger_task(&mut self, id: PostId, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        let key = (id, index);
        self.tasks.lingering.push(key.clone());
        cx.spawn_in(window, async move |view, cx| {
            cx.background_executor().timer(LINGER).await;
            let _ = view.update(cx, |view, cx| {
                if let Some(at) = view.tasks.lingering.iter().position(|kept| kept == &key) {
                    view.tasks.lingering.remove(at);
                }
                cx.notify();
            });
        })
        .detach();
    }
}
