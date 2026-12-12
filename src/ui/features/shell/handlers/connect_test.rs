//! "Test connection" (P13, U-21): one tiny request to the model set in Settings › AI & Models,
//! from the tour's "Connect a model" step or the title bar's status chip. It is asked and
//! charged like any other request (P12: the spend confirm, today's budget, the usage ledger).
//! The answer shows in the tour; outside it, a toast says how it went. A failure becomes the
//! Last AI error, so the status chip reads "AI failing" until a call succeeds.

use super::super::scheduler_state::LastAiError;
use super::super::view::AppView;
use super::thinking_ai::failure_message;
use crate::agent::post_actions::{run_action_blocking, ActionFailure, CancelToken};
use crate::agent::runtime::{model_label, GLOBAL_GATE_KEY};
use crate::agent::schedule::FailureCause;
use crate::agent::LlmFailure;
use crate::domain::embedding::estimate_tokens;
use crate::domain::post_actions::ActionPrompt;
use crate::domain::preferences::ToastKind;
use crate::domain::spend::SpendEstimate;
use crate::ui::features::onboarding::ConnectTest;
use gpui_kit::component::notification::Notification;
use gpui_kit::*;
use jiff::Timestamp;
use rust_i18n::t;

const SYSTEM: &str = "You are checking that a connection works.";
const PROMPT: &str = "Reply with one word: ready.";
/// Room for the one-word answer (thinking models spend some before they answer).
const ANSWER_TOKENS: u32 = 64;

fn test_prompt() -> ActionPrompt {
    ActionPrompt { system: SYSTEM.to_string(), user: PROMPT.to_string() }
}

impl AppView {
    /// Starts the test, after the spend confirm when it asks.
    pub(crate) fn test_ai_connection(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.guides.connect_test == ConnectTest::Testing {
            return;
        }
        let tokens = estimate_tokens([SYSTEM, PROMPT]).saturating_add(ANSWER_TOKENS);
        let estimate = SpendEstimate::one().with_tokens(tokens).with_model(model_label(&self.state.llm_settings));
        if !self.confirm_spend(estimate, Box::new(|this, window, cx| this.send_connection_test(window, cx)), cx) {
            self.send_connection_test(window, cx);
        }
    }

    /// Sends the test request on the background executor.
    fn send_connection_test(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let job = match self.thinking_job(test_prompt(), ANSWER_TOKENS, CancelToken::new()) {
            Ok(job) => job,
            Err(failure) => return self.finish_connection_test(Err(failure), window, cx),
        };
        self.guides.connect_test = ConnectTest::Testing;
        cx.notify();
        let task = cx.background_executor().spawn(async move { run_action_blocking(&job) });
        cx.spawn_in(window, async move |this, cx| {
            let outcome = task.await;
            let _ = this.update_in(cx, |this, window, cx| this.finish_connection_test(outcome.map(|_| ()), window, cx));
        })
        .detach();
    }

    /// Keeps the outcome for the tour, and tells it in a toast when the tour is not open.
    fn finish_connection_test(&mut self, outcome: Result<(), ActionFailure>, window: &mut Window, cx: &mut Context<Self>) {
        let toast = !self.chrome.is_onboarding_open;
        match outcome {
            Ok(()) => {
                self.scheduler.failures.reset(GLOBAL_GATE_KEY);
                self.guides.connect_test = ConnectTest::Passed;
                let text = t!("connect.test_passed", model = model_label(&self.state.llm_settings)).to_string();
                if toast {
                    crate::ui::feedback::show(ToastKind::Notice, Notification::success(text), window, cx);
                }
            }
            Err(failure) => {
                let reason = failure_message(&failure);
                self.remember_test_failure(&failure);
                self.guides.connect_test = ConnectTest::Failed(reason.clone());
                if toast {
                    crate::ui::feedback::failure(t!("connect.test_failed", reason = reason).to_string(), window, cx);
                }
            }
        }
        cx.notify();
    }

    /// A failed test is the Last AI error, and agents on the global model back off.
    fn remember_test_failure(&mut self, failure: &ActionFailure) {
        if failure.detail.is_empty() {
            return; // a local reason (no key, today's budget): the model was never asked
        }
        let settings = &self.state.llm_settings;
        let llm = LlmFailure::new(settings.provider, &failure.detail, &settings.api_key, !settings.has_api_key()).with_model(&settings.model);
        let llm = LlmFailure { kind: failure.kind, ..llm };
        self.scheduler.failures.gate_mut(GLOBAL_GATE_KEY).record_failure(FailureCause::of(&llm), Timestamp::now());
        self.scheduler.last_error = Some(LastAiError { failure: llm, at: Timestamp::now() });
    }
}
