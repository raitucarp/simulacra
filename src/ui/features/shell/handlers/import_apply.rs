//! Applying an import without freezing the window (U-10): the sheet closes at once (the next
//! queued file opens), the original is kept off the UI thread, the document is stored, and the
//! posts, when asked for, go out a step per frame under a pill. Then an Undo toast takes the
//! whole import back; "Undo import" on the document does the same later.

use super::super::jobs::JobKind;
use super::super::view::AppView;
use crate::domain::preferences::ToastKind;
use crate::domain::Post;
use crate::import::apply::{keep_file, ImportOutcome, ImportRequest, Kept};
use crate::state::{FeedTab, NavigationTab};
use crate::storage::archive::Progress;
use crate::ui::feedback::{undo_toast, ToastLink, UndoToast};
use gpui_kit::component::notification::Notification;
use gpui_kit::*;
use rust_i18n::t;
use std::rc::Rc;
use std::time::Duration;

/// Posts published per step; one step per frame keeps the window answering.
const POSTS_PER_STEP: usize = 50;
/// The pause between steps (about one frame).
const STEP_PAUSE: Duration = Duration::from_millis(16);

impl AppView {
    /// Runs `request` in the background: keeps the original, then stores and publishes.
    pub(super) fn run_import(&mut self, request: ImportRequest, window: &mut Window, cx: &mut Context<Self>) {
        let (media_dir, import) = (self.state.media_dir(), self.state.preferences().import.clone());
        let original = request.original.clone().filter(|_| import.keep_original);
        let title = t!("jobs.import", title = request.entry.title.as_str()).to_string();
        let work = move |_: &Progress| -> Kept { original.map(|file| keep_file(&media_dir, &file, import.max_file_mb)) };
        let done = Box::new(move |this: &mut Self, kept: Kept, window: &mut Window, cx: &mut Context<Self>| this.store_import(&request, kept, window, cx));
        self.run_job((JobKind::Import, title), work, done, window, cx);
    }

    fn store_import(&mut self, request: &ImportRequest, kept: Kept, window: &mut Window, cx: &mut Context<Self>) {
        match self.state.stage_import(request, kept) {
            Ok((outcome, posts)) => self.publish_import(outcome, posts, window, cx),
            Err(err) => crate::ui::feedback::failure(t!("import.apply_failed", reason = err.to_string()).to_string(), window, cx),
        }
    }

    /// Publishes `posts` a step at a time; stops when the document was taken back meanwhile.
    fn publish_import(&mut self, outcome: ImportOutcome, mut posts: Vec<Post>, window: &mut Window, cx: &mut Context<Self>) {
        if posts.is_empty() {
            return self.import_done(outcome, window, cx);
        }
        let title = t!("jobs.import_posts", title = outcome.title.as_str()).to_string();
        let (id, progress) = self.data.jobs.start(JobKind::Import, title);
        progress.start(posts.len() as u64);
        cx.spawn_in(window, async move |view, cx| {
            let mut published = 0;
            while !posts.is_empty() {
                let step: Vec<Post> = posts.drain(..posts.len().min(POSTS_PER_STEP)).collect();
                let size = step.len() as u64;
                let doc = outcome.document_id.clone();
                let sent = view.update(cx, |this, cx| {
                    cx.notify();
                    this.state.documents.iter().any(|d| d.id == doc).then(|| this.state.publish_batch(step))
                });
                let Ok(Some(Ok(count))) = sent else { break };
                published += count;
                progress.advance(size);
                cx.background_executor().timer(STEP_PAUSE).await;
            }
            let _ = view.update_in(cx, |this, window, cx| {
                this.data.jobs.end(id);
                this.import_done(ImportOutcome { posts: published, ..outcome }, window, cx);
            });
        })
        .detach();
    }

    /// "Imported …" with Undo and a way to look at it; a warning when the original was not kept.
    fn import_done(&mut self, done: ImportOutcome, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(reason) = done.original_error.clone() {
            crate::ui::feedback::alert(Notification::warning(t!("import.original_not_kept", reason = reason).to_string()), window, cx);
        }
        let message = match done.posts {
            0 => t!("import.done_vault", title = done.title.as_str()),
            posts => t!("import.done_posts", title = done.title.as_str(), posts = posts),
        };
        let shell = cx.entity().downgrade();
        let (look, doc, posts) = (shell.clone(), done.document_id.clone(), done.posts);
        let link = ToastLink {
            label: if posts > 0 { t!("import.view_posts") } else { t!("import.view_document") }.to_string(),
            on_click: Rc::new(move |window, cx| {
                let _ = look.update(cx, |view, cx| view.look_at_import(&doc, posts > 0, window, cx));
            }),
        };
        let doc = done.document_id;
        let on_undo = Rc::new(move |window: &mut Window, cx: &mut App| {
            let _ = shell.update(cx, |view, cx| view.undo_import(&doc, window, cx));
        });
        undo_toast(ToastKind::Confirmation, UndoToast { message: message.to_string(), text_size: self.theme.font_size_sm, on_undo, link: Some(link) }, window, cx);
        cx.notify();
    }

    /// The imported posts in the timeline, or the document in the vault.
    fn look_at_import(&mut self, doc: &str, posts: bool, window: &mut Window, cx: &mut Context<Self>) {
        if !posts {
            return self.open_vault_document(doc, window, cx);
        }
        self.feed.feed_tab = FeedTab::ForYou;
        self.select_nav(NavigationTab::Timeline, window, cx);
    }

    /// Takes import `doc` back: its posts, the document and the kept original.
    pub(crate) fn undo_import(&mut self, doc: &str, window: &mut Window, cx: &mut Context<Self>) {
        match self.state.undo_import(doc) {
            Ok(posts) => self.toast(ToastKind::Confirmation, Notification::success(t!("import.undone", posts = posts).to_string()), window, cx),
            Err(err) => crate::ui::feedback::failure(t!("import.undo_failed", reason = err.to_string()).to_string(), window, cx),
        }
        if self.feed.selected_thread_post_id.as_ref().is_some_and(|id| self.state.get_post(id).is_none()) {
            self.feed.selected_thread_post_id = None;
        }
        self.push_vault_data(cx);
        cx.notify();
    }
}
