//! The one AI budget path and "Ask before spending" (sb P16, P12). Every AI action the user
//! starts calls [`AppView::confirm_spend`] first: unless the action is small (see
//! [`AskRule`]) it opens a confirm stating how many requests the action sends, about how many
//! tokens and to which model, and resumes the action once it is accepted. Every request then
//! goes through [`AppView::charge_ai_request`] (or, for agents, `charge_generation`), which
//! charges only what the session allowed and what today's budget still has room for, and
//! counts it in the usage ledger by who spent it.

use super::super::view::AppView;
use super::spend_dialog::{open_spend_dialog, SpendAsk};
use crate::agent::post_actions::ActionFailure;
use crate::agent::runtime::model_label;
use crate::domain::embedding::{estimate_tokens, BudgetLimits};
use crate::domain::post_actions::{ActionFailureKind, ActionPrompt};
use crate::domain::spend::{AskRule, SpendEstimate, UsageSource};
use gpui_kit::*;

/// Local calendar day key of the AI budget (shared with embedding requests).
const DAY_FORMAT: &str = "%Y-%m-%d";

/// The action a confirm was asked for, run once it is accepted.
pub(in crate::ui::features::shell) type SpendResume = Box<dyn FnOnce(&mut AppView, &mut Window, &mut Context<AppView>) + 'static>;

/// Today's budget key.
pub(in crate::ui::features::shell) fn budget_day() -> String {
    crate::time::local_now().strftime(DAY_FORMAT).to_string()
}

impl AppView {
    /// Whether the action of `estimate` waits for a confirm. When it does (true), the confirm
    /// opens and `resume` runs once it is accepted, so the caller stops; otherwise it goes on.
    pub(in crate::ui::features::shell) fn confirm_spend(&mut self, estimate: SpendEstimate, resume: SpendResume, cx: &mut Context<Self>) -> bool {
        self.confirm_spend_or(estimate, resume, None, cx)
    }

    /// When to ask, from the preferences and what today's budget has left.
    fn ask_rule(&self) -> AskRule {
        let ai = &self.state.preferences().ai;
        AskRule { ask: ai.ask_before_spending, quiet_up_to: ai.quiet_requests, left: self.requests_left() }
    }

    /// [`Self::confirm_spend`] for an action already shown as running: `decline` runs when the
    /// confirm closes without sending, so it can stand down.
    pub(in crate::ui::features::shell) fn confirm_spend_or(&mut self, estimate: SpendEstimate, resume: SpendResume, decline: Option<SpendResume>, cx: &mut Context<Self>) -> bool {
        let rule = self.ask_rule();
        if !self.spend.consent.must_ask(rule, &estimate) {
            self.spend.consent = self.spend.consent.proceeding(&estimate);
            return false;
        }
        if !self.spend.asking {
            self.spend.asking = true;
            let estimate = if estimate.model.is_empty() { estimate.with_model(model_label(&self.state.llm_settings)) } else { estimate };
            let ask = SpendAsk { estimate, left: rule.left, gap: self.theme.stack_gap, resume, decline };
            let (view, handle) = (cx.entity().downgrade(), self.spend.window);
            cx.defer(move |cx| {
                let _ = handle.update(cx, |_, window, cx| open_spend_dialog(view, ask, window, cx));
            });
        }
        true
    }

    /// The confirm was accepted: the session allows `estimate` and the action runs.
    pub(in crate::ui::features::shell) fn accept_spend(&mut self, estimate: &SpendEstimate, remember: bool, resume: SpendResume, window: &mut Window, cx: &mut Context<Self>) {
        self.spend.asking = false;
        self.spend.consent = self.spend.consent.granted(estimate, remember);
        resume(self, window, cx);
        cx.notify();
    }

    /// The confirm closed; `declined` is set when it closed without sending.
    pub(in crate::ui::features::shell) fn close_spend(&mut self, declined: Option<SpendResume>, window: &mut Window, cx: &mut Context<Self>) {
        self.spend.asking = false;
        if let Some(decline) = declined {
            decline(self, window, cx);
        }
    }

    /// Requests today's budget still allows (`None` without a daily limit).
    pub(in crate::ui::features::shell) fn requests_left(&self) -> Option<u32> {
        let cap = BudgetLimits::from_prefs(&self.state.preferences().ai).daily_requests;
        (cap > 0).then(|| cap.saturating_sub(self.semantic.usage.on(&budget_day()).requests))
    }

    /// Charges one request of `prompt` (with an answer of up to `answer_tokens`) to today's AI
    /// budget for the tools, after "Ask before spending" allowed it.
    pub(in crate::ui::features::shell) fn charge_ai_request(&mut self, prompt: &ActionPrompt, answer_tokens: u32) -> Result<(), ActionFailure> {
        self.charge_ai_request_as(UsageSource::Tools, prompt, answer_tokens)
    }

    /// [`Self::charge_ai_request`], counted for `source` (an agent's Arena call is its own).
    pub(in crate::ui::features::shell) fn charge_ai_request_as(&mut self, source: UsageSource, prompt: &ActionPrompt, answer_tokens: u32) -> Result<(), ActionFailure> {
        if !self.spend.consent.allows(self.state.preferences().ai.ask_before_spending) {
            return Err(ActionFailure::local(ActionFailureKind::Unapproved));
        }
        let tokens = estimate_tokens([prompt.system.as_str(), prompt.user.as_str()]).saturating_add(answer_tokens);
        if !self.budget_allows(1, tokens) {
            return Err(ActionFailure::local(ActionFailureKind::Budget));
        }
        self.record_spend(source, 1, tokens);
        self.spend.consent = self.spend.consent.spent();
        Ok(())
    }

    /// Whether today's budget has room for `requests` more requests of `tokens` tokens.
    pub(in crate::ui::features::shell) fn budget_allows(&self, requests: u32, tokens: u32) -> bool {
        self.semantic.usage.allows(BudgetLimits::from_prefs(&self.state.preferences().ai), &budget_day(), requests, tokens)
    }

    /// Counts `requests` and `tokens` for `source` today: against the budget, in the ledger,
    /// and in the vault.
    pub(in crate::ui::features::shell) fn record_spend(&mut self, source: UsageSource, requests: u32, tokens: u32) {
        let today = budget_day();
        self.semantic.usage = self.semantic.usage.recorded(&today, requests, tokens);
        self.spend.ledger.record(&today, source.clone(), requests, tokens);
        if let Some(vault) = self.state.db.as_ref() {
            let _ = vault.save_embedding_usage(&self.semantic.usage);
            let _ = vault.add_ai_usage(today, source, requests, tokens);
        }
    }
}
