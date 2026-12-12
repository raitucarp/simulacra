//! How far a background job is (U-12, U-10): bytes or items done of a total, read by the UI
//! thread while a worker counts up, and whether the worker finished.

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

/// Shared between a background job and the pill that shows it.
#[derive(Debug, Default)]
pub struct Progress {
    done: AtomicU64,
    total: AtomicU64,
    finished: AtomicBool,
}

impl Progress {
    /// Starts counting towards `total`.
    pub fn start(&self, total: u64) {
        self.total.store(total, Ordering::Relaxed);
        self.done.store(0, Ordering::Relaxed);
    }

    /// Counts `amount` more as done.
    pub fn advance(&self, amount: u64) {
        self.done.fetch_add(amount, Ordering::Relaxed);
    }

    /// Done of the total, from 0 to 1 (0 before the total is known).
    pub fn fraction(&self) -> f32 {
        let total = self.total.load(Ordering::Relaxed);
        if total == 0 {
            return 0.0;
        }
        (self.done.load(Ordering::Relaxed) as f64 / total as f64).min(1.0) as f32
    }

    /// `(done, total)`.
    pub fn counts(&self) -> (u64, u64) {
        (self.done.load(Ordering::Relaxed), self.total.load(Ordering::Relaxed))
    }

    /// Marks the job as over (whatever its outcome).
    pub fn finish(&self) {
        self.finished.store(true, Ordering::Release);
    }

    /// Whether the job is over.
    pub fn is_finished(&self) -> bool {
        self.finished.load(Ordering::Acquire)
    }
}
