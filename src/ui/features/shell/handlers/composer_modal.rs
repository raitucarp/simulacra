//! Composer modal handlers: opening and closing the panel and publishing its thread.

use super::super::view::AppView;
use crate::domain::post::PostKind;
use crate::state::{ThreadAnchor, ThreadDraft};
use crate::ui::features::composer::{ComposerModalEvent, ComposerModalMode, ComposerModalPanel, ComposerSubmission};
use gpui_kit::*;

impl AppView {
    /// Opens the Threads-style composer modal in the specified mode (NewThread, Reply, Quote);
    /// a window busy with other work keeps it and says so (U-01).
    pub fn open_composer_modal(
        &mut self,
        mode: ComposerModalMode,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.hand_completion_sources(cx); // D11
        self.composer_modal.update(cx, |panel, cx| panel.open(mode, window, cx));
        cx.notify();
    }

    /// Closes the composer modal and clears modal state.
    pub fn close_composer_modal(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.composer_modal.update(cx, |panel, cx| panel.close(window, cx));
        cx.notify();
    }

    /// Submits the composer modal content according to its mode (NewThread, Reply, Quote).
    pub fn submit_composer_modal(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.composer_modal.update(cx, |panel, cx| panel.submit(window, cx));
    }

    /// Publishes a submitted thread (or feeling), sealed under its lock and held for its moment
    /// when given; see [`AppView::after_publish`] for what follows.
    pub(crate) fn publish_composer_draft(
        &mut self,
        _: &Entity<ComposerModalPanel>,
        event: &ComposerModalEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let submission = match event {
            ComposerModalEvent::Submit(submission) => submission,
            ComposerModalEvent::ImageIdeas(text) => return self.open_image_ideas_for_draft(text.clone(), window, cx),
            ComposerModalEvent::TextStudio(id) => return self.open_text_studio(id.clone(), crate::ui::features::text_studio::StudioTab::Modifiers, true, window, cx), // beside the editor
            ComposerModalEvent::Draft(note) => return self.on_composer_draft(note, window, cx), // U-02
            ComposerModalEvent::Persona(pick) => return self.pick_persona(pick.clone(), window, cx), // U-60
        };
        if let ComposerModalMode::Edit(target) = &submission.mode {
            let text = submission.drafts.first().cloned().unwrap_or_default();
            if let Some(password) = submission.lock.clone() {
                return self.save_locked_edit(target.post.id.clone(), submission, password, window, cx); // X5: sealed again
            }
            if target.post.lifecycle.is_scheduled() {
                return self.save_scheduled_edit(target.post.id.clone(), (text, submission.tint), submission.publish_at, window, cx); // Y4
            }
            return self.save_post_edit(target.post.id.clone(), submission.edit.clone().unwrap_or_else(|| crate::state::PostEdit::text(text)), edit_look(submission), window, cx); // sb F2, C3, S5, V3, V10, V11
        }
        if let Some(password) = submission.lock.clone() {
            return self.publish_locked_submission(submission, password, window, cx); // X3: sealed in the background (U-05: a feeling too)
        }
        if let Some(feeling) = submission.feeling.clone() {
            return self.publish_feeling(feeling, submission, window, cx); // M2: one feeling
        }
        let (thread, anchor) = thread_from_submission(submission.clone(), self.state.preferences().writing.symbol_shorthand);
        let published = match submission.publish_at {
            Some(at) => self.state.schedule_thread(&thread, &anchor, at, crate::time::now()),
            None => self.state.submit_thread(&thread, &anchor),
        };
        self.after_publish(published, submission, window, cx);
    }

    /// Posts one feeling, at once or at its moment (U-05: the schedule used to be ignored).
    fn publish_feeling(&mut self, feeling: PostKind, submission: &ComposerSubmission, window: &mut Window, cx: &mut Context<Self>) {
        let anchor = thread_from_submission(submission.clone(), false).1;
        let posted = self.state.post_feeling(feeling.clone(), &anchor, submission.publish_at, crate::time::now()).map(|id| vec![id]);
        if posted.is_ok() {
            self.log_feeling_checkin(&feeling, cx); // M6: opt-in, into the private journal only
        }
        self.after_publish(posted, submission, window, cx);
    }
}

/// Store drafts (attachments and symbols on the first post, the tint on every post) and the anchor
/// implied by the modal mode; with `shorthand`, each post's leading markers become symbols. A
/// feeling makes one bare post of its emojis and note (what a lock seals, U-05).
pub(super) fn thread_from_submission(submission: ComposerSubmission, shorthand: bool) -> (Vec<ThreadDraft>, ThreadAnchor) {
    let ComposerSubmission { mode, drafts, link, images, files, tint, symbols, replies_to, feeling, .. } = submission;
    let anchor = match mode {
        ComposerModalMode::NewThread | ComposerModalMode::Edit(_) => ThreadAnchor::default(),
        ComposerModalMode::Reply(parent) => ThreadAnchor { reply_to: Some(parent.post.id), quote_of: None },
        ComposerModalMode::Quote(quoted) => ThreadAnchor { reply_to: None, quote_of: Some(quoted.post.id) },
    };
    if let Some(text) = feeling.as_ref().and_then(PostKind::feeling_text) {
        return (vec![ThreadDraft::text(text)], anchor);
    }
    let parents = replies_to.into_iter().chain(std::iter::repeat(None));
    let mut thread: Vec<ThreadDraft> = drafts.into_iter().zip(parents).map(|(text, reply_to)| ThreadDraft { tint, reply_to, ..ThreadDraft::text(text) }).collect(); // T4: free compose replies nest
    if let Some(first) = thread.first_mut() {
        first.link = link;
        first.image = images.first().map(|image| image.path.clone());
        first.images = images;
        first.files = files; // L12: the other files go on the first post too
        first.symbols = symbols; // S5: the picked symbols go on the first post
    }
    if shorthand {
        thread = thread.into_iter().map(ThreadDraft::with_shorthand).collect(); // S6: markers at the start of each post
    }
    (thread, anchor)
}

/// The symbols, tint, link, images and files an edit of a published post gives its new
/// version (V10, V11, L12).
fn edit_look(submission: &ComposerSubmission) -> crate::domain::data::history::PostRecord {
    let attachments = crate::domain::data::history::Attachments::new(submission.link.clone(), submission.images.clone()).with_files(submission.files.clone());
    crate::domain::data::history::PostRecord { symbols: submission.symbols.clone(), tint: submission.tint, attachments: Some(attachments), lock: None, rendering: None, mark: None, properties: None }
}
