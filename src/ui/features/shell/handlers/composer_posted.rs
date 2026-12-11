//! What follows a publish from the composer. The writing window closes (or, after a feeling
//! posted beside a draft, stays on the draft) and the user stays where they were: no switch to
//! the Timeline, no cleared search, no scroll (U-45, W-23). A toast says it went out (U-42):
//! "Posted · View · Undo", or when it goes out for a scheduled thread. View shows the post (or
//! the scheduled posts); Undo takes the posts back and puts the thread back in the composer.

use super::super::view::AppView;
use crate::ui::features::command_palette::CommandId;
use crate::domain::post::schedule::format_moment;
use crate::domain::preferences::ToastKind;
use crate::domain::PostId;
use crate::ui::features::composer::{publish_error_message, ComposerDraft, ComposerSubmission};
use crate::ui::feedback::{alert, failure, undo_toast, ToastLink, UndoToast};
use gpui_kit::component::notification::Notification;
use gpui_kit::*;
use jiff::tz::TimeZone;
use rust_i18n::t;
use std::rc::Rc;

impl AppView {
    /// Once `published` (the new posts' ids): closes the composer and says so with View and
    /// Undo; otherwise shows the store's rejection inside the composer.
    pub(super) fn after_publish(&mut self, published: crate::error::Result<Vec<PostId>>, submission: &ComposerSubmission, window: &mut Window, cx: &mut Context<Self>) {
        let ids = match published {
            Ok(ids) => ids,
            Err(err) => {
                let message = publish_error_message(&err);
                return self.composer_modal.update(cx, |panel, cx| panel.set_error(message, cx));
            }
        };
        if submission.feeling.is_none() {
            self.remember_symbols(&submission.symbols, cx); // S5
        }
        self.dispatch_delegations(window, cx); // D12: agents handed a to-do reply
        if submission.feeling.is_some() && submission.sent.has_thread() {
            self.composer_modal.update(cx, |panel, cx| panel.keep_draft_after_feeling(window, cx)); // the draft beside the feeling stays
        } else {
            self.close_composer_modal(window, cx);
        }
        self.toast_posted(ids, submission, window, cx);
    }

    /// "Posted · View · Undo" (or when a scheduled thread goes out, Y3); a plain note when the
    /// posts can't be taken back (immutable posts).
    fn toast_posted(&mut self, ids: Vec<PostId>, submission: &ComposerSubmission, window: &mut Window, cx: &mut Context<Self>) {
        let message = match submission.publish_at {
            Some(at) => t!("composer.schedule.done", when = format_moment(at, &TimeZone::system())).to_string(),
            None => t!("composer.posted").to_string(),
        };
        if !self.state.can_withdraw(&ids) {
            return self.toast(ToastKind::Confirmation, Notification::success(message), window, cx);
        }
        let shell = cx.entity().downgrade();
        let (view_shell, last, scheduled) = (shell.clone(), ids.last().cloned(), submission.publish_at.is_some());
        let link = ToastLink {
            label: t!("composer.posted_view").to_string(),
            on_click: Rc::new(move |window, cx| {
                let _ = view_shell.update(cx, |view, cx| view.view_posted(last.clone(), scheduled, window, cx));
            }),
        };
        let sent = submission.sent.clone();
        let on_undo = Rc::new(move |window: &mut Window, cx: &mut App| {
            let _ = shell.update(cx, |view, cx| view.undo_posted(&ids, &sent, window, cx));
        });
        undo_toast(ToastKind::Confirmation, UndoToast { message, text_size: self.theme.font_size_sm, on_undo, link: Some(link) }, window, cx);
    }

    /// View: the new post in the stream and inspector, or the scheduled posts.
    fn view_posted(&mut self, last: Option<PostId>, scheduled: bool, window: &mut Window, cx: &mut Context<Self>) {
        match last {
            Some(_) if scheduled => self.run_data_command(CommandId::ScheduledPosts, window, cx),
            Some(id) if self.state.get_post(&id).is_some() => self.reveal_post(id, window, cx),
            _ => {}
        }
    }

    /// Undo: puts `sent` back in the composer, then takes the posts `ids` back. A composer
    /// busy with other work is never overwritten; the posts then stay and the user is told.
    fn undo_posted(&mut self, ids: &[PostId], sent: &ComposerDraft, window: &mut Window, cx: &mut Context<Self>) {
        self.hand_completion_sources(cx); // D11
        if !self.composer_modal.update(cx, |panel, cx| panel.restore(sent, window, cx)) {
            return alert(Notification::warning(t!("composer.undo_busy").to_string()), window, cx);
        }
        if let Err(err) = self.state.withdraw_posts(ids) {
            failure(publish_error_message(&err), window, cx);
        }
        if self.feed.selected_thread_post_id.as_ref().is_some_and(|id| ids.contains(id)) {
            self.feed.selected_thread_post_id = None;
        }
        self.sync_stream(cx);
        cx.notify();
    }
}
