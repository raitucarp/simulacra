//! Frames in the shell: "Ask agents to fill in" a frame or one of its places. Each place goes
//! to a different agent that may read the frame and whose engine is ready, one short piece
//! each, through the usual gates: quiet hours, "Ask before spending", today's budget, the
//! queue and the engine's back-off. Their replies land in the place they were asked for.

use super::super::view::AppView;
use crate::agent::JobKind;
use crate::domain::frames::{context_line, fill_in_with, places_to_fill, Place, ToolKey, PIECE_WORDS};
use crate::domain::rules::title_of;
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

    /// The agents to ask and the place each fills: one agent per place, in order.
    fn frame_jobs(&self, frame: &PostId, place: Option<Place>) -> Vec<(Profile, Place)> {
        let Some((post, spec)) = self.state.frame(frame) else { return Vec::new() };
        let places: Vec<Place> = match place {
            Some(place) => vec![place],
            None => places_to_fill(spec.tool, &self.state.frame_pieces(frame).into_iter().map(|piece| piece.place).collect::<Vec<_>>()),
        };
        let agents = self.state.room_for(post).into_iter().filter(|agent| self.engine_allowed(agent)).cloned();
        agents.zip(places).collect()
    }

    /// What `place` of `frame` needs to know of its other pieces (a table cell's heads).
    fn frame_context(&self, frame: &PostId, tool: ToolKey, place: &Place) -> String {
        let texts: Vec<(Place, String)> = self.state.frame_pieces(frame).into_iter().filter_map(|piece| Some((piece.place, title_of(&self.state.get_post(&piece.id)?.content)))).collect();
        let pieces: Vec<(&Place, &str)> = texts.iter().map(|(place, text)| (place, text.as_str())).collect();
        context_line(tool, place, &pieces)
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
            let context = self.frame_context(&frame, tool, &place);
            let user = fill_in_with(tool, &post.content, &place, &context).unwrap_or_default();
            if self.charge_ai_request(&ActionPrompt { system: String::new(), user }, PIECE_TOKENS).is_err() {
                self.notify_data(tr("frames.notice.budget"), window, cx);
                break;
            }
            if !self.scheduler.queue.start_now(&agent.id) {
                continue;
            }
            names.push(agent.name.clone());
            self.spawn_generation(agent, JobKind::Frame { parent: parent.clone(), tool, place, context }, post.network_id.clone(), window, cx);
        }
        if !names.is_empty() {
            self.notify_data(t!("frames.notice.asked", names = names.join(", ")).to_string(), window, cx);
        }
    }
}
