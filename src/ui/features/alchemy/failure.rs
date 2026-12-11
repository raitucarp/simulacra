//! An agent's node whose call failed. A failure is never kept as the node's answer: the node
//! keeps waiting (or keeps its earlier answer when a Redo failed), shows a danger mark, the word
//! "Failed" and the short reason, and offers Retry, which asks for that node alone. Failures
//! last for the session only.

use super::labels::tr;
use super::panel::{AlchemyPanel, RunState};
use super::AlchemyEvent;
use crate::domain::alchemy::{AiRequest, Node, NodeState};
use crate::domain::PostId;
use crate::ui::components::DevId;
use crate::ui::dev_ids;
use crate::ui::icons::LucideIcon;
use gpui_kit::*;

impl AlchemyPanel {
    /// The call for the request cached under `key` of `graph` failed with `reason`.
    pub fn failed(&mut self, graph: &PostId, key: String, reason: String, cx: &mut Context<Self>) {
        if self.graph.as_ref() != Some(graph) {
            return;
        }
        self.failed.insert(key, reason);
        self.returned();
        cx.notify();
    }

    /// One asked request came back (answered or failed).
    pub(super) fn returned(&mut self) {
        if let RunState::Asking { asked, answered } = self.run {
            self.run = RunState::Asking { asked, answered: (answered + 1).min(asked) };
        }
    }

    /// The request of node `node` and why its call failed: while it waits for an answer, or
    /// when a Redo of its answer failed (the earlier answer is kept).
    pub(super) fn failure(&self, node: &Node) -> Option<(&AiRequest, &str)> {
        let request = match self.evaluation.state(node.id)? {
            NodeState::Waiting(request) => request,
            NodeState::Ready(_) => self.evaluation.answered.get(&node.id)?,
            _ => return None,
        };
        self.failed.get(&request.key).map(|reason| (request, reason.as_str()))
    }

    /// How many nodes failed their last call.
    pub(super) fn failed_count(&self) -> usize {
        let answered = self.evaluation.answered.values();
        self.evaluation.pending().into_iter().chain(answered).filter(|request| self.failed.contains_key(&request.key)).count()
    }

    /// Asks for `request` alone again (Retry, or Redo of an answer).
    pub(super) fn retry(&mut self, request: AiRequest, cx: &mut Context<Self>) {
        let Some(graph) = self.graph.clone() else { return };
        self.failed.remove(&request.key);
        (self.notice, self.run) = (None, RunState::Asking { asked: 1, answered: 0 });
        cx.emit(AlchemyEvent::Ask(graph, vec![request]));
        cx.notify();
    }

    fn retry_button(&self, node: &Node, request: AiRequest, cx: &mut Context<Self>) -> impl IntoElement {
        let scaled = |size: Pixels| px(size.as_f32() * self.view.zoom);
        div()
            .dev_id(dev_ids::item(dev_ids::ALCHEMY_RETRY, &node.id.0.to_string()))
            .flex()
            .items_center()
            .gap(scaled(self.theme.spacing_2xs))
            .px(scaled(self.theme.spacing_xs))
            .rounded(scaled(self.theme.radius_sm))
            .border(self.theme.border_width_hairline)
            .border_color(self.theme.border)
            .hover(|d| d.bg(self.theme.hover_bg))
            .cursor_pointer()
            .text_color(self.theme.text_primary)
            .child(LucideIcon::RefreshCw.icon().size(scaled(self.theme.icon_size_xs)))
            .child(tr("alchemy.node.retry"))
            .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, _, cx| {
                cx.stop_propagation();
                this.retry(request.clone(), cx);
            }))
    }

    /// The preview strip of a node whose call failed: the mark, "Failed", Retry and the reason.
    pub(super) fn failure_strip(&self, node: &Node, cx: &mut Context<Self>) -> Option<Div> {
        let (request, reason) = self.failure(node)?;
        let scaled = |size: Pixels| px(size.as_f32() * self.view.zoom);
        let asking = matches!(self.run, RunState::Asking { asked, answered } if answered < asked);
        let retry = (!asking).then(|| self.retry_button(node, request.clone(), cx));
        let head = div()
            .flex()
            .items_center()
            .gap(scaled(self.theme.spacing_xs))
            .child(LucideIcon::CircleAlert.icon().size(scaled(self.theme.icon_size_xs)).text_color(self.theme.accent_danger_text))
            .child(div().flex_1().font_weight(FontWeight::SEMIBOLD).text_color(self.theme.accent_danger_text).child(tr("alchemy.node.failed")))
            .children(retry);
        let strip = div()
            .h(scaled(self.theme.alchemy_preview_height))
            .px(scaled(self.theme.spacing_sm))
            .py(scaled(self.theme.spacing_2xs))
            .overflow_hidden()
            .bg(self.theme.bg_elevated)
            .text_size(scaled(self.theme.font_size_2xs))
            .flex()
            .flex_col()
            .gap(scaled(self.theme.spacing_3xs))
            .child(head)
            .child(div().min_w_0().truncate().text_color(self.theme.text_secondary).child(reason.to_string()));
        Some(strip)
    }
}
