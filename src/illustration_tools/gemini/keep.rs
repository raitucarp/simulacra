//! Keeping one reply, alone or from a batch: its image saved as `inbox/<pack>/<id>.<ext>` for
//! `illustration-process`, and what it cost recorded in the ledger.

use super::cost::{actual, usd, BATCH_SHARE};
use super::ledger::{append, ledger_path, record, total};
use super::response::{ext_of, parse, Reply};
use crate::illustration_tools::paths::join_key;
use serde_json::Value;
use std::path::Path;

/// Where replies go and how they are priced.
pub struct Keeper<'a> {
    /// `inbox/<pack>`.
    pub inbox: &'a Path,
    pub model: &'a str,
    pub size: &'a str,
    /// Batch replies cost half.
    pub batch: bool,
}

impl Keeper<'_> {
    /// Saves the image of `reply` to job `id` (sent with `prompt`) and records its cost; what
    /// happened, as one line.
    pub fn keep(&self, id: &str, prompt: &str, reply: Result<Value, String>) -> String {
        let (usage, image) = match reply.and_then(|json| parse(&json)) {
            Ok(Reply::Image { mime, bytes, usage }) => (usage, Some((mime, bytes))),
            Ok(Reply::NoImage { reason, usage }) => {
                println!("  {id}: no image ({reason})");
                (usage, None)
            }
            Err(error) => return format!("  {id}: {error}"),
        };
        if let Some((mime, bytes)) = &image {
            let to = join_key(self.inbox, &format!("{id}.{}", ext_of(mime)));
            let saved = std::fs::create_dir_all(to.parent().unwrap_or(Path::new("."))).and_then(|()| std::fs::write(&to, bytes));
            match saved {
                Ok(()) => println!("  {id}: saved {}", to.display()),
                Err(e) => println!("  {id}: cannot save {}: {e}", to.display()),
            }
        }
        let share = if self.batch { BATCH_SHARE } else { 1.0 };
        let cost = actual(&usage, prompt, self.size, image.is_some()) * share;
        let ledger = ledger_path(self.inbox);
        if let Err(e) = append(&ledger, &record(id, self.model, self.size, &usage, cost, self.batch)) {
            println!("  {id}: {e}");
        }
        format!("  {id}: {} (spent so far: {})", usd(cost), usd(total(&ledger)))
    }
}
