//! Frames in the shell: "Ask agents to fill in" a frame or one of its places. Each place goes
//! to a different agent that may read the frame and whose engine is ready, one short piece
//! each, through the usual gates: quiet hours, "Ask before spending", today's budget, the
//! queue and the engine's back-off. Their replies land in the place they were asked for.
//! Each agent is told the pieces around its place (a tree's path, the pieces already there).
//! A tool whose places are steps taken in order is filled one step at a time, built on what
//! the steps before it hold; a levels tool one level at a time, in its own order; a chain
//! such as five whys one link at a time.

use super::super::view::AppView;
use crate::agent::JobKind;
use crate::domain::frames::{ask_places, fill_context, fill_in_line_with, fill_order, levels_so_far, mode_of, next_step, places_to_ask, so_far_line, steps, FillContext, Place, ToolKey, PIECE_WORDS};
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

    /// The places to fill when no one place is named: the shown mode's places (a chain's next
    /// link only); for steps taken in order only the next step (`None` once every step of a
    /// tool that does not loop is done); for a levels tool only its next level.
    fn frame_places(&self, frame: &PostId) -> Option<Vec<Place>> {
        let spec = self.state.frame(frame)?.1;
        if !fill_order(spec.tool).is_empty() {
            let written = self.state.frame_piece_texts(frame);
            return Some(places_to_ask(spec.tool, |at| written.iter().filter(|(place, _)| place == at).count()));
        }
        if !steps::is_ordered(spec.tool) {
            return Some(ask_places(spec.tool, mode_of(spec), &self.state.frame_pieces(frame)));
        }
        let written = self.state.frame_piece_texts(frame);
        next_step(spec.tool, |place| written.iter().any(|(at, _)| at == place)).map(|region| vec![region.place.clone()])
    }

    /// The agents to ask, the place each fills and what each is told of it (a tree's path and
    /// the pieces already there; the steps before a step): one agent per place, in order.
    fn frame_jobs(&self, frame: &PostId, places: Vec<Place>) -> Vec<(Profile, Place, FillContext, String)> {
        let Some((post, spec)) = self.state.frame(frame) else { return Vec::new() };
        let (tool, pieces) = (spec.tool, self.state.frame_pieces(frame));
        let ordered = steps::is_ordered(tool) || !fill_order(tool).is_empty();
        let written = if ordered { self.state.frame_piece_texts(frame) } else { Vec::new() };
        let text = |id: &PostId| self.state.get_post(id).map(|post| title_of(&post.content));
        let agents = self.state.room_for(post).into_iter().filter(|agent| self.engine_allowed(agent)).cloned();
        agents.zip(places).map(|(agent, place)| {
            let context = if ordered { FillContext::default() } else { fill_context(&place, &pieces, text) };
            let so_far = so_far(tool, &place, &written);
            (agent, place, context, so_far)
        }).collect()
    }

    /// Asks agents to fill in `frame` (`None`: every place) or one place of it.
    pub(in crate::ui::features::shell) fn ask_agents_for_frame(&mut self, frame: PostId, place: Option<Place>, window: &mut Window, cx: &mut Context<Self>) {
        if self.state.preferences().agents.is_quiet_at(crate::time::local_now().hour() as u32) {
            return self.notify_data(tr("frames.notice.quiet"), window, cx);
        }
        let Some(places) = place.clone().map(|place| vec![place]).or_else(|| self.frame_places(&frame)) else {
            return self.notify_data(tr("frames.notice.steps_done"), window, cx);
        };
        if places.is_empty() {
            return self.notify_data(tr("frames.notice.complete"), window, cx);
        }
        let jobs = self.frame_jobs(&frame, places);
        let Some((post, tool)) = self.state.frame(&frame).map(|(post, spec)| (post.clone(), spec.tool)) else { return };
        if jobs.is_empty() {
            return self.notify_data(tr("frames.notice.nobody"), window, cx);
        }
        let again = frame.clone();
        if self.confirm_spend(SpendEstimate::requests(jobs.len() as u32), Box::new(move |this, window, cx| this.ask_agents_for_frame(again, place, window, cx)), cx) {
            return;
        }
        let (parent, mut names) = (self.state.authored(&post), Vec::new());
        for (agent, place, context, so_far) in jobs {
            let user = fill_in_line_with(tool, &post.content, &place, &context).unwrap_or_default();
            if self.charge_ai_request(&ActionPrompt { system: String::new(), user }, PIECE_TOKENS).is_err() {
                self.notify_data(tr("frames.notice.budget"), window, cx);
                break;
            }
            if !self.scheduler.queue.start_now(&agent.id) {
                continue;
            }
            names.push(agent.name.clone());
            self.spawn_generation(agent, JobKind::Frame { parent: parent.clone(), tool, place, context, so_far }, post.network_id.clone(), window, cx);
        }
        if !names.is_empty() {
            self.notify_data(t!("frames.notice.asked", names = names.join(", ")).to_string(), window, cx);
        }
    }
}

/// What an agent filling `place` of a `tool` frame is shown of the pieces `written` so far.
fn so_far(tool: ToolKey, place: &Place, written: &[(Place, String)]) -> String {
    if fill_order(tool).is_empty() {
        return so_far_line(tool, place, written);
    }
    levels_so_far(tool, place, written).unwrap_or_default()
}
