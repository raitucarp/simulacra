//! `fixtures.load`: replaces the vault with a demo set, then builds the shell again around it
//! (every screen reads its records when it is made). Only for an app started for automation
//! on a database named for it, so a stray call can never replace somebody's own notes.

use super::window::with_view;
use crate::devapi::error::{DevError, DevResult, ErrorKind};
use crate::devapi::fixtures::{install, NAMES};
use crate::devapi::host::{is_automation, main_window};
use crate::devapi::params::Params;
use crate::state::AppState;
use crate::storage::DB_PATH_ENV;
use gpui_kit::component::WindowExt;
use gpui_kit::App;
use jiff::Timestamp;
use serde_json::{json, Value};

/// Refuses unless the app was started for automation on a database named for it.
pub(super) fn require_throwaway(cx: &App, what: &str) -> DevResult<()> {
    let chosen = std::env::var(DB_PATH_ENV).is_ok_and(|path| !path.trim().is_empty());
    if is_automation(cx) && chosen {
        return Ok(());
    }
    Err(DevError::new(ErrorKind::Forbidden, format!("{what}: start the app with SIMULACRA_DEV_API=1 and SIMULACRA_DB_PATH naming a throwaway one")))
}

pub fn load(params: &Params, cx: &mut App) -> DevResult<Value> {
    require_throwaway(cx, "fixtures replace everything in the vault")?;
    let name = params.req_str("name")?;
    if !NAMES.contains(&name) {
        return Err(DevError::not_found(format!("no fixture `{name}`; one of {}", NAMES.join(", "))));
    }
    let fixed = params.str("now").map(parse_now).transpose()?;
    let vault = with_view(cx, |view, _, _| view.state.db.clone().ok_or_else(|| DevError::new(ErrorKind::Unavailable, "the app runs without a vault")))?;
    let now = fixed.unwrap_or_else(crate::time::now);
    install(&vault, name, now).map_err(|err| DevError::internal(err.to_string()))?;
    crate::time::fix_now(fixed);
    let state = AppState::from_vault(Ok(vault));
    if let Some(err) = &state.load_error {
        return Err(DevError::internal(err.to_string()));
    }
    let message = format!("loaded {name} as of {now}: {} posts, {} documents, {} profiles", state.posts.len(), state.documents.len(), state.user_profiles.len());
    show(state, cx)?;
    Ok(json!({ "ok": true, "message": message }))
}

fn parse_now(text: &str) -> DevResult<Timestamp> {
    text.parse().map_err(|err| DevError::invalid_params(format!("`now` is not an RFC 3339 time: {err}")))
}

/// Builds the shell around `state` in the main window. Toasts the last data set raised are
/// cleared too, so none shows up in the next screenshot.
fn show(state: AppState, cx: &mut App) -> DevResult<()> {
    let closed = || DevError::new(ErrorKind::Unavailable, "the main window is closed");
    let main = main_window(cx).ok_or_else(closed)?;
    let root = main.root.upgrade().ok_or_else(closed)?;
    let replace = |_, window: &mut gpui_kit::Window, cx: &mut App| {
        window.clear_notifications(cx);
        root.update(cx, |root, cx| root.replace(state, window, cx))
    };
    main.handle.update(cx, replace).map_err(|_| closed())
}
