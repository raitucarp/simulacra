//! To-dos in the shell (D6): clicking a box of one of the user's own posts ticks it, kept
//! with the post without a new version; completing a repeating item says when it comes
//! round next (D8); the composer is handed what completion offers (D11); agents handed a
//! to-do are asked for a progress reply (D12).

use super::super::view::AppView;
use crate::agent::JobKind;
use crate::domain::journey::EventKind;
use crate::domain::symbols::EntryState;
use crate::domain::PostId;
use crate::ui::features::composer::publish_error_message;
use crate::ui::features::post::todo_due_label;
use gpui_kit::*;
use rust_i18n::t;

impl AppView {
    /// Ticks (or unticks) the `index`-th to-do of `id`, saying why when it cannot; a tick that
    /// closes the item (or brings a repeating one round) can be taken back (U-09).
    pub(in crate::ui::features::shell) fn toggle_todo(&mut self, id: &PostId, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        let rounds = |this: &Self| this.state.post_todos(id).get(index).map(|entry| entry.completions);
        let (before, ticks) = (rounds(self), self.state.todo_ticks(id));
        let toggled = self.state.toggle_todo(id, index);
        let came_round = rounds(self) > before;
        if came_round || matches!(toggled, Ok(EntryState::Done)) {
            let round = rounds(self).unwrap_or_default();
            self.record_journey_event(EventKind::Task, format!("{id}#{index}@{round}"), window, cx); // WS4
        }
        let message = match toggled {
            Ok(_) if came_round => self.next_round_text(id, index),
            Ok(EntryState::Done) => Some(t!("todo.undo.done").to_string()),
            Ok(_) => None,
            Err(err) => return self.fail_data(publish_error_message(&err), window, cx),
        };
        if let (Some(message), Some(ticks)) = (message, ticks) {
            self.offer_tick_undo(id, index, ticks, message, window, cx);
        }
        cx.notify();
    }

    /// "Next: Thursday, 2026-11-26" once a repeating item came round again.
    fn next_round_text(&self, id: &PostId, index: usize) -> Option<String> {
        let post = self.state.get_post(id)?;
        let written = crate::time::local_date(post.created_at);
        let due = self.state.post_todos(id).get(index).and_then(|entry| entry.due(written))?;
        Some(t!("todo.repeat.next", when = todo_due_label(due, crate::time::local_now().date())).to_string())
    }
}

impl AppView {
    /// Hands the composer what to-do completion may offer (D11): the contexts the user's to-dos
    /// use and the active network's agents.
    pub(in crate::ui::features::shell) fn hand_completion_sources(&self, cx: &mut Context<Self>) {
        let agents = self.state.current_network_agents().iter().map(|agent| agent.handle.trim_start_matches('@').to_string()).collect();
        let sources = crate::domain::todo::complete::CompletionSources { contexts: self.state.task_contexts(), agents };
        self.composer_modal.update(cx, |panel, _| panel.set_completion_sources(sources));
    }
}

impl AppView {
    /// Asks each agent handed a to-do (D12) for a progress reply to its post, once per item;
    /// an agent already busy is asked on a later heartbeat.
    pub(in crate::ui::features::shell) fn dispatch_delegations(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        for job in self.state.pending_delegations() {
            if !self.pace_has_room() || !self.scheduler.queue.start_now(&job.agent.id) {
                continue;
            }
            let parent = self.state.get_post(&job.post_id).map(|post| self.state.authored(post));
            match (parent, self.state.mark_progress_asked(&job.post_id, job.index)) {
                (Some(parent), Ok(())) => {
                    let network = parent.network_id.clone();
                    self.spawn_standing(job.agent, JobKind::Progress { parent, item: job.item }, network, window, cx);
                }
                (_, result) => {
                    self.scheduler.queue.complete(&job.agent.id);
                    if let Err(err) = result {
                        self.report_storage_failure(&err, window, cx);
                    }
                }
            }
        }
    }
}
