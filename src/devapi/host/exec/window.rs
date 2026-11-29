//! Reaching windows: ids (`main`, `window-<n>`), running code against a window or the main
//! shell, drawing a fresh frame and describing a window.

use crate::devapi::error::{DevError, DevResult, ErrorKind};
use crate::devapi::host::main_window;
use crate::ui::features::shell::AppView;
use gpui_kit::{AnyWindowHandle, App, Context, Window, WindowAppearance};
use serde_json::{json, Value};

/// Prefix of the ids of windows other than the main one.
const OTHER_PREFIX: &str = "window-";

fn unavailable() -> DevError {
    DevError::new(ErrorKind::Unavailable, "the main window is not ready (still starting, or closed)")
}

/// The id of `handle`.
pub fn window_id(handle: AnyWindowHandle, cx: &App) -> String {
    match main_window(cx) {
        Some(main) if main.handle == handle => "main".into(),
        _ => format!("{OTHER_PREFIX}{}", handle.window_id().as_u64()),
    }
}

/// The window called `id`.
pub fn find_window(id: &str, cx: &App) -> DevResult<AnyWindowHandle> {
    if id == "main" {
        return main_window(cx).map(|main| main.handle).ok_or_else(unavailable);
    }
    let number = id.strip_prefix(OTHER_PREFIX).and_then(|n| n.parse::<u64>().ok());
    cx.windows()
        .into_iter()
        .find(|handle| Some(handle.window_id().as_u64()) == number)
        .ok_or_else(|| DevError::not_found(format!("no window `{id}`; windows.list names them")))
}

/// Runs `f` against the window called `id`.
pub fn with_window<R>(id: &str, cx: &mut App, f: impl FnOnce(&mut Window, &mut App) -> DevResult<R>) -> DevResult<R> {
    let handle = find_window(id, cx)?;
    handle.update(cx, |_, window, cx| f(window, cx)).map_err(|_| unavailable())?
}

/// Runs `f` against the main shell.
pub fn with_view<R>(cx: &mut App, f: impl FnOnce(&mut AppView, &mut Window, &mut Context<AppView>) -> DevResult<R>) -> DevResult<R> {
    let main = main_window(cx).ok_or_else(unavailable)?;
    let view = main.view.upgrade().ok_or_else(unavailable)?;
    main.handle.update(cx, |_, window, cx| view.update(cx, |view, cx| f(view, window, cx))).map_err(|_| unavailable())?
}

/// Lays out and paints a fresh frame (not presented; the next vsync presents it).
pub fn render_frame(window: &mut Window, cx: &mut App) {
    window.refresh();
    window.draw(cx).clear(cx);
}

/// `{x, y, width, height}`.
pub fn bounds_json(x: f32, y: f32, width: f32, height: f32) -> Value {
    json!({ "x": x, "y": y, "width": width, "height": height })
}

/// A window as `windows.get` describes it.
pub fn describe(handle: AnyWindowHandle, window: &Window, cx: &App) -> Value {
    let bounds = window.bounds();
    let viewport = window.viewport_size();
    let id = window_id(handle, cx);
    let kind = if id == "main" { "main" } else { "other" };
    let appearance = match window.appearance() {
        WindowAppearance::Light | WindowAppearance::VibrantLight => "light",
        WindowAppearance::Dark | WindowAppearance::VibrantDark => "dark",
    };
    json!({
        "id": id, "kind": kind, "title": window.window_title(), "active": window.is_window_active(),
        "bounds": bounds_json(f32::from(bounds.origin.x), f32::from(bounds.origin.y), f32::from(bounds.size.width), f32::from(bounds.size.height)),
        "viewport": bounds_json(0.0, 0.0, f32::from(viewport.width), f32::from(viewport.height)),
        "scaleFactor": window.scale_factor(), "appearance": appearance,
    })
}
