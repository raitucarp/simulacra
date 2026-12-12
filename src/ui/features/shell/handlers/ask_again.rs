//! U-17: "Ask <agent> again" on an agent's post. The same agent is asked for the same thing (the
//! same parent, topic, to-do or lens) through the plumbing a failed run's Retry uses (#447): the
//! generation queue, then `spawn_generation_as` with the job's [`JobKind`], so a failure is
//! kept as a failed run with Retry. The new answer is posted beside the old one: an agent's
//! posts are never edited, so nothing is replaced.

use super::super::view::AppView;
use super::failed_runs::Asked;
use super::spend_agents::SpendOrigin;
use crate::agent::JobKind;
use crate::domain::document::DocumentId;
use crate::domain::post::{repeat_ask, AiAsk, PostSeed};
use crate::domain::{Post, PostId};
use gpui_kit::*;
use rust_i18n::t;

impl AppView {
    /// The job that asks `post`'s agent again (`None`: it cannot be, or what it answered is gone).
    fn ask_again_kind(&self, post: &Post) -> Option<JobKind> {
        let parent = post.reply_to_id.as_ref().and_then(|id| self.state.get_post(id)).map(|parent| self.state.authored(parent));
        Some(match repeat_ask(post)? {
            AiAsk::NewPost { topic, document } => JobKind::NewPost(PostSeed { topic, document: document.map(DocumentId::new) }.resolve(&self.state.documents)),
            AiAsk::Progress { item } => JobKind::Progress { parent: parent?, item },
            AiAsk::Lens => JobKind::Lens { parent: parent?, lens: post.extras.lens? },
            _ => JobKind::Reply(parent?),
        })
    }

    /// Asks the agent who wrote post `id` again, after the spend check.
    pub(in crate::ui::features::shell) fn ask_again(&mut self, id: &PostId, window: &mut Window, cx: &mut Context<Self>) {
        let Some(post) = self.state.get_post(id).cloned() else { return };
        let agent = self.state.author_of(&post).clone();
        let Some(kind) = agent.is_agent().then(|| self.ask_again_kind(&post)).flatten() else {
            return self.notify_data(t!("provenance.cannot_ask").to_string(), window, cx);
        };
        let again = id.clone();
        let estimate = self.agent_estimate(&agent, &kind, &post.network_id); // P12: its real cost and model
        if self.confirm_spend(estimate, Box::new(move |this, window, cx| this.ask_again(&again, window, cx)), cx) {
            return;
        }
        if !self.scheduler.queue.start_now(&agent.id) {
            return self.notify_data(t!("ai_failure.busy", name = agent.name.as_str()).to_string(), window, cx);
        }
        self.notify_data(t!("provenance.asking", name = agent.name.as_str()).to_string(), window, cx);
        self.spawn_generation_as(agent, Asked { kind, network: post.network_id.clone(), retry: true, origin: SpendOrigin::Asked }, window, cx);
        cx.notify();
    }
}
