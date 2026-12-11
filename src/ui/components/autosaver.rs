//! The draft autosave clock (U-02): Settings › Writing › "Autosave drafts every" seconds. The
//! first change after a save starts the clock; changes while it runs only wait for it, so a
//! steady stream of typing is saved once per interval, never per keystroke, and never put off
//! for as long as the typing lasts.

use gpui_kit::{AsyncApp, Context, Task, WeakEntity};
use std::time::Duration;

/// The interval when nothing set one (Settings' own default).
const DEFAULT_SECONDS: u32 = 30;

/// One entity's pending autosave.
pub struct Autosaver {
    every: Duration,
    pending: Option<Task<()>>,
}

impl Default for Autosaver {
    fn default() -> Self {
        Self { every: Duration::from_secs(DEFAULT_SECONDS as u64), pending: None }
    }
}

impl Autosaver {
    /// A clock of `seconds`, for a form that saves itself rather than keeping a draft (U-03).
    pub fn with_seconds(seconds: u32) -> Self {
        let mut autosaver = Self::default();
        autosaver.set_seconds(seconds);
        autosaver
    }

    /// Takes the interval from Settings; a save already waiting keeps its time.
    pub fn set_seconds(&mut self, seconds: u32) {
        self.every = Duration::from_secs(seconds.max(1) as u64);
    }

    pub fn every(&self) -> Duration {
        self.every
    }

    /// Something changed: runs `save` once the interval has passed, unless a save waits already.
    pub fn touch<T: 'static>(&mut self, cx: &mut Context<T>, save: fn(&mut T, &mut Context<T>)) {
        if self.pending.is_some() {
            return;
        }
        let every = self.every;
        self.pending = Some(cx.spawn(async move |this: WeakEntity<T>, cx: &mut AsyncApp| {
            cx.background_executor().timer(every).await;
            let _ = this.update(cx, |this, cx| save(this, cx));
        }));
    }

    /// The save ran (or was made by hand): the next change starts the clock again.
    pub fn saved(&mut self) {
        self.pending = None;
    }

    /// Whether a save is waiting.
    pub fn is_pending(&self) -> bool {
        self.pending.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::Autosaver;
    use std::time::Duration;

    #[test]
    fn the_interval_follows_settings_and_never_reaches_zero() {
        let mut autosaver = Autosaver::default();
        assert_eq!(autosaver.every(), Duration::from_secs(30));
        autosaver.set_seconds(5);
        assert_eq!(autosaver.every(), Duration::from_secs(5));
        autosaver.set_seconds(0);
        assert_eq!(autosaver.every(), Duration::from_secs(1));
        assert!(!autosaver.is_pending());
    }
}
