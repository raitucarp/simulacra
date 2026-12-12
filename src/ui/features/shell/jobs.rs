//! Work that runs in the background with a pill saying how far it is (U-12, U-10): backups,
//! snapshots, checking a restore, applying an import. The UI stays usable meanwhile; the pills
//! stand at the bottom of the window until the work is done.

use super::view::AppView;
use crate::storage::archive::Progress;
use crate::ui::feedback::{job_pill, JobPill};
use gpui_kit::*;
use std::sync::Arc;
use std::time::Duration;

/// How often a running job's pill is redrawn.
const TICK: Duration = Duration::from_millis(250);

/// What a job does (one of each kind runs at a time).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JobKind {
    Backup,
    Snapshot,
    Restore,
    Import,
}

/// One running job.
pub struct Job {
    pub kind: JobKind,
    pub id: u64,
    pub title: String,
    pub progress: Arc<Progress>,
}

/// The running jobs, oldest first.
#[derive(Default)]
pub struct Jobs {
    running: Vec<Job>,
    next: u64,
}

impl Jobs {
    /// Adds a job titled `title`; its id and progress.
    pub fn start(&mut self, kind: JobKind, title: String) -> (u64, Arc<Progress>) {
        self.next += 1;
        let progress = Arc::new(Progress::default());
        self.running.push(Job { kind, id: self.next, title, progress: progress.clone() });
        (self.next, progress)
    }

    pub fn end(&mut self, id: u64) {
        self.running.retain(|job| job.id != id);
    }

    pub fn running(&self) -> &[Job] {
        &self.running
    }

    pub fn is_running(&self, kind: JobKind) -> bool {
        self.running.iter().any(|job| job.kind == kind)
    }
}

/// What a background job hands back to the UI thread.
type Done<T> = Box<dyn FnOnce(&mut AppView, T, &mut Window, &mut Context<AppView>) + 'static>;

impl AppView {
    /// Runs `work` on the background executor under a pill titled `title`; `done` gets its
    /// result on the UI thread.
    pub(super) fn run_job<T: Send + 'static>(&mut self, (kind, title): (JobKind, String), work: impl FnOnce(&Progress) -> T + Send + 'static, done: Done<T>, window: &mut Window, cx: &mut Context<Self>) {
        let (id, progress) = self.data.jobs.start(kind, title);
        let worker = progress.clone();
        let task = cx.background_executor().spawn(async move {
            let out = work(&worker);
            worker.finish();
            out
        });
        cx.spawn_in(window, async move |view, cx| {
            while !progress.is_finished() {
                cx.background_executor().timer(TICK).await;
                if view.update(cx, |_, cx| cx.notify()).is_err() {
                    return;
                }
            }
            let out = task.await;
            let _ = view.update_in(cx, |this, window, cx| {
                this.data.jobs.end(id);
                done(this, out, window, cx);
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    /// The pills of the running jobs, at the bottom of the window.
    pub(super) fn job_pills(&self) -> Option<Div> {
        let jobs = self.data.jobs.running();
        if jobs.is_empty() {
            return None;
        }
        let pills = jobs.iter().map(|job| job_pill(JobPill { key: job.id, title: job.title.clone(), fraction: job.progress.fraction() }, &self.theme));
        let theme = &self.theme;
        Some(div().absolute().bottom(theme.panel_padding).left_0().right_0().flex().flex_col().items_center().gap(theme.stack_gap).children(pills))
    }
}
