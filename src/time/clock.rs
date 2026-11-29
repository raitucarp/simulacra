//! The app's clock. It is the system clock, unless the developer API's `fixtures.load` fixed it
//! (demo data and captures then always show the same day), or a fixture is being built
//! ([`with_now`], this thread only).

use jiff::Timestamp;
use std::cell::Cell;
use std::sync::atomic::{AtomicI64, Ordering};

/// No moment is fixed.
const RUNNING: i64 = i64::MIN;

/// The fixed moment of the whole app in milliseconds, or [`RUNNING`].
static FIXED: AtomicI64 = AtomicI64::new(RUNNING);

thread_local! {
    /// The moment [`with_now`] pretends it is on this thread.
    static PRETENDED: Cell<Option<Timestamp>> = const { Cell::new(None) };
}

/// The current moment.
pub fn now() -> Timestamp {
    if let Some(pretended) = PRETENDED.get() {
        return pretended;
    }
    match FIXED.load(Ordering::Relaxed) {
        RUNNING => Timestamp::now(),
        fixed => Timestamp::from_millisecond(fixed).unwrap_or_else(|_| Timestamp::now()),
    }
}

/// Stops the app's clock at `at`, or lets it run again.
pub fn fix_now(at: Option<Timestamp>) {
    FIXED.store(at.map_or(RUNNING, Timestamp::as_millisecond), Ordering::Relaxed);
}

/// Runs `f` as if it were `at` (on this thread).
pub fn with_now<R>(at: Timestamp, f: impl FnOnce() -> R) -> R {
    /// Puts the previous moment back, also when `f` panics.
    struct Restore(Option<Timestamp>);
    impl Drop for Restore {
        fn drop(&mut self) {
            PRETENDED.set(self.0);
        }
    }
    let _restore = Restore(PRETENDED.replace(Some(at)));
    f()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pretended_moment_holds_for_the_call_and_nests() {
        let (noon, dusk) = (crate::time::utc(2026, 11, 27, 12, 0, 0), crate::time::utc(2026, 11, 27, 18, 0, 0));
        with_now(noon, || {
            assert_eq!(now(), noon);
            with_now(dusk, || assert_eq!(now(), dusk));
            assert_eq!(now(), noon);
            assert_eq!(crate::time::local_now().timestamp(), noon);
        });
        assert_ne!(now(), noon, "the system clock runs again");
        let _ = std::panic::catch_unwind(|| with_now(noon, || panic!("stop")));
        assert_ne!(now(), noon, "a panic leaves nothing pretended");
    }
}
