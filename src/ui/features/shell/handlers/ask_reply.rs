//! P18 (U-47): "Ask an agent to reply" on the "No replies yet" card. Of the agents that may read
//! the post (never its author), the one whose knowledge fits it best, as "Ask the room" routes a
//! question, is asked for one reply: through the spend check, the queue and the failed-run
//! plumbing "Ask again" uses, so a failure is kept with Retry. Nothing is recorded as a question.

use super::super::view::AppView;
use super::failed_runs::Asked;
use super::spend_agents::SpendOrigin;
use crate::agent::JobKind;
use crate::domain::{Post, PostId, Profile};
use gpui_kit::*;
use rust_i18n::t;

impl AppView {
    /// The agents that may answer `post`, best fit first; ready ones (a key, not backing off,
    /// not writing) before the rest.
    fn reply_candidates(&self, post: &Post) -> Vec<Profile> {
        let ranked = self.route_question(post);
        let rank = |agent: &Profile| ranked.iter().position(|asked| asked.agent == agent.id).unwrap_or(usize::MAX);
        let mut room: Vec<Profile> = self.state.room_for(post).into_iter().filter(|agent| agent.id != post.author_id).cloned().collect();
        room.sort_by_key(|agent| (!self.engine_allowed(agent) || self.scheduler.queue.is_in_flight(&agent.id), rank(agent)));
        room
    }

    /// Asks the best-fitting agent to reply to post `id`, after the spend check.
    pub(in crate::ui::features::shell) fn ask_agent_to_reply(&mut self, id: &PostId, window: &mut Window, cx: &mut Context<Self>) {
        let Some(post) = self.state.get_post(id).filter(|post| !post.is_locked()).cloned() else { return };
        let Some(agent) = self.reply_candidates(&post).into_iter().next() else {
            return self.notify_data(t!("posts.question.nobody").to_string(), window, cx);
        };
        let kind = JobKind::Reply(self.state.authored(&post));
        let again = id.clone();
        let estimate = self.agent_estimate(&agent, &kind, &post.network_id);
        if self.confirm_spend(estimate, Box::new(move |this, window, cx| this.ask_agent_to_reply(&again, window, cx)), cx) {
            return;
        }
        if !self.scheduler.queue.start_now(&agent.id) {
            return self.notify_data(t!("ai_failure.busy", name = agent.name.as_str()).to_string(), window, cx);
        }
        self.notify_data(t!("empty.grounding.asking", name = agent.name.as_str()).to_string(), window, cx);
        self.feed.selected_thread_post_id = Some(id.clone());
        self.spawn_generation_as(agent, Asked { kind, network: post.network_id.clone(), retry: true, origin: SpendOrigin::Asked }, window, cx);
        cx.notify();
    }
}
