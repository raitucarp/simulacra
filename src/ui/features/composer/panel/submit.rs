//! Whether the thread can go, and handing it to the host. While the feeling bar is open only
//! the feeling goes (M2), but under the same lock and schedule as a thread would (U-05); the
//! tint and the attachments stay with the draft. Otherwise nothing goes while an attachment is
//! still being read in, nor with a typed image path that finds no file (U-06).

use super::super::consts::{PATH_QUOTE_DOUBLE, PATH_QUOTE_SINGLE};
use super::{ComposerModalEvent, ComposerModalPanel, ComposerSubmission};
use crate::domain::ThreadProblem;
use gpui_kit::*;
use rust_i18n::t;
use std::path::Path;

impl ComposerModalPanel {
    /// Whether the main button is live, given the thread's first `problem`.
    pub(super) fn can_post(&self, problem: Option<ThreadProblem>, cx: &App) -> bool {
        let options_ready = !matches!(self.schedule_choice(cx), Some(Err(_))) && !self.lock_blocks(cx);
        if self.feeling.open {
            return options_ready && matches!(self.feeling_choice(cx), Some(Ok(_)));
        }
        problem.is_none() && self.pending_attachments() == 0 && options_ready
    }

    /// Why the button waits while attachments are read in; `None` once they are all in.
    pub(super) fn pending_notice(&self) -> Option<String> {
        (!self.feeling.open && self.pending_attachments() > 0).then(|| t!("composer.attachments_pending").to_string())
    }

    /// Emits the thread for publishing (or scheduling, Y3), or the feeling (M2), or re-renders
    /// to explain why it cannot be posted.
    pub fn submit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let problem = self.submit_problem(cx);
        if !self.can_post(problem, cx) {
            return cx.notify();
        }
        if !self.feeling.open && self.typed_image_missing(cx) {
            self.error = Some(t!("composer.image_path_missing").to_string());
            return cx.notify();
        }
        let sent = Box::new(self.capture(cx)); // U-42: what Undo puts back
        let feeling = self.feeling_choice(cx).and_then(Result::ok);
        let publish_at = self.schedule_choice(cx).and_then(Result::ok);
        let lock = self.take_lock_password(window, cx); // X3: read once, the fields emptied
        let link_val = self.link_input.read(cx).value().to_string();
        let link = (!link_val.trim().is_empty()).then(|| link_val.trim().to_string());
        let (images, drafts, mode) = (self.image_attachments(cx), self.draft_texts(cx), self.mode.clone());
        cx.emit(ComposerModalEvent::Submit(ComposerSubmission { mode, drafts, link, images, files: self.files.attached.clone(), tint: self.tint, publish_at, symbols: self.symbols.chosen.clone(), edit: self.version_edit(cx), replies_to: self.free_parents(cx), lock, feeling, sent }));
    }

    /// The typed image path, unquoted and trimmed.
    fn typed_path(&self, cx: &App) -> String {
        self.image_input.read(cx).value().trim().trim_matches(PATH_QUOTE_DOUBLE).trim_matches(PATH_QUOTE_SINGLE).to_string()
    }

    /// A typed image path that points to an existing file.
    pub(super) fn typed_image(&self, cx: &App) -> Option<String> {
        let typed = self.typed_path(cx);
        (!typed.is_empty() && Path::new(&typed).exists()).then_some(typed)
    }

    /// Whether a path is typed that finds no file (it used to be left out without a word).
    pub(super) fn typed_image_missing(&self, cx: &App) -> bool {
        !self.typed_path(cx).is_empty() && self.typed_image(cx).is_none()
    }
}
