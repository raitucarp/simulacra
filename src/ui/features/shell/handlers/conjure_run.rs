//! "Agent from a description", effectful side: the gates (a key, quiet hours), the shared
//! spending path and budget, then the request on the background executor. A reply lands only
//! while its ticket is current. Without a key the sheet rolls offline from the Forge's
//! randomizers, and the tweak chips nudge the numbers they can.

use super::super::conjure_state::ConjureAsk;
use super::super::view::AppView;
use super::thinking_ai::failure_message;
use crate::agent::post_actions::{run_action_blocking, ActionJob, CancelToken};
use crate::domain::post_actions::ActionPrompt;
use crate::domain::spend::SpendEstimate;
use crate::state::forge::conjure::{gate, panel_prompt, spec_prompt, tweak_prompt};
use crate::state::forge::conjure::{Gate, PanelRequest, SpecContext, SpecRequest, SYSTEM_PROMPT};
use crate::state::forge::ForgeKind;
use crate::state::AppState;
use crate::ui::features::conjure::{tr, ConjureMode, ConjureSheet, ConjureStatus};
use gpui_kit::*;

/// Answer room for one agent's sheet, and for each member of a panel.
const SPEC_TOKENS: u32 = 3000;
const MEMBER_TOKENS: u32 = 2000;

/// Where a generated agent goes, with a fresh seed (from the app clock, so a fixed clock rolls the same agent).
pub(super) fn context(state: &AppState) -> SpecContext<'_> {
    let seed = crate::time::now().as_millisecond().unsigned_abs();
    SpecContext { kind: ForgeKind::Agent, network_id: state.active_network_id.clone(), existing: &state.user_profiles, seed }
}

fn inspiration(sheet: &ConjureSheet) -> Vec<String> {
    sheet.inspiration.iter().map(|post| post.text.clone()).collect()
}

/// The request of the prompt box and the knobs, in the sheet's mode.
pub(super) fn ask_of(sheet: &ConjureSheet, text: String) -> ConjureAsk {
    match sheet.mode {
        ConjureMode::One => ConjureAsk::Spec(SpecRequest { prompt: text, surprise: sheet.surprise, detail: sheet.detail, inspiration: inspiration(sheet) }),
        ConjureMode::Panel => ConjureAsk::Panel(PanelRequest { topic: text, size: sheet.panel_size, inspiration: inspiration(sheet) }),
    }
}

impl AppView {
    fn set_conjure_status(&mut self, status: ConjureStatus, cx: &mut Context<Self>) {
        if let Some(sheet) = self.conjure.sheet.as_mut() {
            sheet.status = status;
        }
        cx.notify();
    }

    fn conjure_text(&self, cx: &App) -> String {
        self.conjure.prompt.read(cx).value().trim().to_string()
    }

    /// "Generate": the prompt box through the gates.
    pub(super) fn generate_conjure(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let text = self.conjure_text(cx);
        let Some(sheet) = self.conjure.sheet.as_mut() else { return };
        if text.is_empty() {
            return self.set_conjure_status(ConjureStatus::Failed(tr("need_prompt")), cx);
        }
        sheet.born.clear();
        let ask = ask_of(sheet, text);
        self.send_conjure(ask, window, cx);
    }

    /// "Generate anyway" past quiet hours: the held request (or the prompt box).
    pub(super) fn generate_conjure_anyway(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.conjure.quiet_ok = true;
        match self.conjure.held.take() {
            Some(ask) => self.send_conjure(ask, window, cx),
            None => self.generate_conjure(window, cx),
        }
    }

    /// The prompt of `ask` and the answer room it needs (`None`: nothing to tweak).
    fn conjure_prompt(&self, ask: &ConjureAsk) -> Option<(String, u32)> {
        match ask {
            ConjureAsk::Spec(request) => Some((spec_prompt(request), SPEC_TOKENS)),
            ConjureAsk::Panel(request) => Some((panel_prompt(request), MEMBER_TOKENS * request.size() as u32)),
            ConjureAsk::Tweak(tweak) => self.conjure.sheet.as_ref()?.current().map(|spec| (tweak_prompt(spec, tweak), SPEC_TOKENS)),
        }
    }

    pub(super) fn send_conjure(&mut self, ask: ConjureAsk, window: &mut Window, cx: &mut Context<Self>) {
        let hour = crate::time::local_now().hour() as u32;
        match gate(self.state.llm_settings.has_api_key(), &self.state.preferences().agents, hour, self.conjure.quiet_ok) {
            Gate::Ready => {}
            blocked => {
                self.conjure.held = Some(ask);
                return self.set_conjure_status(ConjureStatus::Gated(blocked), cx);
            }
        }
        let resume = ask.clone();
        if self.confirm_spend(SpendEstimate::one(), Box::new(move |this, window, cx| this.send_conjure(resume, window, cx)), cx) {
            return;
        }
        let Some((user, tokens)) = self.conjure_prompt(&ask) else { return };
        self.conjure.cancel_running();
        let cancel = CancelToken::new();
        self.conjure.cancel = Some(cancel.clone());
        match self.thinking_job(ActionPrompt { system: SYSTEM_PROMPT.to_string(), user }, tokens, cancel) {
            Ok(job) => self.spawn_conjure(job, ask, window, cx),
            Err(failure) => self.set_conjure_status(ConjureStatus::Failed(failure_message(&failure)), cx),
        }
    }

    fn spawn_conjure(&mut self, job: ActionJob, ask: ConjureAsk, window: &mut Window, cx: &mut Context<Self>) {
        let running = if let ConjureAsk::Tweak(tweak) = &ask { Some(tweak.key()) } else { None };
        let ticket = self.conjure.ticket;
        let task = cx.background_executor().spawn(async move { run_action_blocking(&job) });
        cx.spawn_in(window, async move |this, cx| {
            let outcome = task.await;
            let _ = this.update_in(cx, |this, _, cx| this.land_conjure(ticket, ask, outcome, cx));
        })
        .detach();
        self.set_conjure_status(ConjureStatus::Running(running), cx);
    }
}
