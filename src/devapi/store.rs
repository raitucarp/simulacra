//! Snapshots the server keeps: a small least-recently-used store, bounded by count and bytes,
//! in memory only (nothing is written to disk).

use axum::body::Bytes;
use serde_json::Value;
use std::collections::VecDeque;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

/// Snapshots kept at most.
pub const MAX_SNAPSHOTS: usize = 48;
/// PNG bytes kept at most.
pub const MAX_BYTES: usize = 256 * 1024 * 1024;

/// One kept snapshot: its metadata (with `id`) and the PNG.
#[derive(Debug, Clone)]
pub struct Stored {
    pub id: String,
    pub meta: Value,
    pub png: Bytes,
}

/// The store, shared by every façade.
#[derive(Debug, Default)]
pub struct SnapshotStore {
    entries: Mutex<VecDeque<Arc<Stored>>>,
    next: AtomicU64,
}

impl SnapshotStore {
    /// Keeps `png` with `meta` (an object, given its new `id` and the `url` that `url_of` makes of
    /// it) and returns it; the least recently used snapshots are dropped past the limits.
    pub fn insert(&self, mut meta: Value, png: Vec<u8>, url_of: fn(&str) -> String) -> Arc<Stored> {
        let n = self.next.fetch_add(1, Ordering::Relaxed) + 1;
        let sha = meta.get("sha256").and_then(Value::as_str).map(|sha| sha[..sha.len().min(8)].to_string()).unwrap_or_default();
        let id = format!("snap-{n}-{sha}");
        meta["id"] = Value::from(id.clone());
        meta["url"] = Value::from(url_of(&id));
        let stored = Arc::new(Stored { id, meta, png: Bytes::from(png) });
        let mut entries = self.lock();
        entries.push_back(stored.clone());
        while entries.len() > MAX_SNAPSHOTS || (entries.len() > 1 && entries.iter().map(|e| e.png.len()).sum::<usize>() > MAX_BYTES) {
            entries.pop_front();
        }
        stored
    }

    /// The snapshot `id`, now the most recently used.
    pub fn get(&self, id: &str) -> Option<Arc<Stored>> {
        let mut entries = self.lock();
        let at = entries.iter().position(|entry| entry.id == id)?;
        let entry = entries.remove(at)?;
        entries.push_back(entry.clone());
        Some(entry)
    }

    /// Forgets `id`; whether it was kept.
    pub fn remove(&self, id: &str) -> bool {
        let mut entries = self.lock();
        let before = entries.len();
        entries.retain(|entry| entry.id != id);
        entries.len() != before
    }

    /// Every kept snapshot's metadata, least recently used first.
    pub fn list(&self) -> Vec<Value> {
        self.lock().iter().map(|entry| entry.meta.clone()).collect()
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, VecDeque<Arc<Stored>>> {
        self.entries.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn snapshots_are_kept_by_id_and_the_oldest_go_first() {
        let store = SnapshotStore::default();
        let url = |id: &str| format!("/s/{id}");
        let first = store.insert(json!({ "sha256": "abcdef0123" }), vec![1, 2, 3], url);
        assert_eq!(first.id, "snap-1-abcdef01");
        assert_eq!(first.meta["url"], "/s/snap-1-abcdef01");
        assert_eq!(store.get(&first.id).map(|s| s.png.len()), Some(3));
        for _ in 0..MAX_SNAPSHOTS {
            store.insert(json!({}), vec![0], url);
        }
        assert!(store.get(&first.id).is_none(), "the least recently used one was dropped");
        assert_eq!(store.list().len(), MAX_SNAPSHOTS);
        let last = store.list().last().and_then(|m| m["id"].as_str().map(str::to_string)).expect("an id");
        assert!(store.remove(&last) && !store.remove(&last));
    }
}
