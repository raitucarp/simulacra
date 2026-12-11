//! Baking the Text studio's stack into the text, and drawing the panel. "Apply" takes the
//! stack's output (all of it, or down to one modifier) and writes it: into the editor when the
//! studio sits beside it, as a new version of the user's post, or, on an agent's post (never
//! edited), as a new post of the user's quoting it. The baked modifiers leave the stack.

use super::super::binder::Binder;
use super::super::view::AppView;
use crate::domain::post::{AiAsk, MadeWithAi};
use crate::domain::text_ops::{get, Stage, StageStatus, TextStudio};
use crate::domain::{PostId, ProfileId};
use crate::state::store::Baked;
use crate::ui::features::composer::publish_error_message;
use crate::ui::features::data::tr;
use crate::ui::features::guides::{guides_visible, GuideScreen};
use crate::ui::features::text_studio::{render_text_studio, StudioView};
use gpui_kit::*;

/// The parameter naming the agent of an AI modifier.
const AGENT_PARAM: &str = "agent";

impl AppView {
    /// The text the stack starts from: the editor's while editing this post, else the post's.
    pub(in crate::ui::features::shell) fn studio_source(&self, cx: &App) -> Option<String> {
        let session = self.studio.open.as_ref()?;
        let editing = session.from_editor.then(|| self.composer_modal.read(cx).editing_text(cx)).flatten();
        match editing {
            Some((id, text)) if id == session.post => Some(text),
            _ => self.state.get_post(&session.post).map(|post| post.content.clone()),
        }
    }

    /// Bakes the stack down to `upto` (all of it when `None`) into the text.
    pub(in crate::ui::features::shell) fn apply_text_studio(&mut self, upto: Option<u32>, window: &mut Window, cx: &mut Context<Self>) {
        let Some(source) = self.studio_source(cx) else { return };
        let Some(session) = self.studio.open.as_mut() else { return };
        let run = session.studio.run(&source);
        let last = upto.or_else(|| session.studio.stack.modifiers.last().map(|m| m.id));
        let Some(cut) = last.and_then(|id| run.stages.iter().position(|stage| stage.id == id)) else { return };
        if run.stages[..=cut].iter().any(|stage| matches!(stage.status, StageStatus::Waiting { .. })) {
            return; // an AI stage still needs its answer
        }
        let text = run.stages[cut].output.clone();
        let made = studio_made(&session.studio, &run.stages[..=cut]);
        let post = session.post.clone();
        if session.from_editor {
            self.composer_modal.update(cx, |panel, cx| panel.replace_editing_text(&text, window, cx));
        } else if let Err(problem) = self.bake_studio_text(&post, &text, made) {
            session_problem(self, problem);
            return cx.notify();
        }
        if let Some(session) = self.studio.open.as_mut() {
            session.studio.stack.take_through(run.stages[cut].id);
        }
        self.save_studio();
        cx.notify();
    }

    fn bake_studio_text(&mut self, post: &PostId, text: &str, made: Option<MadeWithAi>) -> Result<(), String> {
        match self.state.bake_text_studio(post, text, (&tr("studio.version_note"), made), jiff::Timestamp::now()) {
            Ok(Baked::Version(_)) => Ok(()),
            Ok(Baked::Quote(_)) => {
                self.feed.stream.remeasure();
                Ok(())
            }
            Err(err) => Err(publish_error_message(&err)),
        }
    }

    /// The panel, while open on a post that still exists.
    pub(in crate::ui::features::shell) fn text_studio_panel(&self, bind: &Binder, cx: &App) -> Option<impl IntoElement> {
        let session = self.studio.open.as_ref()?;
        let post = self.state.get_post(&session.post)?;
        let source = self.studio_source(cx)?;
        let agents = self.state.user_profiles.iter().filter(|p| p.is_agent() && p.network_id.as_ref().is_none_or(|n| *n == post.network_id)).map(|p| (p.id.as_str().to_string(), p.name.clone())).collect();
        let view = StudioView {
            post_id: session.post.clone(),
            tab: session.tab,
            run: session.studio.run(&source),
            source,
            studio: session.studio.clone(),
            lighting: session.lighting,
            overlay: session.overlay,
            world_kind: session.world_kind,
            world_input: Some(session.world_input.clone()),
            running: session.running.iter().map(|run| run.modifier).collect(),
            problem: session.problem.clone(),
            agents,
            from_editor: session.from_editor,
            agent_post: !self.state.author_of(post).is_human_persona(),
            guide_open: self.guides.cards.shows(GuideScreen::TextStudio, guides_visible()),
            on_event: self.data_action(bind),
            theme: self.theme.clone(),
        };
        Some(render_text_studio(&view))
    }
}

/// U-15: the AI stages among `stages`, as the post they are baked into records them (`None`:
/// no stage asked an agent).
fn studio_made(studio: &TextStudio, stages: &[Stage]) -> Option<MadeWithAi> {
    let modifier = |stage: &Stage| studio.stack.modifiers.iter().find(|modifier| modifier.id == stage.id);
    let asked: Vec<_> = stages.iter().filter(|stage| stage.status == StageStatus::Done).filter_map(modifier).filter(|m| get(&m.op).is_some_and(|op| op.is_ai())).collect();
    let agent = asked.iter().map(|m| m.params.text(AGENT_PARAM).to_string()).find(|agent| !agent.is_empty()).map(ProfileId::new);
    (!asked.is_empty()).then(|| MadeWithAi::of(AiAsk::Studio).by(agent))
}

fn session_problem(view: &mut AppView, problem: String) {
    if let Some(session) = view.studio.open.as_mut() {
        session.problem = Some(problem);
    }
}
