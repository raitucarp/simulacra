//! Taking a run back: each step it kept is applied in turn, as the end of a chain (so taking
//! it back never sets off another rule). A step whose post has gone is passed over. Steps
//! only the shell can take (unfiling) are handed back.

use super::super::AppState;
use crate::domain::rules::{RuleCause, UndoStep, MAX_CHAIN};
use crate::error::{AppError, Result};
use jiff::Timestamp;

impl AppState {
    /// Takes run `id` back; returns the steps the shell takes (unfiling).
    pub fn undo_rule_run(&mut self, id: &str, now: Timestamp) -> Result<Vec<UndoStep>> {
        let run = self.rules.log.get_mut(id).cloned().filter(|run| run.can_undo()).ok_or(AppError::EmptyContent)?;
        self.rules.cause = Some(RuleCause { rule: run.rule.clone(), depth: MAX_CHAIN });
        let shell = run.undo.iter().filter(|step| !self.undo_step(step, now)).cloned().collect();
        self.rules.cause = None;
        self.keep_rule_run(crate::domain::rules::RuleRun { undone: true, ..run });
        Ok(shell)
    }

    /// Applies `step`; `false` when only the shell can.
    fn undo_step(&mut self, step: &UndoStep, now: Timestamp) -> bool {
        let _ = match step {
            UndoStep::Delete(post) => self.delete_post(post),
            UndoStep::Text { post, text } => self.edit_post_version(post, &super::super::PostEdit::text(text.clone()), now).map(|_| ()),
            UndoStep::State { post, state } => self.set_entry_state(post, *state, now).map(|_| ()),
            UndoStep::Garden { post, stage } => self.set_garden(post, *stage, now).map(|_| ()),
            UndoStep::LeaveSeries(post) => self.leave_series(post),
            UndoStep::Unarchive(post) => self.set_archived(post, false).map(|_| ()),
            UndoStep::Reopen(post) => self.reopen_question(post),
            UndoStep::Unfile { .. } => return false,
        };
        true
    }
}
