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
