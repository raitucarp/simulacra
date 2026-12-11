//! Alchemy in the shell: "Ask agents" for a graph's AI nodes. Each waiting request goes to
//! the agent it names (Answer as) or to the next agent that may read the graph and whose
//! engine is ready, through the usual gates: quiet hours, "Ask before spending", today's
//! budget, the queue and the engine's back-off. Answers come back marked and land in the
//! graph's answers (see `answer_alchemy`), never in the feed.

use super::super::view::AppView;
use crate::agent::JobKind;
use crate::domain::alchemy::AiRequest;
use crate::domain::post_actions::ActionPrompt;
use crate::domain::spend::SpendEstimate;
use crate::domain::{PostId, Profile};
use crate::ui::features::alchemy::labels::tr;
use gpui_kit::*;

/// The answer one request may take, in tokens.
const ANSWER_TOKENS: u32 = 600;

impl AppView {
    fn alchemy_told(&mut self, started: usize, notice: Option<String>, cx: &mut Context<Self>) {
        if let Some(host) = &self.alchemy {
            host.panel.update(cx, |panel, cx| panel.asking(started, notice, cx));
        }
    }

    /// The agents that may answer for graph `graph` now.
    fn alchemy_agents(&self, graph: &PostId) -> Vec<Profile> {
        let Some(post) = self.state.get_post(graph) else { return Vec::new() };
        self.state.room_for(post).into_iter().filter(|agent| self.engine_allowed(agent)).cloned().collect()
    }

    /// Asks agents for `requests` of graph `graph`.
    pub(in crate::ui::features::shell) fn ask_agents_for_alchemy(&mut self, graph: PostId, requests: Vec<AiRequest>, window: &mut Window, cx: &mut Context<Self>) {
        if self.state.preferences().agents.is_quiet_at(crate::time::local_now().hour() as u32) {
            return self.alchemy_told(0, Some(tr("alchemy.notice.quiet")), cx);
        }
        let agents = self.alchemy_agents(&graph);
        let Some(post) = self.state.get_post(&graph).cloned().filter(|_| !agents.is_empty()) else {
            return self.alchemy_told(0, Some(tr("alchemy.notice.nobody")), cx);
        };
        let (again, retry) = (graph.clone(), requests.clone());
        if self.confirm_spend(SpendEstimate::requests(requests.len() as u32), Box::new(move |this, window, cx| this.ask_agents_for_alchemy(again, retry, window, cx)), cx) {
            return self.alchemy_told(0, None, cx);
        }
        let (parent, mut started, mut notice) = (self.state.authored(&post), 0, None);
        for (index, request) in requests.into_iter().enumerate() {
            let named = request.agent.as_ref().and_then(|id| agents.iter().find(|agent| agent.id.as_str() == id));
            let Some(agent) = named.or_else(|| agents.get(index % agents.len())).cloned() else { continue };
            if self.charge_ai_request(&ActionPrompt { system: String::new(), user: request.prompt() }, ANSWER_TOKENS).is_err() {
                notice = Some(tr("alchemy.notice.budget"));
                break;
            }
            if !self.scheduler.queue.start_now(&agent.id) {
                notice = Some(tr("alchemy.notice.busy"));
                continue;
            }
            started += 1;
            if let Some(host) = self.alchemy.as_mut() {
                host.asked.insert((graph.clone(), request.key.clone())); // U-14: Stop forgets it
            }
            self.spawn_generation(agent, JobKind::Alchemy { parent: parent.clone(), request }, post.network_id.clone(), window, cx);
        }
        self.alchemy_told(started, notice, cx);
    }
}
