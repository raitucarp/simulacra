//! `wait.*`: presented frames, the UI settling (the element tree, its text and the pixels stop
//! changing) and an element appearing or going. Waiting polls on timers, so the UI keeps running.

use super::collect::collect;
use super::window::{render_frame, with_window};
use crate::devapi::capture::pixel_fingerprint;
use crate::devapi::error::{DevError, DevResult, ErrorKind};
use crate::devapi::params::Params;
use crate::devapi::uitree::{search, ElementQuery};
use gpui_kit::{AsyncApp, Window};
use serde_json::{json, Value};
use std::hash::{Hash, Hasher};
use std::time::{Duration, Instant};
use tokio::sync::oneshot;

/// Default `timeoutMs`.
const DEFAULT_TIMEOUT_MS: i64 = 5000;
/// A frame that does not arrive in this time (a hidden window) is drawn by hand.
const FRAME_FALLBACK: Duration = Duration::from_millis(250);
/// How often the UI is sampled.
const POLL: Duration = Duration::from_millis(50);

fn timeout_of(params: &Params) -> Duration {
    Duration::from_millis(params.i64("timeoutMs").unwrap_or(DEFAULT_TIMEOUT_MS).clamp(0, 120_000) as u64)
}

fn waited(started: Instant) -> u64 {
    started.elapsed().as_millis() as u64
}

/// `wait.frames {count}`.
pub async fn frames(params: &Params, cx: &mut AsyncApp) -> DevResult<Value> {
    let (count, timeout, started) = (params.i64("count").unwrap_or(1).clamp(1, 600), timeout_of(params), Instant::now());
    for _ in 0..count {
        let (sent, mut presented) = oneshot::channel();
        cx.update(|cx| {
            with_window(params.window(), cx, |window, _| {
                window.on_next_frame(move |_, _| {
                    let _ = sent.send(());
                });
                window.refresh();
                Ok(())
            })
        })?;
        let asked = Instant::now();
        while presented.try_recv() == Err(oneshot::error::TryRecvError::Empty) {
            if asked.elapsed() > FRAME_FALLBACK {
                cx.update(|cx| with_window(params.window(), cx, |window, cx| {
                    render_frame(window, cx);
                    Ok(())
                }))?;
                break;
            }
            if started.elapsed() > timeout {
                return Err(DevError::new(ErrorKind::Timeout, "no frame was drawn in time"));
            }
            cx.background_executor().timer(Duration::from_millis(4)).await;
        }
    }
    Ok(json!({ "ok": true, "frames": count, "waitedMs": waited(started) }))
}

/// `wait.idle {quietMs, pixels}`: `settled` is false when the UI kept changing until the timeout.
pub async fn idle(params: &Params, cx: &mut AsyncApp) -> DevResult<Value> {
    let (timeout, started) = (timeout_of(params), Instant::now());
    let quiet = Duration::from_millis(params.i64("quietMs").unwrap_or(250).clamp(0, 60_000) as u64);
    let pixels = params.bool("pixels").unwrap_or(true);
    let (mut last, mut stable_since, mut frames) = (None, Instant::now(), 0u64);
    loop {
        let print = cx.update(|cx| with_window(params.window(), cx, |window, cx| {
            render_frame(window, cx);
            Ok(fingerprint(window, pixels))
        }))?;
        frames += 1;
        if last == Some(print) && stable_since.elapsed() >= quiet {
            return Ok(json!({ "ok": true, "settled": true, "frames": frames, "waitedMs": waited(started) }));
        }
        if last != Some(print) {
            (last, stable_since) = (Some(print), Instant::now());
        }
        if started.elapsed() >= timeout {
            return Ok(json!({ "ok": false, "settled": false, "frames": frames, "waitedMs": waited(started) }));
        }
        cx.background_executor().timer(POLL).await;
    }
}

/// A hash of what the window shows: its elements and their text, and optionally its pixels.
fn fingerprint(window: &Window, pixels: bool) -> u64 {
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    for node in collect(window) {
        format!("{node:?}").hash(&mut hasher);
    }
    if pixels {
        if let Ok(image) = window.render_to_image() {
            pixel_fingerprint(&image).hash(&mut hasher);
        }
    }
    hasher.finish()
}

/// `wait.element {state: visible | gone}`.
pub async fn element(params: &Params, cx: &mut AsyncApp) -> DevResult<Value> {
    let (timeout, started) = (timeout_of(params), Instant::now());
    let query = ElementQuery::from_params(params);
    let gone = match params.str("state").unwrap_or("visible") {
        "visible" => false,
        "gone" => true,
        other => return Err(DevError::invalid_params(format!("`state` is visible or gone, not `{other}`"))),
    };
    loop {
        let found = cx.update(|cx| with_window(params.window(), cx, |window, cx| {
            render_frame(window, cx);
            Ok(search(&collect(window), &query, true).first().map(|node| node.to_json()))
        }))?;
        if found.is_some() != gone {
            return Ok(json!({ "ok": true, "element": found, "waitedMs": waited(started) }));
        }
        if started.elapsed() >= timeout {
            let what = if gone { "the element is still there" } else { "no visible element matched" };
            return Err(DevError::new(ErrorKind::Timeout, format!("{what} after {} ms", waited(started))));
        }
        cx.background_executor().timer(POLL).await;
    }
}
