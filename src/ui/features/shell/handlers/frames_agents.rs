//! Frames in the shell: "Ask agents to fill in" a frame or one of its places. Each place goes
//! to a different agent that may read the frame and whose engine is ready, one short piece
//! each, through the usual gates: quiet hours, "Ask before spending", today's budget, the
//! queue and the engine's back-off. Their replies land in the place they were asked for.

use super::super::view::AppView;
use crate::agent::JobKind;
use crate::domain::frames::{fill_in_line, places_to_ask, so_far_line, Place, ToolKey, PIECE_WORDS};
use crate::domain::post_actions::ActionPrompt;
use crate::domain::spend::SpendEstimate;
use crate::domain::{PostId, Profile};
use crate::ui::features::data::tr;
use gpui_kit::*;
use rust_i18n::t;

/// The answer one piece may take, in tokens (a sentence of [`PIECE_WORDS`] words, with room).
const PIECE_TOKENS: u32 = PIECE_WORDS as u32 * 4;

impl AppView {
    /// Whether `agent`'s engine may write now (it has a key and is not backing off).
    pub(in crate::ui::features::shell) fn frame_engine_allowed(&self, agent: &Profile) -> bool {
        self.engine_allowed(agent)
    }

    /// The agents to ask and the place each fills: one agent per place, in order (a levels
    /// tool asks only for its next level).
    fn frame_jobs(&self, frame: &PostId, place: Option<Place>) -> Vec<(Profile, Place)> {
        let Some((post, spec)) = self.state.frame(frame) else { return Vec::new() };
        let pieces = self.state.frame_pieces(frame);
        let places: Vec<Place> = match place {
            Some(place) => vec![place],
            None => places_to_ask(spec.tool, |at| pieces.iter().filter(|piece| &piece.place == at).count()),
        };
        let agents = self.state.room_for(post).into_iter().filter(|agent| self.engine_allowed(agent)).cloned();
        agents.zip(places).collect()
    }

    /// What an agent filling `place` is shown of the frame so far (levels tools; else empty).
    fn frame_so_far(&self, frame: &PostId, tool: ToolKey, place: &Place) -> String {
        let first_line = |id: &PostId| self.state.get_post(id).map(|post| post.content.lines().find(|line| !line.trim().is_empty()).unwrap_or_default().to_string());
        let pieces: Vec<(Place, String)> = self.state.frame_pieces(frame).into_iter().filter_map(|piece| Some((piece.place.clone(), first_line(&piece.id)?))).collect();
        so_far_line(tool, place, &pieces).unwrap_or_default()
    }

    /// Asks agents to fill in `frame` (`None`: every place) or one place of it.
    pub(in crate::ui::features::shell) fn ask_agents_for_frame(&mut self, frame: PostId, place: Option<Place>, window: &mut Window, cx: &mut Context<Self>) {
        if self.state.preferences().agents.is_quiet_at(crate::time::local_now().hour() as u32) {
            return self.notify_data(tr("frames.notice.quiet"), window, cx);
        }
        let jobs = self.frame_jobs(&frame, place.clone());
        let Some((post, tool)) = self.state.frame(&frame).map(|(post, spec)| (post.clone(), spec.tool)) else { return };
        if jobs.is_empty() {
            return self.notify_data(tr("frames.notice.nobody"), window, cx);
        }
        let again = frame.clone();
        if self.confirm_spend(SpendEstimate::requests(jobs.len() as u32), Box::new(move |this, window, cx| this.ask_agents_for_frame(again, place, window, cx)), cx) {
            return;
        }
        let (parent, mut names) = (self.state.authored(&post), Vec::new());
        for (agent, place) in jobs {
            let user = fill_in_line(tool, &post.content, &place).unwrap_or_default();
            if self.charge_ai_request(&ActionPrompt { system: String::new(), user }, PIECE_TOKENS).is_err() {
                self.notify_data(tr("frames.notice.budget"), window, cx);
                break;
            }
            if !self.scheduler.queue.start_now(&agent.id) {
                continue;
            }
            names.push(agent.name.clone());
            let so_far = self.frame_so_far(&frame, tool, &place);
            self.spawn_generation(agent, JobKind::Frame { parent: parent.clone(), tool, place, so_far }, post.network_id.clone(), window, cx);
        }
        if !names.is_empty() {
            self.notify_data(t!("frames.notice.asked", names = names.join(", ")).to_string(), window, cx);
        }
    }
}
