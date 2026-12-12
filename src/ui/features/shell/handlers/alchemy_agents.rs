//! Alchemy in the shell: "Ask agents" for a graph's AI nodes. Each waiting request goes to
//! the agent it names (Answer as) or to the next agent that may read the graph and whose
//! engine is ready, through the usual gates: quiet hours, "Ask before spending", today's
//! budget, the queue and the engine's back-off. Answers come back marked and land in the
//! graph's answers (see `answer_alchemy`), never in the feed.

use super::super::view::AppView;
use crate::agent::JobKind;
use crate::domain::alchemy::AiRequest;
use crate::domain::{PostId, Profile};
use crate::ui::features::alchemy::labels::tr;
use gpui_kit::*;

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
        let parent = self.state.authored(&post);
        let asks: Vec<(Profile, JobKind)> = requests.iter().enumerate().filter_map(|(index, request)| {
            let named = request.agent.as_ref().and_then(|id| agents.iter().find(|agent| agent.id.as_str() == id));
            named.or_else(|| agents.get(index % agents.len())).map(|agent| (agent.clone(), JobKind::Alchemy { parent: parent.clone(), request: request.clone() }))
        }).collect();
        let (again, retry) = (graph.clone(), requests);
        if self.confirm_spend(self.asks_estimate(&asks, &post.network_id), Box::new(move |this, window, cx| this.ask_agents_for_alchemy(again, retry, window, cx)), cx) {
            return self.alchemy_told(0, None, cx);
        }
        let (mut started, mut notice) = (0, None);
        for (agent, kind) in asks {
            if !self.scheduler.queue.start_now(&agent.id) {
                notice = Some(tr("alchemy.notice.busy"));
                continue;
            }
            let JobKind::Alchemy { request, .. } = &kind else { continue };
            if let Some(host) = self.alchemy.as_mut() {
                host.asked.insert((graph.clone(), request.key.clone())); // U-14: Stop forgets it
            }
            if !self.spawn_generation(agent, kind, post.network_id.clone(), window, cx) {
                notice = Some(tr("alchemy.notice.budget")); // P12: refused before it was sent
                break;
            }
            started += 1;
        }
        self.alchemy_told(started, notice, cx);
    }
}
