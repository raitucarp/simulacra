//! App events for subscribers: navigation, commands run, appearance changes, toasts and window
//! changes. One process-wide bus, so UI code can report an event without knowing whether a
//! server runs; while none runs, [`emit`] returns at once.

use jiff::Timestamp;
use serde_json::{json, Value};
use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};
use tokio::sync::broadcast;

/// Every event kind.
pub const EVENT_KINDS: &[&str] = &["navigation", "command", "appearance", "toast", "window", "snapshot"];
/// Events kept for `events.recent`.
const RECENT: usize = 200;
/// Events a slow subscriber may fall behind before it skips some.
const CHANNEL: usize = 256;

/// The bus.
pub struct EventBus {
    active: AtomicBool,
    seq: AtomicU64,
    tx: broadcast::Sender<Value>,
    recent: Mutex<VecDeque<Value>>,
}

/// The process-wide bus.
pub fn bus() -> &'static EventBus {
    static BUS: OnceLock<EventBus> = OnceLock::new();
    BUS.get_or_init(|| EventBus { active: AtomicBool::new(false), seq: AtomicU64::new(0), tx: broadcast::channel(CHANNEL).0, recent: Mutex::new(VecDeque::new()) })
}

/// Reports an event of `kind` (one of [`EVENT_KINDS`]).
pub fn emit(kind: &str, data: Value) {
    bus().emit(kind, data);
}

impl EventBus {
    /// Starts (a server came up) or stops recording events.
    pub fn set_active(&self, active: bool) {
        self.active.store(active, Ordering::Release);
        if !active {
            self.lock().clear();
        }
    }

    pub fn is_active(&self) -> bool {
        self.active.load(Ordering::Acquire)
    }

    pub fn emit(&self, kind: &str, data: Value) {
        if !self.is_active() {
            return;
        }
        let seq = self.seq.fetch_add(1, Ordering::Relaxed) + 1;
        let event = json!({ "seq": seq, "kind": kind, "at": Timestamp::now().to_string(), "data": data });
        let mut recent = self.lock();
        recent.push_back(event.clone());
        while recent.len() > RECENT {
            recent.pop_front();
        }
        drop(recent);
        let _ = self.tx.send(event);
    }

    /// A receiver of every later event.
    pub fn subscribe(&self) -> broadcast::Receiver<Value> {
        self.tx.subscribe()
    }

    /// The last `limit` events, oldest first.
    pub fn recent(&self, limit: usize) -> Vec<Value> {
        let recent = self.lock();
        recent.iter().skip(recent.len().saturating_sub(limit)).cloned().collect()
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, VecDeque<Value>> {
        self.recent.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

/// Whether `event` is one of `kinds` (every kind when `kinds` is empty).
pub fn wanted(event: &Value, kinds: &[String]) -> bool {
    kinds.is_empty() || event.get("kind").and_then(Value::as_str).is_some_and(|kind| kinds.iter().any(|k| k == kind))
}
