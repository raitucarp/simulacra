//! Vault operations of rules (if-then posts): one startup read, queued writes. The rules
//! themselves are saved as posts.

use super::Vault;
use crate::domain::rules::RuleRun;
use crate::domain::PostId;
use crate::error::Result;

impl Vault {
    /// Queues saving `run` (inserted, or its record replaced).
    pub fn save_rule_run(&self, run: RuleRun) -> Result<()> {
        self.write(move |db| db.save_rule_run(&run))
    }

    /// Queues forgetting the runs of the deleted rule `rule`.
    pub fn delete_rule_runs(&self, rule: PostId) -> Result<()> {
        self.write(move |db| db.delete_rule_runs(&rule))
    }
}

impl Vault {
    /// Queues adding spend to `source`'s row of `day` (P12).
    pub fn add_ai_usage(&self, day: String, source: crate::domain::spend::UsageSource, requests: u32, tokens: u32) -> Result<()> {
        self.write(move |db| db.add_ai_usage(&day, &source, requests, tokens))
    }

    /// The spend of every day from `first_day` on, after every queued write.
    pub fn load_ai_usage(&self, first_day: String) -> Result<Vec<crate::domain::spend::UsageRow>> {
        self.read(move |db| db.load_ai_usage(&first_day))
    }
}
