//! `files.import`: files handed to the window as if they were dropped on it (attached to the
//! open composer, otherwise queued for the import sheet). Only for an app started for
//! automation on a database named for it, like `fixtures.load`.

use super::fixtures::require_throwaway;
use super::window::with_view;
use crate::devapi::error::{DevError, DevResult};
use crate::devapi::params::Params;
use gpui_kit::App;
use serde_json::{json, Value};
use std::path::PathBuf;

pub fn import(params: &Params, cx: &mut App) -> DevResult<Value> {
    require_throwaway(cx, "importing files names paths on this computer")?;
    let paths: Vec<PathBuf> = params.strs("paths").into_iter().map(PathBuf::from).collect();
    if paths.is_empty() {
        return Err(DevError::invalid_params("`paths` names at least one file"));
    }
    if let Some(missing) = paths.iter().find(|path| !path.is_file()) {
        return Err(DevError::not_found(format!("no file {}", missing.display())));
    }
    let count = paths.len();
    with_view(cx, |view, window, cx| {
        view.drop_files(paths, window, cx);
        Ok(json!({ "ok": true, "message": format!("handed {count} file(s) to the window") }))
    })
}
