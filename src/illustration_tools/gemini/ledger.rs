//! `inbox/<pack>/_api/ledger.jsonl`: one line per request (`job`, `model`, `size`,
//! `usageMetadata`, `cost_usd`, `at`) and the running total. The key is never written.

use serde_json::{json, Value};
use std::io::Write;
use std::path::{Path, PathBuf};

/// The ledger of a pack (`pack_inbox` is `inbox/<pack>`; the tools ignore `_` folders).
pub fn ledger_path(pack_inbox: &Path) -> PathBuf {
    pack_inbox.join("_api").join("ledger.jsonl")
}

/// The ledger line of one request (`batch` when it went through batch mode).
pub fn record(job: &str, model: &str, size: &str, usage: &Value, cost_usd: f64, batch: bool) -> Value {
    json!({ "job": job, "model": model, "size": size, "batch": batch, "usageMetadata": usage, "cost_usd": cost_usd, "at": jiff::Timestamp::now().to_string() })
}

/// Appends `line` to the ledger at `path`.
pub fn append(path: &Path, line: &Value) -> Result<(), String> {
    let fail = |e: std::io::Error| format!("{}: {e}", path.display());
    std::fs::create_dir_all(path.parent().unwrap_or(Path::new("."))).map_err(fail)?;
    let mut file = std::fs::OpenOptions::new().create(true).append(true).open(path).map_err(fail)?;
    writeln!(file, "{line}").map_err(fail)
}

/// Total `cost_usd` of every line of the ledger at `path` (0 when there is none).
pub fn total(path: &Path) -> f64 {
    let text = std::fs::read_to_string(path).unwrap_or_default();
    text.lines().filter_map(|line| serde_json::from_str::<Value>(line).ok()).filter_map(|line| line.get("cost_usd").and_then(Value::as_f64)).sum()
}
