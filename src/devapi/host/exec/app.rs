//! `app.*` and `windows.*`: what is running, quitting, and the windows with their sizes.

use super::window::{describe, find_window, with_view, with_window};
use crate::devapi::error::{DevError, DevResult};
use crate::devapi::params::Params;
use gpui_kit::{px, size, App, AsyncApp};
use serde_json::{json, Value};
use std::time::{Duration, Instant};

/// How long a resize may take to reach the layout.
const RESIZE_WAIT: Duration = Duration::from_secs(2);
/// Smallest client size accepted.
const MIN_SIDE: f64 = 200.0;
/// Largest client size accepted.
const MAX_SIDE: f64 = 8192.0;
/// How long `app.quit` waits before quitting.
const QUIT_DELAY: Duration = Duration::from_millis(200);

pub fn call(name: &str, params: &Params, cx: &mut App) -> DevResult<Value> {
    match name {
        "app.info" => Ok(info(cx)),
        "app.health" => Ok(json!({ "ok": true, "mainThreadMs": 0 })),
        "app.quit" => {
            // Quit a moment later, once the reply is on its way.
            cx.spawn(async move |cx: &mut AsyncApp| {
                cx.background_executor().timer(QUIT_DELAY).await;
                cx.update(|cx| cx.quit());
            })
            .detach();
            Ok(json!({ "ok": true, "message": "quitting" }))
        }
        "windows.list" => {
            let windows: Vec<Value> = cx.windows().into_iter().filter_map(|handle| handle.update(cx, |_, window, cx| describe(handle, window, cx)).ok()).collect();
            Ok(Value::from(windows))
        }
        "app.perf" => with_window(params.window(), cx, |window, cx| Ok(perf(params.i64("frames").unwrap_or(30).clamp(1, 600) as usize, window, cx))),
        "windows.get" => {
            let handle = find_window(params.window(), cx)?;
            with_window(params.window(), cx, |window, cx| Ok(describe(handle, window, cx)))
        }
        other => Err(DevError::internal(format!("{other} is not an app method"))),
    }
}

fn info(cx: &mut App) -> Value {
    let os = if cfg!(target_os = "windows") { "windows" } else if cfg!(target_os = "macos") { "macos" } else { "linux" };
    let windows = cx.windows().len();
    let state = with_view(cx, |view, _, _| Ok((view.state.active_network_id.to_string(), view.state.preferences().general.language.code())));
    let (network, locale) = state.unwrap_or_default();
    json!({
        "name": "Simulacra", "version": env!("CARGO_PKG_VERSION"), "pid": std::process::id(), "os": os,
        "debug": cfg!(debug_assertions), "locale": locale, "activeNetwork": network, "windowCount": windows,
    })
}

/// `app.perf`: `frames` full frames drawn back to back, timed.
fn perf(frames: usize, window: &mut gpui_kit::Window, cx: &mut App) -> Value {
    let mut times: Vec<f64> = (0..frames)
        .map(|_| {
            let started = Instant::now();
            super::window::render_frame(window, cx);
            started.elapsed().as_secs_f64() * 1000.0
        })
        .collect();
    times.sort_by(f64::total_cmp);
    let at = |share: f64| times[((times.len() - 1) as f64 * share).round() as usize];
    let mean = times.iter().sum::<f64>() / times.len() as f64;
    let registered = gpui_kit::base::test_support::snapshots(window).len();
    json!({ "frames": frames, "meanMs": mean, "p50Ms": at(0.5), "p95Ms": at(0.95), "maxMs": at(1.0), "registeredElements": registered, "debugBuild": cfg!(debug_assertions) })
}

/// `windows.resize`: sets the client size, then waits until the layout has it.
pub async fn resize(params: &Params, cx: &mut AsyncApp) -> DevResult<Value> {
    let (width, height) = (params.req_f64("width")?, params.req_f64("height")?);
    if !(MIN_SIDE..=MAX_SIDE).contains(&width) || !(MIN_SIDE..=MAX_SIDE).contains(&height) {
        return Err(DevError::invalid_params(format!("width and height must be between {MIN_SIDE} and {MAX_SIDE}")));
    }
    let id = params.window().to_string();
    cx.update(|cx| with_window(&id, cx, |window, cx| {
        crate::ui::features::splash::launch::set_client_size(window, size(px(width as f32), px(height as f32)), cx);
        Ok(())
    }))?;
    let started = Instant::now();
    loop {
        cx.background_executor().timer(Duration::from_millis(30)).await;
        let viewport = cx.update(|cx| with_window(&id, cx, |window, _| Ok(window.viewport_size())))?;
        let reached = (f64::from(f32::from(viewport.width)) - width).abs() < 1.0 && (f64::from(f32::from(viewport.height)) - height).abs() < 1.0;
        if reached || started.elapsed() > RESIZE_WAIT {
            let handle = cx.update(|cx| find_window(&id, cx))?;
            return cx.update(|cx| with_window(&id, cx, |window, cx| Ok(describe(handle, window, cx))));
        }
    }
}
