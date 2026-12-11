//! Opening and closing the writing window. Every way in (New thread, Reply, Quote, Edit, a
//! prefilled draft from the journal, a tension or a frame) goes through [`ComposerModalPanel::open`],
//! which never clears a window that holds work (U-01): it goes back to that work and says why
//! nothing else opened.

use super::super::modal::ComposerModalMode;
use super::ComposerModalPanel;
use crate::domain::preferences::ToastKind;
use crate::ui::feedback::show;
use gpui_kit::component::notification::Notification;
use gpui_kit::*;
use rust_i18n::t;

impl ComposerModalPanel {
    pub fn is_open(&self) -> bool {
        self.is_open
    }

    /// Whether the window is open with something written, attached or picked in it.
    pub fn is_busy(&self, cx: &App) -> bool {
        self.is_open && self.has_changes(cx)
    }

    /// Opens the modal in `mode` with a single empty, focused draft. While it is busy it goes
    /// back to the work instead, says so, and returns `false`.
    pub fn open(&mut self, mode: ComposerModalMode, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.is_busy(cx) {
            self.focus_open(window, cx);
            show(ToastKind::Notice, Notification::warning(t!("composer.busy").to_string()), window, cx);
            return false;
        }
        self.settle_draft(false, cx); // an untouched window held nothing to keep
        self.mode = mode;
        self.is_open = true;
        self.clear(window, cx);
        self.focus_draft(0, window, cx);
        cx.emit(super::ComposerModalEvent::Draft(super::DraftNote::Opened(self.draft_place()))); // U-02: a kept draft is offered back
        cx.notify();
        true
    }

    /// Closes the modal and clears its drafts, forgetting the kept draft (U-02: it was posted,
    /// discarded, or held nothing).
    pub fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.close_keeping(false, window, cx);
    }

    /// Closes the modal; with `keep` ("Save draft") its thread stays kept for next time.
    pub(super) fn close_keeping(&mut self, keep: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.settle_draft(keep, cx);
        self.is_open = false;
        self.clear(window, cx);
        cx.notify();
    }

    /// Takes the per-post limit (Settings › Writing › Post length, as the store allows it).
    pub fn set_post_limit(&mut self, limit: usize, cx: &mut Context<Self>) {
        if self.limit != limit {
            self.limit = limit;
            cx.notify();
        }
    }

    /// The per-post limit in force.
    pub(super) fn post_limit(&self) -> usize {
        self.limit
    }

    /// Opens the modal in `mode` with `text` in its first post (sb E3: "Turn into a post").
    pub fn open_with_text(&mut self, mode: ComposerModalMode, text: String, window: &mut Window, cx: &mut Context<Self>) {
        if self.open(mode, window, cx) {
            self.prefill(&text, window, cx);
        }
    }

    /// Puts `text` into the first post (a composer opened prefilled, sb E2).
    fn prefill(&mut self, text: &str, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(first) = self.drafts.first() {
            first.input.update(cx, |state, cx| state.set_value(text.to_string(), window, cx));
        }
        self.mark_pristine(cx); // U-01: the given text is where it starts
        cx.notify();
    }
}
