//! "Agent from a description": a reply landing in the sheet, the offline roll and the tweak
//! chips (to the model with a key, nudged in place without one).

use super::super::conjure_state::ConjureAsk;
use super::super::view::AppView;
use super::conjure_run::{ask_of, context};
use super::thinking_ai::failure_message;
use crate::agent::post_actions::ActionFailure;
use crate::domain::post_actions::ActionFailureKind;
use crate::state::forge::conjure::{fallback_panel, fallback_spec, panel_from_reply, spec_from_reply, tweak_from_reply, tweak_offline, AgentSpec, SpecContext, Tweak};
use crate::state::forge::describe::ParseError;
use crate::ui::features::conjure::{tr, ConjureSheet, ConjureStatus};
use gpui_kit::*;

/// Puts a tweaked spec in place of the current preview and marks what changed.
fn replace_current(sheet: &mut ConjureSheet, (spec, changed): (AgentSpec, Vec<String>)) {
    if let Some(slot) = sheet.current_mut() {
        *slot = spec;
    }
    sheet.changed = changed;
}

/// A whole new preview (one agent or a panel): nothing is "changed", nothing offline.
fn fresh(sheet: &mut ConjureSheet, spec: Option<AgentSpec>, panel: Vec<AgentSpec>) {
    (sheet.spec, sheet.panel, sheet.selected) = (spec, panel, 0);
    sheet.changed.clear();
    sheet.offline = false;
}

/// The reply of `ask` applied to `sheet`.
fn apply_reply(sheet: &mut ConjureSheet, ask: ConjureAsk, raw: &str, ctx: &SpecContext<'_>) -> Result<(), ParseError> {
    match ask {
        ConjureAsk::Spec(_) => spec_from_reply(raw, ctx).map(|spec| fresh(sheet, Some(spec), Vec::new())),
        ConjureAsk::Panel(request) => panel_from_reply(raw, &request, ctx).map(|panel| fresh(sheet, None, panel)),
        ConjureAsk::Tweak(tweak) => match sheet.current().map(|spec| tweak_from_reply(spec, &tweak, raw, ctx)) {
            Some(result) => result.map(|tweaked| replace_current(sheet, tweaked)),
            None => Ok(()),
        },
    }
}

impl AppView {
    /// A reply for `ticket`: the preview, the panel or the tweaked fields; dropped when stale.
    pub(super) fn land_conjure(&mut self, ticket: u64, ask: ConjureAsk, outcome: Result<String, ActionFailure>, cx: &mut Context<Self>) {
        if ticket != self.conjure.ticket {
            return;
        }
        self.conjure.cancel = None;
        let ctx = context(&self.state);
        let Some(sheet) = self.conjure.sheet.as_mut() else { return };
        sheet.status = match outcome {
            Ok(raw) => match apply_reply(sheet, ask, &raw, &ctx) {
                Ok(()) => ConjureStatus::Idle,
                Err(_) => ConjureStatus::Failed(tr("failed")),
            },
            Err(failure) if failure.kind == ActionFailureKind::Cancelled => ConjureStatus::Idle,
            Err(failure) => ConjureStatus::Failed(failure_message(&failure)),
        };
        cx.notify();
    }

    /// "Roll at random": a coherent agent (or panel) from the Forge's randomizers, offline.
    pub(super) fn roll_conjure(&mut self, cx: &mut Context<Self>) {
        self.conjure.cancel_running();
        let text = self.conjure.prompt.read(cx).value().trim().to_string();
        let ctx = context(&self.state);
        let Some(sheet) = self.conjure.sheet.as_mut() else { return };
        match ask_of(sheet, text) {
            ConjureAsk::Panel(request) => fresh(sheet, None, fallback_panel(&request, &ctx)),
            ConjureAsk::Spec(request) => fresh(sheet, Some(fallback_spec(&request, sheet.example, &ctx)), Vec::new()),
            ConjureAsk::Tweak(_) => {}
        }
        (sheet.offline, sheet.status) = (true, ConjureStatus::Idle);
        sheet.born.clear();
    }

    /// A tweak chip: only the touched fields, from the model, or nudged offline without a key.
    pub(super) fn tweak_conjure(&mut self, tweak: Tweak, window: &mut Window, cx: &mut Context<Self>) {
        if !self.conjure.sheet.as_ref().is_some_and(|sheet| sheet.has_preview() && !sheet.is_running()) {
            return;
        }
        if self.state.llm_settings.has_api_key() {
            return self.send_conjure(ConjureAsk::Tweak(tweak), window, cx);
        }
        let ctx = context(&self.state);
        let Some(sheet) = self.conjure.sheet.as_mut() else { return };
        match sheet.current().and_then(|spec| tweak_offline(spec, &tweak, &ctx)) {
            Some(tweaked) => {
                replace_current(sheet, tweaked);
                sheet.status = ConjureStatus::Idle;
            }
            None => sheet.status = ConjureStatus::Failed(tr("tweak_needs_key")),
        }
        cx.notify();
    }
}
