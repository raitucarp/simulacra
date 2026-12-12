//! Runtime state of the autonomous scheduler: the switch, generation queue, heartbeat
//! task, the most recent LLM failure and the failure dedupe / backoff gate.

use crate::agent::schedule::{FailureGates, GenerationQueue, DEFAULT_QUEUE_CAPACITY};
use crate::agent::LlmFailure;
use crate::domain::ProfileId;
use jiff::Timestamp;
use gpui_kit::Task;
use std::collections::HashMap;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// How often the heartbeat asks the scheduling core which agents are due.
pub const HEARTBEAT_INTERVAL: Duration = crate::agent::schedule::HEARTBEAT_INTERVAL;

/// The latest failed model call, for the Last AI error row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LastAiError {
    pub failure: LlmFailure,
    pub at: Timestamp,
}

/// Scheduler bookkeeping owned by the root view.
pub struct SchedulerState {
    /// Global on/off switch (persisted in the settings table).
    pub enabled: bool,
    /// Bounded queue of agents awaiting or undergoing generation.
    pub queue: GenerationQueue,
    /// When each agent was last dispatched, so a failed run still respects its cadence.
    pub last_dispatch: HashMap<ProfileId, Timestamp>,
    /// Heartbeat counter feeding the spontaneity rolls.
    pub tick: u64,
    /// Per-session seed for the spontaneity rolls.
    pub seed: u64,
    /// The most recent model failure and when it happened (Settings › AI & Models).
    pub last_error: Option<LastAiError>,
    /// Per engine key: which failure notices were shown, and the backoff after failures.
    pub failures: FailureGates,
    /// When agents last started writing on their own (Settings › Agents › Rate limit).
    pub pace: crate::domain::spend::PostPace,
    /// The day agents were last told to wait for tomorrow's budget (told once a day).
    pub budget_told: Option<String>,
    /// The running heartbeat loop; dropping it stops the heartbeat.
    pub(super) heartbeat: Option<Task<()>>,
}

impl SchedulerState {
    /// Fresh state with the persisted switch and concurrency, and a time-derived seed.
    pub(super) fn new(enabled: bool, max_concurrent: usize) -> Self {
        let seed = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|elapsed| elapsed.as_nanos() as u64)
            .unwrap_or_default();
        Self {
            enabled,
            queue: GenerationQueue::new(DEFAULT_QUEUE_CAPACITY, max_concurrent),
            last_dispatch: HashMap::new(),
            tick: 0,
            seed,
            last_error: None,
            failures: FailureGates::default(),
            pace: Default::default(),
            budget_told: None,
            heartbeat: None,
        }
    }

    /// The later of the agent's last post and its last dispatch.
    pub fn last_activity(&self, id: &ProfileId, last_post: Option<Timestamp>) -> Option<Timestamp> {
        let dispatched = self.last_dispatch.get(id).copied();
        last_post.max(dispatched)
    }
}
