//! Main-side methods, run on the UI thread against the windows and the main shell. Waits and
//! captures are asynchronous (they yield to the UI between steps), and so are keystrokes (one update
//! each); the rest run in one update.

mod app;
mod appearance;
mod collect;
mod data;
mod files;
mod fixtures;
mod input;
mod keys;
mod nav;
mod snapshot;
mod tree;
mod wait;
mod window;

#[cfg(any(test, feature = "codegen"))]
pub(crate) use nav::TABS;

use crate::devapi::dispatch::Outcome;
use crate::devapi::error::{DevError, DevResult};
use crate::devapi::params::Params;
use crate::devapi::schema::MethodSpec;
use gpui_kit::{App, AsyncApp};
use serde_json::{json, Value};
use std::time::Instant;

/// Runs `spec` with `params`.
pub(super) async fn run(spec: &'static MethodSpec, params: Params, cx: &mut AsyncApp) -> DevResult<Outcome> {
    let name = spec.name;
    let value = match name {
        "wait.frames" => wait::frames(&params, cx).await?,
        "wait.idle" => wait::idle(&params, cx).await?,
        "wait.element" => wait::element(&params, cx).await?,
        "windows.resize" => app::resize(&params, cx).await?,
        "input.key" => keys::keys(&params, cx).await?,
        "input.type" => keys::type_text(&params, cx).await?,
        "app.health" => {
            let asked = Instant::now();
            cx.update(|_| ());
            json!({ "ok": true, "mainThreadMs": asked.elapsed().as_millis() as u64 })
        }
        _ if name.starts_with("snapshot.") => return snapshot::run(name, &params, cx).await,
        _ => cx.update(|cx| call(name, &params, cx))?,
    };
    Ok(Outcome::value(value))
}

/// The one-update methods, by group.
fn call(name: &str, params: &Params, cx: &mut App) -> DevResult<Value> {
    let group = name.split_once('.').map_or(name, |(group, _)| group);
    match group {
        "app" | "windows" => app::call(name, params, cx),
        "appearance" => appearance::call(name, params, cx),
        "ui" => tree::call(name, params, cx),
        "input" | "menu" => input::call(name, params, cx),
        "nav" | "settings" if matches!(name, "settings.get" | "settings.set") => data::call(name, params, cx),
        "nav" | "settings" | "post" | "composer" | "palette" => nav::call(name, params, cx),
        "commands" if name == "commands.run" => nav::call(name, params, cx),
        "commands" | "actions" | "state" | "posts" | "networks" => data::call(name, params, cx),
        "fixtures" => fixtures::load(params, cx),
        "files" => files::import(params, cx),
        _ => Err(DevError::internal(format!("{name} has no UI-thread handler"))),
    }
}

/// The main window's route, appearance and size (for change events).
pub(super) fn facts(cx: &mut App) -> Option<(Value, Value, Value)> {
    window::with_view(cx, |view, window, cx| {
        let size = window.viewport_size();
        let look = appearance::describe(view);
        let look = json!({ "mode": look["mode"], "palette": look["palette"], "density": look["density"], "locale": look["locale"] });
        Ok((nav::route(view, cx), look, json!({ "width": f32::from(size.width), "height": f32::from(size.height) })))
    })
    .ok()
}
