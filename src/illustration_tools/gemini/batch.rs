//! Batch mode (half price, results within a day): the JSONL input of a run (one line per job,
//! its id as `key` and the usual `generateContent` body as `request`), the batch saved in
//! `inbox/<pack>/_api/batch.json` until it is collected, its state, and its result lines.

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

/// A submitted batch, kept until its results are saved.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Submitted {
    /// The batch's name, `batches/…`.
    pub name: String,
    pub model: String,
    pub size: String,
    /// `(job id, prompt)` in submission order; the prompt prices a result without usage.
    pub jobs: Vec<(String, String)>,
    pub at: String,
}

/// Where a pack's submitted batch is kept (`pack_inbox` is `inbox/<pack>`).
pub fn submitted_path(pack_inbox: &Path) -> PathBuf {
    pack_inbox.join("_api").join("batch.json")
}

/// One line of the input file.
pub fn jsonl_line(key: &str, request: &Value) -> String {
    json!({ "key": key, "request": request }).to_string()
}

/// Where a batch stands.
#[derive(Debug, Clone, PartialEq)]
pub enum Phase {
    /// Pending or running: its state.
    Waiting(String),
    /// Done: the name of its responses file.
    Succeeded(String),
    /// Failed, cancelled or expired: why.
    Ended(String),
}

/// The first string at one of `pointers`.
fn first_str(value: &Value, pointers: &[&str]) -> Option<String> {
    pointers.iter().find_map(|p| value.pointer(p).and_then(Value::as_str)).map(str::to_string)
}

/// The responses file of a finished batch (the API has used several paths for it).
pub fn responses_file(batch: &Value) -> Option<String> {
    first_str(batch, &["/response/responsesFile", "/dest/fileName", "/metadata/output/responsesFile", "/output/responsesFile", "/response/dest/fileName"])
}

/// Where `batch` (the reply of a batch read) stands.
pub fn phase(batch: &Value) -> Phase {
    let state = first_str(batch, &["/metadata/state", "/state", "/response/state"]).unwrap_or_else(|| "STATE_UNKNOWN".into());
    if let Some(error) = batch.get("error") {
        return Phase::Ended(format!("{state}: {error}"));
    }
    if state.ends_with("SUCCEEDED") {
        return responses_file(batch).map_or_else(|| Phase::Ended(format!("{state} without a responses file")), Phase::Succeeded);
    }
    match ["FAILED", "CANCELLED", "EXPIRED"].iter().any(|end| state.ends_with(end)) {
        true => Phase::Ended(state),
        false => Phase::Waiting(state),
    }
}

/// One result line: its key (when the line carries one) and the reply, or why there is none.
pub type ResultLine = (Option<String>, Result<Value, String>);

/// The result lines of a responses file, blank lines left out.
pub fn result_lines(text: &str) -> Vec<ResultLine> {
    let read = |line: &str| -> ResultLine {
        let Ok(value) = serde_json::from_str::<Value>(line) else { return (None, Err("an unreadable result line".into())) };
        let key = first_str(&value, &["/key", "/metadata/key"]);
        let reply = match (value.get("response"), value.get("error")) {
            (Some(response), _) => Ok(response.clone()),
            (None, Some(error)) => Err(format!("error: {error}")),
            (None, None) => Err("neither a response nor an error".into()),
        };
        (key, reply)
    };
    text.lines().map(str::trim).filter(|line| !line.is_empty()).map(read).collect()
}

/// The job id of result `index`: its key, else the job submitted at that position.
pub fn job_of(line_key: Option<&str>, index: usize, jobs: &[(String, String)]) -> Option<(String, String)> {
    match line_key {
        Some(key) => Some((key.to_string(), jobs.iter().find(|(id, _)| id == key).map(|(_, p)| p.clone()).unwrap_or_default())),
        None => jobs.get(index).cloned(),
    }
}
