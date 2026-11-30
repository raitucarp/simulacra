//! Shots: what one is and how its file is read. Every `docs/capture/shots/*.json` is a list;
//! an entry with `actions` is a shot this pipeline runs (the older prose lists have none).
//!
//! ```json
//! { "id": "menu-post", "subject": "…", "page": "using/posts.mdx", "set": "docs",
//!   "fixture": "demo", "window": [1440, 900],
//!   "actions": [ { "do": "reveal", "post": "demo_p36" },
//!                { "do": "click", "target": "post-overflow-btn-demo_p36" },
//!                { "do": "snapshot", "id": "menu-post", "of": "menu", "padding": 12 } ] }
//! ```

use serde::{Deserialize, Deserializer};
use serde_json::{Map, Value};
use std::path::{Path, PathBuf};

/// Client size of a shot that names none.
pub const WINDOW: (f64, f64) = (1440.0, 900.0);
/// Data set of a shot that names none.
pub const FIXTURE: &str = "demo";

/// What a shot is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Purpose {
    /// Published with the documentation.
    #[default]
    Docs,
    /// Only looked at (the menu check); written with `--out` alone.
    Check,
}

/// One step of a shot: a verb and its parameters.
#[derive(Debug, Clone, PartialEq)]
pub struct Action {
    pub verb: String,
    pub params: Map<String, Value>,
}

impl<'de> Deserialize<'de> for Action {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let mut params = Map::deserialize(deserializer)?;
        match params.remove("do") {
            Some(Value::String(verb)) => Ok(Self { verb, params }),
            _ => Err(serde::de::Error::custom("an action needs a `do`")),
        }
    }
}

/// One shot: a data set, a window size and what to do in it.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Shot {
    pub id: String,
    /// What its pictures must show.
    pub subject: String,
    /// The page that uses it (empty: none yet).
    #[serde(default)]
    pub page: String,
    #[serde(default, rename = "set")]
    pub purpose: Purpose,
    #[serde(default)]
    pub fixture: Option<String>,
    #[serde(default)]
    pub window: Option<(f64, f64)>,
    /// Whether the shot needs the stand-in AI (`docs-capture` serves it on 127.0.0.1 while the shot runs).
    #[serde(default)]
    pub ai: bool,
    pub actions: Vec<Action>,
}

impl Shot {
    pub fn fixture(&self) -> &str {
        self.fixture.as_deref().unwrap_or(FIXTURE)
    }

    pub fn window(&self) -> (f64, f64) {
        self.window.unwrap_or(WINDOW)
    }

    /// The ids of its pictures, in order.
    pub fn pictures(&self) -> Vec<&str> {
        let snapshots = self.actions.iter().filter(|action| action.verb == super::step::SNAPSHOT);
        snapshots.map(|action| action.params.get("id").and_then(Value::as_str).unwrap_or_default()).collect()
    }
}

/// The shots of one file's text.
pub fn parse(text: &str) -> Result<Vec<Shot>, String> {
    let entries: Vec<Value> = serde_json::from_str(text).map_err(|err| err.to_string())?;
    let runnable = entries.into_iter().filter(|entry| entry.get("actions").is_some());
    runnable
        .map(|entry| {
            let id = entry.get("id").and_then(Value::as_str).unwrap_or("?").to_string();
            serde_json::from_value(entry).map_err(|err| format!("{id}: {err}"))
        })
        .collect()
}

/// Every shot of the files in `folder`, in file name order.
pub fn load(folder: &Path) -> Result<Vec<Shot>, String> {
    let listed = std::fs::read_dir(folder).map_err(|err| format!("{}: {err}", folder.display()))?;
    let mut files: Vec<PathBuf> = listed.filter_map(|entry| entry.ok().map(|entry| entry.path())).filter(|path| path.extension().is_some_and(|ext| ext == "json")).collect();
    files.sort();
    let mut shots = Vec::new();
    for file in files {
        let text = std::fs::read_to_string(&file).map_err(|err| format!("{}: {err}", file.display()))?;
        shots.extend(parse(&text).map_err(|err| format!("{}: {err}", file.display()))?);
    }
    Ok(shots)
}
