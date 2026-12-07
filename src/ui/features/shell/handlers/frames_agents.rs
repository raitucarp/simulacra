//! Frames in the shell: "Ask agents to fill in" a frame or one of its places. Each place goes
//! to a different agent that may read the frame and whose engine is ready, one short piece
//! each, through the usual gates: quiet hours, "Ask before spending", today's budget, the
//! queue and the engine's back-off. Their replies land in the place they were asked for.
//! Each agent is told the pieces around its place (a tree's path, the pieces already there,
//! a chain's step before); a chain such as five whys is asked one link at a time.

use super::super::view::AppView;
use crate::agent::JobKind;
use crate::domain::frames::{ask_places, fill_context, fill_in_line_with, mode_of, FillContext, Place, PIECE_WORDS};
use crate::domain::post_actions::ActionPrompt;
use crate::domain::rules::title_of;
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

    /// The places asking the whole of `frame` fills: the shown mode's places, a chain's next.
    fn frame_ask_places(&self, frame: &PostId) -> Vec<Place> {
        let Some((_, spec)) = self.state.frame(frame) else { return Vec::new() };
        ask_places(spec.tool, mode_of(spec), &self.state.frame_pieces(frame))
    }

    /// The agents to ask, the place each fills and what each is told of it: one agent per
    /// place, in order.
    fn frame_jobs(&self, frame: &PostId, place: Option<Place>) -> Vec<(Profile, Place, FillContext)> {
        let Some((post, _)) = self.state.frame(frame) else { return Vec::new() };
        let places = place.map_or_else(|| self.frame_ask_places(frame), |place| vec![place]);
        let pieces = self.state.frame_pieces(frame);
        let text = |id: &PostId| self.state.get_post(id).map(|post| title_of(&post.content));
        let agents = self.state.room_for(post).into_iter().filter(|agent| self.engine_allowed(agent)).cloned();
        agents.zip(places).map(|(agent, place)| {
            let context = fill_context(&place, &pieces, text);
            (agent, place, context)
        }).collect()
    }

    /// Asks agents to fill in `frame` (`None`: every place) or one place of it.
    pub(in crate::ui::features::shell) fn ask_agents_for_frame(&mut self, frame: PostId, place: Option<Place>, window: &mut Window, cx: &mut Context<Self>) {
        if self.state.preferences().agents.is_quiet_at(crate::time::local_now().hour() as u32) {
            return self.notify_data(tr("frames.notice.quiet"), window, cx);
        }
        if place.is_none() && self.frame_ask_places(&frame).is_empty() {
            return self.notify_data(tr("frames.notice.complete"), window, cx);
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
        for (agent, place, context) in jobs {
            let user = fill_in_line_with(tool, &post.content, &place, &context).unwrap_or_default();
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
