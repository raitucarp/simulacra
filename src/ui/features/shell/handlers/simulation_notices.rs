//! User-facing toasts for generation failures (LLM errors and worker failures).
//!
//! Nothing is posted when a model call fails (U-13): the run is shown as failed where its post
//! would have been, and these toasts say why. They stay until closed and can't be silenced
//! ([`crate::ui::feedback::alert`]); each carries Retry or "Open AI settings" (see
//! `failure_toast`). Messages are already redacted by [`LlmFailure`]. A cause the scheduler
//! keeps hitting is told once until the settings change or a call succeeds, unless the user
//! asked for the run.

use super::super::scheduler_state::LastAiError;
use super::super::view::AppView;
use super::failure_toast::{FailureToast, ToastAction};
use crate::agent::runtime::GLOBAL_GATE_KEY;
use crate::agent::schedule::FailureCause;
use crate::agent::LlmFailure;
use crate::error::AppError;
use gpui_kit::component::notification::Notification;
use gpui_kit::*;
use jiff::Timestamp;
use rust_i18n::t;

/// Notification id type for simulation worker failures.
struct WorkerFailureNotice;

/// Notification id type for vault (SQLite) write failures.
struct StorageFailureNotice;

impl AppView {
    /// Records `failure` against the engine `gate_key` (its agents back off) and as the last AI
    /// error, logs it and shows it as a toast: the first time its cause is seen since the last
    /// reset, or whenever `toast.forced` (the user asked for the run).
    pub(super) fn report_llm_failure(&mut self, gate_key: &str, failure: LlmFailure, toast: FailureToast, window: &mut Window, cx: &mut Context<Self>) {
        let first = self.scheduler.failures.gate_mut(gate_key).record_failure(FailureCause::of(&failure), Timestamp::now());
        eprintln!("simulacra: {} request failed: {}", failure.provider, failure.message);
        if first || toast.forced {
            let note = self.llm_failure_note(&failure, toast.retry, cx);
            crate::ui::feedback::alert(note, window, cx);
        }
        self.scheduler.last_error = Some(LastAiError { failure, at: Timestamp::now() });
    }

    /// Tells the user, once, that autonomous posting waits for an API key.
    pub(super) fn report_scheduler_needs_key(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let provider = self.state.llm_settings.provider;
        if !self.scheduler.failures.gate_mut(GLOBAL_GATE_KEY).notice(FailureCause::missing_key(provider)) {
            return;
        }
        let title = t!("scheduler.paused_title").to_string();
        let body = t!("scheduler.paused_no_key", provider = provider.to_string()).to_string();
        eprintln!("simulacra: {title}: {body}");
        let note = self.with_toast_action(Notification::warning(body.clone()).title(title), provider.id_str(), ToastAction::Settings, cx);
        crate::ui::feedback::alert(note, window, cx);
        let failure = LlmFailure::new(provider, &body, "", true).with_model(&self.state.llm_settings.model);
        self.scheduler.last_error = Some(LastAiError { failure, at: Timestamp::now() });
    }

    /// Forgets every shown failure notice and backoff (settings or credentials changed), so
    /// the next failure is reported again.
    pub(super) fn reset_llm_failures(&mut self) {
        self.scheduler.failures.reset_all();
    }

    /// Shows a toast when the background simulation worker could not run at all.
    pub(super) fn report_worker_failure(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let message = t!("simulation.worker_failed").to_string();
        eprintln!("simulacra: {message}");
        crate::ui::feedback::alert(Notification::error(message).id::<WorkerFailureNotice>(), window, cx);
    }

    /// Logs a failed vault write and shows it as a toast.
    pub(crate) fn report_storage_failure(&mut self, err: &AppError, window: &mut Window, cx: &mut Context<Self>) {
        let message = t!("storage.write_failed", error = err.to_string()).to_string();
        eprintln!("simulacra: {message}");
        crate::ui::feedback::alert(Notification::error(message).id::<StorageFailureNotice>(), window, cx);
    }
}
