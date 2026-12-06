//! Publishing: the open publication read into a book at its next version, written in a
//! format, saved where the user chooses (a file, a folder, a git repository or GitHub Pages)
//! and recorded as a release. A git or GitHub Pages publish waits for an explicit confirm;
//! the writing and git run off the UI thread.

use super::view::AppView;
use crate::domain::data::export::slug;
use crate::domain::preferences::ToastKind;
use crate::domain::publish::{write, FormatKey, PubFile, TargetKind};
use crate::domain::PostId;
use gpui_kit::component::notification::Notification;
use gpui_kit::component::WindowExt;
use gpui_kit::*;
use jiff::Timestamp;
use rust_i18n::t;
use std::path::PathBuf;

/// One publish ready to run once its place is known.
#[derive(Clone)]
pub(super) struct PublishJob {
    pub id: PostId,
    pub format: FormatKey,
    pub target: TargetKind,
    pub files: Vec<PubFile>,
    pub slug: String,
    pub message: String,
    /// Where it goes (a file, a folder or a repository); `None` until chosen.
    pub place: Option<PathBuf>,
}

impl PublishJob {
    /// Writes and (online) commits and pushes; the place recorded.
    fn run(&self, staging: PathBuf) -> Result<String, String> {
        let place = self.place.clone().ok_or_else(|| "no place".to_string())?;
        match self.target {
            TargetKind::Folder if self.format.is_folder() => crate::storage::publish::write_files(&place, &self.files).map(drop)?,
            TargetKind::Folder => crate::storage::publish::write_single(&place, &self.files)?,
            TargetKind::Git => crate::storage::publish::to_git(&place, &self.slug, &self.files, &self.message)?,
            TargetKind::GitHubPages => drop(crate::storage::publish::to_pages(&place, &staging, &self.files, &self.message)?),
        }
        Ok(place.to_string_lossy().into_owned())
    }
}

/// Asks where `job` goes: a file to save, else a folder (a repository online).
async fn choose_place(job: &PublishJob) -> Option<PathBuf> {
    let dialog = rfd::AsyncFileDialog::new().set_title(t!("publish.choose_place").to_string());
    if job.target == TargetKind::Folder && !job.format.is_folder() {
        let name = format!("{}.{}", job.slug, job.format.extension());
        return dialog.set_file_name(name).save_file().await.map(|file| file.path().to_path_buf());
    }
    let folder = dialog.pick_folder().await?.path().to_path_buf();
    Some(if job.target == TargetKind::Folder { folder.join(&job.slug) } else { folder })
}

impl AppView {
    /// The open publication's job as `format` to `target` (its files written now).
    fn publish_job(&self, format: FormatKey, target: TargetKind) -> Option<PublishJob> {
        let id = self.publish.open.clone()?;
        let spec = self.state.publications.spec(&id)?;
        let version = spec.next_version(&spec.snapshot(&|post| self.state.shown_version(post)));
        let mut book = self.state.publication_book(&id, version, Timestamp::now())?;
        book.cover = spec.meta.cover.as_deref().and_then(super::publish_entry::cover_of);
        let message = t!("publish.commit_message", title = book.meta.title.clone(), version = version.to_string()).to_string();
        Some(PublishJob { files: write(&book, format), slug: slug(&book.meta.title), id, format, target, message, place: None })
    }

    /// Publishes the open publication as `format` to `target`, at `place` when it is known.
    pub(super) fn start_publish(&mut self, format: FormatKey, target: TargetKind, place: Option<PathBuf>, window: &mut Window, cx: &mut Context<Self>) {
        let Some(mut job) = self.publish_job(format, target) else { return };
        if job.files.is_empty() {
            return self.toast(ToastKind::Confirmation, Notification::warning(t!("publish.nothing").to_string()), window, cx);
        }
        cx.spawn_in(window, async move |view, cx| {
            job.place = match place {
                Some(place) => Some(place),
                None => choose_place(&job).await,
            };
            if job.place.is_none() {
                return;
            }
            let _ = view.update_in(cx, |view, window, cx| view.confirm_publish(job, window, cx));
        }).detach();
    }

    /// Publishes release `index` again: its format, to its place.
    pub(super) fn republish(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(release) = self.publish.open.as_ref().and_then(|id| self.state.publications.spec(id)).and_then(|spec| spec.releases.get(index)).cloned() else { return };
        self.start_publish(release.format, release.target, Some(PathBuf::from(release.place)), window, cx);
    }

    /// Runs `job` at once offline; online, only after the user confirms where it goes.
    fn confirm_publish(&mut self, job: PublishJob, window: &mut Window, cx: &mut Context<Self>) {
        if !job.target.is_online() {
            return self.run_publish(job, window, cx);
        }
        let entity = cx.entity();
        let place = job.place.as_ref().map(|p| p.to_string_lossy().into_owned()).unwrap_or_default();
        let key = if job.target == TargetKind::GitHubPages { "publish.confirm.pages" } else { "publish.confirm.git" };
        window.open_alert_dialog(cx, move |alert, _, _| {
            let (job, entity) = (job.clone(), entity.clone());
            alert.confirm().title(t!("publish.confirm.title").to_string()).description(t!(key, place = place.clone()).to_string()).ok_text(t!("publish.confirm.ok").to_string()).cancel_text(t!("publish.meta.cancel").to_string()).on_ok(move |_, window, cx| {
                entity.update(cx, |this, cx| this.run_publish(job.clone(), window, cx));
                true
            })
        });
    }

    fn run_publish(&mut self, job: PublishJob, window: &mut Window, cx: &mut Context<Self>) {
        let staging = crate::storage::db::Database::prepare_default_path().parent().map(|dir| dir.join("publish").join(job.id.as_str())).unwrap_or_else(|| std::env::temp_dir().join("simulacra-publish"));
        let worker = job.clone();
        let task = cx.background_executor().spawn(async move { worker.run(staging) });
        self.toast(ToastKind::Confirmation, Notification::info(t!("publish.working").to_string()), window, cx);
        cx.spawn_in(window, async move |view, cx| {
            let outcome = task.await;
            let _ = view.update_in(cx, |view, window, cx| view.published(job, outcome, window, cx));
        }).detach();
    }

    fn published(&mut self, job: PublishJob, outcome: Result<String, String>, window: &mut Window, cx: &mut Context<Self>) {
        let place = match outcome {
            Ok(place) => place,
            Err(error) => return self.toast(ToastKind::Confirmation, Notification::error(t!("publish.failed", error = error).to_string()), window, cx),
        };
        match self.state.record_release(&job.id, job.target, job.format, &place, Timestamp::now()) {
            Ok(version) => self.toast(ToastKind::Confirmation, Notification::success(t!("publish.done", version = version.to_string(), place = place.clone()).to_string()), window, cx),
            Err(error) => self.toast(ToastKind::Confirmation, Notification::error(error.to_string()), window, cx),
        }
        if job.format == FormatKey::Print {
            let _ = crate::media::files::open_file(std::path::Path::new(&place)); // the system's viewer prints it
        }
        cx.notify();
    }
}
