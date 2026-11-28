//! The foreground side of the bridge: drains the server's jobs (each runs as its own task, so a
//! long wait does not hold up other calls) and reports navigation, appearance and size changes
//! of the main window as events: right after every call (before its reply, so a subscriber sees
//! the change a call caused first) and on a timer for changes the user makes.

use super::{exec, DevApiHost};
use crate::devapi::dispatch::Job;
use crate::devapi::events;
use gpui_kit::{App, AsyncApp};
use serde_json::Value;
use std::time::Duration;
use tokio::sync::mpsc;

/// How often the watch task compares the main window's route and appearance.
const WATCH_EVERY: Duration = Duration::from_millis(150);

/// Starts draining `jobs` and watching the main window (until a newer server replaces this one).
pub(super) fn spawn(mut jobs: mpsc::UnboundedReceiver<Job>, generation: u64, cx: &mut App) {
    cx.spawn(async move |cx: &mut AsyncApp| {
        while let Some(job) = jobs.recv().await {
            cx.spawn(async move |cx: &mut AsyncApp| {
                let result = exec::run(job.method, job.params, cx).await;
                cx.update(observe);
                let _ = job.reply.send(result);
            })
            .detach();
        }
    })
    .detach();
    cx.spawn(async move |cx: &mut AsyncApp| {
        while cx.update(|cx| super::is_current(generation, cx)) {
            cx.background_executor().timer(WATCH_EVERY).await;
            cx.update(observe);
        }
    })
    .detach();
}

/// Compares the main window's route, appearance and size with what was last seen and reports
/// what changed.
fn observe(cx: &mut App) {
    let Some(current) = exec::facts(cx) else { return };
    let changed = cx.try_global::<DevApiHost>().is_some_and(|host| host.last_facts.as_ref() != Some(&current));
    if !changed {
        return;
    }
    let last = cx.global_mut::<DevApiHost>().last_facts.replace(current.clone());
    if let Some((route, look, size)) = last {
        report("navigation", &route, &current.0);
        report("appearance", &look, &current.1);
        report("window", &size, &current.2);
    }
}

fn report(kind: &str, before: &Value, after: &Value) {
    if before != after {
        events::emit(kind, serde_json::json!({ "from": before, "to": after }));
    }
}
