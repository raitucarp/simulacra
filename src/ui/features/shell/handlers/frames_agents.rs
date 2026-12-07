//! Frames in the shell: "Ask agents to fill in" a frame or one of its places. Each place goes
//! to a different agent that may read the frame and whose engine is ready, one short piece
//! each, through the usual gates: quiet hours, "Ask before spending", today's budget, the
//! queue and the engine's back-off. Their replies land in the place they were asked for. A tool
//! whose places are steps taken in order is filled one step at a time: the next step, built
//! on what the steps before it hold; a levels tool one level at a time, in its own order.

use super::super::view::AppView;
use crate::agent::JobKind;
use crate::domain::frames::{agent_line, context_line, fill_order, levels_so_far, link_style, next_step, places_to_ask, places_to_fill, regions, so_far_line, steps, Place, Shape, ToolKey, PIECE_WORDS};
use crate::domain::post_actions::ActionPrompt;
use crate::domain::spend::SpendEstimate;
use crate::domain::{PostId, Profile};
use crate::ui::features::data::tr;
use gpui_kit::*;
use rust_i18n::t;

/// The answer one piece may take, in tokens (a sentence of [`PIECE_WORDS`] words, with room;
/// a map piece adds its reason and link line).
const PIECE_TOKENS: u32 = PIECE_WORDS as u32 * 4;
const MAP_PIECE_TOKENS: u32 = PIECE_TOKENS * 3;
/// Agents asked at once to add elements to a map-shaped board (its one place).
const MAP_AGENTS: usize = 3;

impl AppView {
    /// Whether `agent`'s engine may write now (it has a key and is not backing off).
    pub(in crate::ui::features::shell) fn frame_engine_allowed(&self, agent: &Profile) -> bool {
        self.engine_allowed(agent)
    }

    /// The places to fill when no one place is named: every place (on a table, its empty scores
    /// or next values, a new row and a new column); for steps taken in order
    /// only the next step (`None` once every step of a tool that does not loop is done); for a
    /// levels tool only its next level; a map's one place up to [`MAP_AGENTS`] times (each agent
    /// adds an element).
    fn frame_places(&self, frame: &PostId) -> Option<Vec<Place>> {
        let tool = self.state.frame(frame)?.1.tool;
        let fixed = regions(tool).iter().map(|region| region.place.clone());
        if link_style(tool).is_some() {
            return Some(fixed.cycle().take(MAP_AGENTS).collect());
        }
        if !fill_order(tool).is_empty() {
            let written = self.state.frame_piece_texts(frame);
            return Some(places_to_ask(tool, |at| written.iter().filter(|(place, _)| place == at).count()));
        }
        let written = self.state.frame_piece_texts(frame);
        if !steps::is_ordered(tool) {
            return Some(places_to_fill(tool, &written.into_iter().map(|(place, _)| place).collect::<Vec<_>>()));
        }
        next_step(tool, |place| written.iter().any(|(at, _)| at == place)).map(|region| vec![region.place.clone()])
    }

    /// The agents to ask, the place each fills and what the steps before it hold: one agent
    /// per place, in order.
    fn frame_jobs(&self, frame: &PostId, places: Vec<Place>) -> Vec<(Profile, Place, String)> {
        let Some((post, spec)) = self.state.frame(frame) else { return Vec::new() };
        let ordered = steps::is_ordered(spec.tool) || !fill_order(spec.tool).is_empty() || spec.tool.shape() == Shape::Table;
        let written = if ordered { self.state.frame_piece_texts(frame) } else { Vec::new() };
        let agents = self.state.room_for(post).into_iter().filter(|agent| self.engine_allowed(agent)).cloned();
        agents.zip(places).map(|(agent, place)| (agent, place.clone(), so_far(spec.tool, &place, &written))).collect()
    }

    /// Asks agents to fill in `frame` (`None`: every place) or one place of it.
    pub(in crate::ui::features::shell) fn ask_agents_for_frame(&mut self, frame: PostId, place: Option<Place>, window: &mut Window, cx: &mut Context<Self>) {
        if self.state.preferences().agents.is_quiet_at(crate::time::local_now().hour() as u32) {
            return self.notify_data(tr("frames.notice.quiet"), window, cx);
        }
        let Some(places) = place.clone().map(|place| vec![place]).or_else(|| self.frame_places(&frame)) else {
            return self.notify_data(tr("frames.notice.steps_done"), window, cx);
        };
        let jobs = self.frame_jobs(&frame, places);
        let Some((post, tool)) = self.state.frame(&frame).map(|(post, spec)| (post.clone(), spec.tool)) else { return };
        if jobs.is_empty() {
            return self.notify_data(tr("frames.notice.nobody"), window, cx);
        }
        let again = frame.clone();
        if self.confirm_spend(SpendEstimate::requests(jobs.len() as u32), Box::new(move |this, window, cx| this.ask_agents_for_frame(again, place, window, cx)), cx) {
            return;
        }
        let (parent, known, mut names) = (self.state.authored(&post), self.known_pieces(&frame, tool), Vec::new());
        let texts: Vec<String> = known.iter().map(|(_, text)| text.clone()).collect();
        let tokens = if link_style(tool).is_some() { MAP_PIECE_TOKENS } else { PIECE_TOKENS };
        for (agent, place, so_far) in jobs {
            let user = agent_line(tool, &post.content, &place, &texts).unwrap_or_default();
            if self.charge_ai_request(&ActionPrompt { system: String::new(), user }, tokens).is_err() {
                self.notify_data(tr("frames.notice.budget"), window, cx);
                break;
            }
            if !self.scheduler.queue.start_now(&agent.id) {
                continue;
            }
            names.push(agent.name.clone());
            self.spawn_generation(agent, JobKind::Frame { parent: parent.clone(), tool, place, so_far, known: known.clone() }, post.network_id.clone(), window, cx);
        }
        if !names.is_empty() {
            self.notify_data(t!("frames.notice.asked", names = names.join(", ")).to_string(), window, cx);
        }
    }
}

impl AppView {
    /// The pieces already on a map-shaped board (id and first line), which agents may link to;
    /// none for other tools.
    fn known_pieces(&self, frame: &PostId, tool: ToolKey) -> Vec<(PostId, String)> {
        if link_style(tool).is_none() {
            return Vec::new();
        }
        let pieces = self.state.frame_pieces(frame).into_iter().filter(|piece| piece.place == Place::Node);
        pieces.filter_map(|piece| Some((piece.id.clone(), crate::domain::rules::title_of(&self.state.get_post(&piece.id)?.content)))).collect()
    }
}

/// What an agent filling `place` of a `tool` frame is shown of the pieces `written` so far (on a
/// table: the heads of its cell and what is already listed).
fn so_far(tool: ToolKey, place: &Place, written: &[(Place, String)]) -> String {
    if tool.shape() == Shape::Table {
        let pieces: Vec<(&Place, &str)> = written.iter().map(|(at, text)| (at, text.as_str())).collect();
        return context_line(tool, place, &pieces);
    }
    if fill_order(tool).is_empty() {
        return so_far_line(tool, place, written);
    }
    levels_so_far(tool, place, written).unwrap_or_default()
}
