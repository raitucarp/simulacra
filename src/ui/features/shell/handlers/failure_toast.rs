//! The failed-call toast (U-13): the provider in the title, the plain message, and one action
//! button: "Open AI settings" when the fix is a key or model there, else Retry for a failed run.
//! One toast per provider: a newer failure replaces the last.

use super::super::view::AppView;
use crate::agent::LlmFailure;
use crate::ui::features::settings::SettingsTab;
use crate::ui::feedback::fixed_in_settings;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::notification::Notification;
use gpui_kit::component::{Sizable, WindowExt};
use gpui_kit::*;
use rust_i18n::t;

/// The id of the toast's action button.
const ACTION_ID: &str = "toast-ai-failure-action";

/// Notification id type for LLM failures; keyed by provider.
struct LlmFailureNotice;

/// How a failure is told: the failed run Retry asks again (if any), and whether the toast
/// shows even for a cause already told (the user asked for the run).
#[derive(Debug, Clone, Copy, Default)]
pub(super) struct FailureToast {
    pub retry: Option<u64>,
    pub forced: bool,
}

/// The toast's one button.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum ToastAction {
    Retry(u64),
    Settings,
}

impl AppView {
    /// The toast for `failure`, with Retry of failed run `retry` or "Open AI settings".
    pub(super) fn llm_failure_note(&self, failure: &LlmFailure, retry: Option<u64>, cx: &mut Context<Self>) -> Notification {
        let title = t!("simulation.llm_failed_title", provider = failure.provider.to_string()).to_string();
        let note = if failure.missing_key {
            Notification::warning(t!("simulation.llm_missing_key").to_string())
        } else {
            Notification::error(t!("simulation.llm_failed_body", error = failure.message).to_string())
        };
        let action = if fixed_in_settings(Some(failure.kind)) { Some(ToastAction::Settings) } else { retry.map(ToastAction::Retry) };
        match action {
            Some(action) => self.with_toast_action(note.title(title), failure.provider.id_str(), action, cx),
            None => note.title(title).id1::<LlmFailureNotice>(failure.provider.id_str()),
        }
    }

    /// `note`, keyed by `provider`, with `action` as its button.
    pub(super) fn with_toast_action(&self, note: Notification, provider: &'static str, action: ToastAction, cx: &mut Context<Self>) -> Notification {
        let view = cx.entity().downgrade();
        let label = match action {
            ToastAction::Retry(_) => t!("ai_failure.retry").to_string(),
            ToastAction::Settings => t!("ai_failure.open_settings").to_string(),
        };
        note.id1::<LlmFailureNotice>(provider).action(move |_, _, _| {
            let view = view.clone();
            Button::new(ACTION_ID).small().ghost().label(label.clone()).on_click(move |_, window, cx| {
                window.remove_notification1::<LlmFailureNotice>(provider, cx);
                let _ = view.update(cx, |this, cx| match action {
                    ToastAction::Retry(id) => this.retry_failed_run(id, window, cx),
                    ToastAction::Settings => this.open_settings_section(SettingsTab::AiIntelligence, window, cx),
                });
            })
        })
    }
}
