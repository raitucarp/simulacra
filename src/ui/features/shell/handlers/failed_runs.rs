//! U-13 in the shell: a generation whose model call failed. Nothing is posted in the agent's
//! name. An Alchemy node shows the failure on its bench; any other run is kept as failed with
//! its plain reason where its post would have appeared (the stream, the agent's run status),
//! a toast says why, and Retry asks the same agent for the same thing again.

use super::super::binder::Binder;
use super::super::versions_host::VersionAsk;
use super::super::view::AppView;
use super::failure_toast::FailureToast;
use crate::agent::schedule::RunStatus;
use crate::agent::{JobKind, LlmFailure, VersionTask};
use crate::domain::alchemy::AlchemyMark;
use crate::domain::{NetworkId, ProfileId};
use crate::ui::features::data::ReviseFocus;
use crate::ui::features::feed::{FailedRows, FailedRunEvent, FailedRunRow};
use crate::ui::features::settings::SettingsTab;
use crate::ui::feedback::{fixed_in_settings, reason_text};
use gpui_kit::*;
use jiff::Timestamp;
use rust_i18n::t;
use std::rc::Rc;

/// What a generation was asked for, kept to record (and retry) it if it fails.
pub(in crate::ui::features::shell) struct Asked {
    pub kind: JobKind,
    pub network: NetworkId,
    /// The user pressed Retry: its failure is told again even if seen before.
    pub retry: bool,
    /// Who started it, which decides what it is charged against (P12).
    pub origin: super::spend_agents::SpendOrigin,
}

/// The version ask a retried version job stands for.
fn version_ask(kind: &JobKind) -> Option<VersionAsk> {
    let JobKind::Version { post, task } = kind else { return None };
    let post = post.post.id.clone();
    Some(match task {
        VersionTask::Revise(key) => VersionAsk::Revise { post, focus: ReviseFocus::ALL.into_iter().find(|focus| focus.key() == key).unwrap_or(ReviseFocus::Rethink) },
        VersionTask::Note { .. } => VersionAsk::Note { post },
    })
}

/// The mark of an Alchemy node's job: its answer (or failure) belongs on the bench.
pub(super) fn alchemy_mark(kind: &JobKind) -> Option<AlchemyMark> {
    let JobKind::Alchemy { parent, request } = kind else { return None };
    Some(AlchemyMark { graph: parent.post.id.clone(), node: request.node, key: request.key.clone() }).filter(|mark| !mark.key.is_empty())
}

/// Who could not write what.
fn title(kind: &JobKind, name: &str) -> String {
    let key = match kind {
        JobKind::NewPost(_) | JobKind::Introduce => "ai_failure.title.post",
        JobKind::Version { .. } => "ai_failure.title.version",
        _ => "ai_failure.title.reply",
    };
    t!(key, name = name).to_string()
}

impl AppView {
    /// `agent_id`'s generation failed with `failure` (`None`: the worker could not run it).
    pub(super) fn generation_failed(&mut self, agent_id: &ProfileId, asked: Asked, failure: Option<LlmFailure>, gate_key: &str, window: &mut Window, cx: &mut Context<Self>) {
        let cause = failure.as_ref().map(|failure| failure.kind);
        if let Some(mark) = alchemy_mark(&asked.kind) {
            match failure {
                Some(failure) => self.report_llm_failure(gate_key, failure, FailureToast { retry: None, forced: true }, window, cx),
                None => self.report_worker_failure(window, cx),
            }
            return self.alchemy_failed(&mark, reason_text(cause), cx);
        }
        if matches!(asked.kind, JobKind::Version { .. }) {
            self.versions.asks.remove(agent_id); // the post is left as it was
        }
        let forced = asked.retry || matches!(self.lab.runs.status(agent_id), Some(RunStatus::Failed { .. }));
        let id = self.lab.failed.record(agent_id, asked.kind, asked.network, cause, Timestamp::now());
        self.feed.stream.remeasure();
        match failure {
            Some(failure) => self.report_llm_failure(gate_key, failure, FailureToast { retry: Some(id), forced }, window, cx),
            None => self.report_worker_failure(window, cx),
        }
        cx.notify();
    }

    /// Retry: asks failed run `id`'s agent again for the same thing.
    pub(in crate::ui::features::shell) fn retry_failed_run(&mut self, id: u64, window: &mut Window, cx: &mut Context<Self>) {
        if self.confirm_retry(id, cx) {
            return; // P12: a retry is a new request, asked like any other
        }
        let Some(run) = self.lab.failed.take(id) else { return };
        self.feed.stream.remeasure();
        let Some(agent) = self.state.user_profiles.iter().find(|p| p.id == run.agent && p.is_agent()).cloned() else { return cx.notify() };
        if !self.scheduler.queue.start_now(&agent.id) {
            self.lab.failed.record(&run.agent, run.kind, run.network, run.cause, run.at);
            return self.notify_data(t!("ai_failure.busy", name = agent.name.as_str()).to_string(), window, cx);
        }
        self.lab.runs.restart(&agent.id);
        if let Some(ask) = version_ask(&run.kind) {
            self.versions.asks.insert(agent.id.clone(), ask);
        }
        self.spawn_generation_as(agent, Asked { kind: run.kind, network: run.network, retry: true, origin: super::spend_agents::SpendOrigin::Asked }, window, cx);
        cx.notify();
    }

    /// The run status's Retry: the agent's failed run again, else its last request anew.
    pub(in crate::ui::features::shell) fn retry_agent_run(&mut self, agent: ProfileId, window: &mut Window, cx: &mut Context<Self>) {
        match self.lab.failed.of_agent(&agent).map(|run| run.id) {
            Some(id) => self.retry_failed_run(id, window, cx),
            None => {
                if let Some(mode) = self.lab.runs.mode(&agent).cloned() {
                    self.retry_manual_trigger(agent, mode, window, cx);
                }
            }
        }
    }

    fn failed_run_event(&mut self, event: FailedRunEvent, window: &mut Window, cx: &mut Context<Self>) {
        match event {
            FailedRunEvent::Retry(id) => self.retry_failed_run(id, window, cx),
            FailedRunEvent::Dismiss(id) => {
                if let Some(run) = self.lab.failed.take(id) {
                    if matches!(self.lab.runs.status(&run.agent), Some(RunStatus::Failed { .. })) {
                        self.lab.runs.dismiss(&run.agent); // the same run, on the agent's profile
                    }
                    self.feed.stream.remeasure();
                }
                cx.notify();
            }
            FailedRunEvent::OpenSettings => self.open_settings_section(SettingsTab::AiIntelligence, window, cx),
        }
    }

    /// The active network's failed runs, for the stream.
    pub(in crate::ui::features::shell) fn failed_rows(&self, bind: &Binder) -> FailedRows {
        let network = &self.state.active_network_id;
        let name = |agent: &ProfileId| self.state.user_profiles.iter().find(|p| &p.id == agent).map_or(String::new(), |p| p.name.clone());
        let rows = self.lab.failed.all().iter().filter(|run| &run.network == network).map(|run| FailedRunRow {
            id: run.id,
            parent: run.parent().cloned(),
            title: title(&run.kind, &name(&run.agent)),
            reason: reason_text(run.cause),
            settings: fixed_in_settings(run.cause),
        });
        FailedRows { rows: rows.collect(), on_event: Some(Rc::new(bind.with(Self::failed_run_event))) }
    }
}
