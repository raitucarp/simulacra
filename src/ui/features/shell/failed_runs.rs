//! Failed agent runs (U-13): when a model call fails, nothing is posted in the agent's name.
//! The run is kept here for the session with its plain reason, so the place its post would
//! have appeared shows a Failed row with Retry. Each agent keeps only its latest failure; a
//! retry, a dismiss or the agent's next good post clears it.

use crate::agent::JobKind;
use crate::domain::post_actions::ActionFailureKind;
use crate::domain::{NetworkId, PostId, ProfileId};
use jiff::Timestamp;

/// One run that failed: enough to show it and to ask again.
#[derive(Debug, Clone, PartialEq)]
pub struct FailedRun {
    pub id: u64,
    pub agent: ProfileId,
    pub kind: JobKind,
    pub network: NetworkId,
    /// Why (`None`: the worker could not run it at all).
    pub cause: Option<ActionFailureKind>,
    pub at: Timestamp,
}

impl FailedRun {
    /// The post it answered (`None`: a new post).
    pub fn parent(&self) -> Option<&PostId> {
        self.kind.parent().map(|parent| &parent.post.id)
    }
}

/// The session's failed runs, newest last.
#[derive(Debug, Clone, Default)]
pub struct FailedRuns {
    runs: Vec<FailedRun>,
    next: u64,
}

impl FailedRuns {
    /// Keeps `agent`'s failed run of `kind`, replacing its earlier one; its id.
    pub fn record(&mut self, agent: &ProfileId, kind: JobKind, network: NetworkId, cause: Option<ActionFailureKind>, at: Timestamp) -> u64 {
        self.clear_agent(agent);
        self.next += 1;
        self.runs.push(FailedRun { id: self.next, agent: agent.clone(), kind, network, cause, at });
        self.next
    }

    /// Takes run `id` out (to retry or dismiss it).
    pub fn take(&mut self, id: u64) -> Option<FailedRun> {
        let position = self.runs.iter().position(|run| run.id == id)?;
        Some(self.runs.remove(position))
    }

    /// `agent`'s failed run, if any.
    pub fn of_agent(&self, agent: &ProfileId) -> Option<&FailedRun> {
        self.runs.iter().find(|run| &run.agent == agent)
    }

    /// Forgets `agent`'s failed run; whether there was one.
    pub fn clear_agent(&mut self, agent: &ProfileId) -> bool {
        let before = self.runs.len();
        self.runs.retain(|run| &run.agent != agent);
        self.runs.len() != before
    }

    /// Every failed run, oldest first.
    pub fn all(&self) -> &[FailedRun] {
        &self.runs
    }
}

#[cfg(test)]
mod tests {
    use super::FailedRuns;
    use crate::agent::JobKind;
    use crate::domain::post::ResolvedSeed;
    use crate::domain::post_actions::ActionFailureKind;
    use crate::domain::{NetworkId, ProfileId};
    use jiff::Timestamp;

    fn record(runs: &mut FailedRuns, agent: &str) -> u64 {
        runs.record(&ProfileId::new(agent), JobKind::NewPost(ResolvedSeed::default()), NetworkId::new("net"), Some(ActionFailureKind::Network), Timestamp::UNIX_EPOCH)
    }

    #[test]
    fn each_agent_keeps_only_its_latest_failure() {
        let mut runs = FailedRuns::default();
        let first = record(&mut runs, "ada");
        record(&mut runs, "bo");
        let latest = record(&mut runs, "ada");
        assert_ne!(first, latest);
        assert_eq!(runs.all().len(), 2);
        assert_eq!(runs.of_agent(&ProfileId::new("ada")).map(|run| run.id), Some(latest));
        assert!(runs.of_agent(&ProfileId::new("ada")).is_some_and(|run| run.parent().is_none()));
    }

    #[test]
    fn taking_or_clearing_a_run_forgets_it() {
        let mut runs = FailedRuns::default();
        let id = record(&mut runs, "ada");
        record(&mut runs, "bo");
        assert!(runs.take(id).is_some() && runs.take(id).is_none());
        assert!(runs.clear_agent(&ProfileId::new("bo")) && !runs.clear_agent(&ProfileId::new("bo")));
        assert!(runs.all().is_empty());
    }
}
