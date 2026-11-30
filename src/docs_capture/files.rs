//! Sample files of the shots (`docs/capture/files/`): `import` names them relative to that
//! folder, and `{files}` in typed text stands for the folder (for example `{files}/picture.png`
//! in the image path field).

use super::FILES_DIR;
use serde_json::{Map, Value};
use std::path::{Path, PathBuf};

/// What `{files}` stands for in text.
pub const PLACEHOLDER: &str = "{files}";
/// The method that takes the files.
const IMPORT: &str = "files.import";

/// The sample folder as an absolute path.
pub fn root() -> PathBuf {
    std::path::absolute(FILES_DIR).unwrap_or_else(|_| PathBuf::from(FILES_DIR))
}

/// The folder in the form typed into a field: forward slashes only.
fn typed(root: &Path) -> String {
    root.to_string_lossy().replace(std::path::MAIN_SEPARATOR, "/")
}

/// Fills in the absolute paths of the sample files: relative `paths` of an import, and
/// `{files}` in any text.
pub fn resolve(method: &str, params: &mut Map<String, Value>) {
    let root = root();
    if method == IMPORT {
        if let Some(Value::Array(paths)) = params.get_mut("paths") {
            for path in paths.iter_mut() {
                if let Some(relative) = path.as_str().filter(|path| !Path::new(path).is_absolute()) {
                    *path = Value::String(root.join(relative).to_string_lossy().into_owned());
                }
            }
        }
    }
    for value in params.values_mut() {
        if let Value::String(text) = value {
            *text = text.replace(PLACEHOLDER, &typed(&root));
        }
    }
}

/// The sample files an import names that are not in the folder.
pub fn missing(params: &Map<String, Value>) -> Vec<String> {
    let names = params.get("paths").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str);
    names.filter(|name| Path::new(name).is_relative() && !root().join(name).is_file()).map(str::to_string).collect()
}
