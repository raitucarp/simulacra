//! Alchemy in the shell: starting a graph (from a recipe, empty, or seeded with a post from
//! its menu), opening one on the bench, saving each change, and keeping its agents' answers;
//! writing its outputs is in `alchemy_outputs`.

use super::super::view::AppView;
use crate::domain::alchemy::{recipe, AlchemySpec, NodeKind, Pin, RecipeKey};
use crate::domain::rules::title_of;
use crate::domain::PostId;
use crate::state::NavigationTab;
use crate::ui::features::alchemy::{AlchemyEvent, AlchemyPanel};
use crate::ui::features::alchemy::labels::tr;
use gpui_kit::*;
use rust_i18n::t;

/// Bench units between a seeded post's source and its preview.
const SEED_GAP: i32 = 320;

/// An empty graph, or one reading post `seed` into a preview.
fn seeded(seed: Option<PostId>) -> AlchemySpec {
    let mut spec = AlchemySpec::default();
    if let Some(seed) = seed {
        let source = spec.add(NodeKind::Post, (0, 0));
        if let Some(node) = spec.node_mut(source) {
            node.set("post", crate::domain::alchemy::ParamValue::Text(seed.as_str().to_string()));
        }
        let preview = spec.add(NodeKind::Preview, (SEED_GAP, 0));
        let _ = spec.link(Pin::new(source, 1), Pin::new(preview, 0));
    }
    spec
}

impl AppView {
    pub(in crate::ui::features::shell) fn on_alchemy_event(&mut self, _: &Entity<AlchemyPanel>, event: &AlchemyEvent, window: &mut Window, cx: &mut Context<Self>) {
        match event.clone() {
            AlchemyEvent::New(key) => self.new_alchemy(key, None, window, cx),
            AlchemyEvent::Open(id) => self.open_alchemy(&id, window, cx),
            AlchemyEvent::Save(id, spec) => {
                if let Err(err) = self.state.save_alchemy(&id, spec) {
                    self.report_storage_failure(&err, window, cx);
                }
            }
            AlchemyEvent::Ask(id, requests) => self.ask_agents_for_alchemy(id, requests, window, cx),
            AlchemyEvent::Write(id, writings) => self.write_alchemy_outputs(&id, &writings, window, cx),
            AlchemyEvent::Stop(id) => {
                if let Some(host) = self.alchemy.as_mut() {
                    host.asked.retain(|(graph, _)| *graph != id);
                }
            }
        }
    }

    /// Go to Alchemy; "New ▸ Alchemy graph…" shows the recipes there.
    pub(in crate::ui::features::shell) fn run_alchemy_command(&mut self, id: crate::ui::features::command_palette::CommandId, window: &mut Window, cx: &mut Context<Self>) {
        self.select_nav(NavigationTab::Alchemy, window, cx);
        if id == crate::ui::features::command_palette::CommandId::NewAlchemy {
            let panel = self.alchemy_panel(window, cx);
            panel.update(cx, |panel, cx| panel.close(cx));
        }
    }

    /// Starts a graph from `key` (empty when `None`), its sources seeded with post `seed`,
    /// and opens it.
    pub(in crate::ui::features::shell) fn new_alchemy(&mut self, key: Option<RecipeKey>, seed: Option<PostId>, window: &mut Window, cx: &mut Context<Self>) {
        let spec = key.map_or_else(|| seeded(seed.clone()), |key| recipe(key, seed.clone()));
        let about = seed.as_ref().and_then(|id| self.state.get_post(id)).map(|post| title_of(&post.content));
        let title = match (key, about) {
            (_, Some(about)) => t!("alchemy.title.about", about = about).to_string(),
            (Some(key), None) => tr(&format!("alchemy.recipe.{}.name", key.key())),
            (None, None) => tr("alchemy.title.untitled"),
        };
        match self.state.start_alchemy(&title, spec) {
            Ok(id) => self.open_alchemy(&id, window, cx),
            Err(err) => self.report_storage_failure(&err, window, cx),
        }
    }

    /// Opens graph `id` on the bench, in the Alchemy place.
    pub(in crate::ui::features::shell) fn open_alchemy(&mut self, id: &PostId, window: &mut Window, cx: &mut Context<Self>) {
        if self.state.active_tab != NavigationTab::Alchemy {
            self.select_nav(NavigationTab::Alchemy, window, cx);
        }
        let panel = self.alchemy_panel(window, cx);
        let Some((post, spec)) = self.state.alchemy(id) else { return };
        let (title, spec) = (title_of(&post.content), spec.clone());
        let library = self.alchemy_snapshot();
        panel.update(cx, |panel, cx| panel.load(id.clone(), title, spec, library, cx));
        cx.notify();
    }

    /// Whether the answer to `mark` is still awaited (not stopped); it is awaited no more.
    fn alchemy_awaited(&mut self, mark: &crate::domain::alchemy::AlchemyMark) -> bool {
        self.alchemy.as_mut().is_some_and(|host| host.asked.remove(&(mark.graph.clone(), mark.key.clone())))
    }

    /// An agent answered an AI node: the answer is kept in the graph (replacing an earlier one
    /// on Redo) and the bench re-runs. An answer that arrives after Stop is dropped.
    pub(in crate::ui::features::shell) fn answer_alchemy(&mut self, mark: &crate::domain::alchemy::AlchemyMark, answer: String, window: &mut Window, cx: &mut Context<Self>) {
        if !self.alchemy_awaited(mark) {
            return;
        }
        if let Err(err) = self.state.store_alchemy_answer(&mark.graph, &mark.key, &answer) {
            return self.report_storage_failure(&err, window, cx);
        }
        if let Some(host) = &self.alchemy {
            let (graph, key) = (mark.graph.clone(), mark.key.clone());
            host.panel.update(cx, |panel, cx| panel.answered(&graph, key, answer, cx));
        }
    }

    /// An agent's call for an AI node failed: nothing is kept, the node shows why, with Retry.
    pub(in crate::ui::features::shell) fn alchemy_failed(&mut self, mark: &crate::domain::alchemy::AlchemyMark, reason: String, cx: &mut Context<Self>) {
        if !self.alchemy_awaited(mark) {
            return;
        }
        if let Some(host) = &self.alchemy {
            let (graph, key) = (mark.graph.clone(), mark.key.clone());
            host.panel.update(cx, |panel, cx| panel.failed(&graph, key, reason, cx));
        }
    }
}
