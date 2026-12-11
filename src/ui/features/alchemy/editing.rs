//! Changing the graph: adding, deleting, duplicating, muting, bypassing and grouping nodes,
//! linking sockets (a refused link says why), setting a node's settings, running (Stop, and
//! Redo of an answer) and writing.

use super::labels;
use super::panel::{AlchemyPanel, RunState};
use super::AlchemyEvent;
use crate::domain::alchemy::{Group, NodeId, NodeKind, ParamValue, Pin};
use gpui_kit::*;

/// Bench units a duplicate lands below and right of its original.
const DUPLICATE_OFFSET: i32 = 32;
/// Margin of a group's box around its nodes.
const GROUP_MARGIN: i32 = 24;

impl AlchemyPanel {
    /// Adds a `kind` node at bench point `at` (a clipboard node takes the clipboard's text)
    /// and selects it; `operator` names a Transmute node's text operator.
    pub(super) fn add_node(&mut self, kind: NodeKind, operator: Option<&str>, at: (f32, f32), cx: &mut Context<Self>) {
        let id = self.spec.add(kind, (at.0 as i32, at.1 as i32));
        let clipboard = (kind == NodeKind::Clipboard).then(|| cx.read_from_clipboard().and_then(|item| item.text())).flatten();
        if let Some(node) = self.spec.node_mut(id) {
            if let Some(text) = clipboard {
                node.set("text", ParamValue::Text(text.to_string()));
            }
            if let Some(op) = operator {
                node.set("operator", ParamValue::Text(op.to_string()));
            }
        }
        self.selected = [id].into();
        self.changed(cx);
    }

    pub(super) fn delete_selected(&mut self, cx: &mut Context<Self>) {
        for id in std::mem::take(&mut self.selected) {
            self.spec.remove(id);
        }
        self.changed(cx);
    }

    pub(super) fn duplicate_selected(&mut self, cx: &mut Context<Self>) {
        let copies: Vec<_> = self.selected.iter().filter_map(|id| self.spec.node(*id).cloned()).collect();
        self.selected.clear();
        for node in copies {
            let id = self.spec.add(node.kind, (node.at.0 + DUPLICATE_OFFSET, node.at.1 + DUPLICATE_OFFSET));
            if let Some(copy) = self.spec.node_mut(id) {
                (copy.params, copy.muted, copy.bypassed) = (node.params, node.muted, node.bypassed);
            }
            self.selected.insert(id);
        }
        self.changed(cx);
    }

    /// Mutes (or bypasses, with `bypass`) the selection, or brings it back when all are.
    pub(super) fn toggle_selected(&mut self, bypass: bool, cx: &mut Context<Self>) {
        let ids: Vec<NodeId> = self.selected.iter().copied().collect();
        let all = ids.iter().filter_map(|id| self.spec.node(*id)).all(|n| if bypass { n.bypassed } else { n.muted });
        for id in ids {
            if let Some(node) = self.spec.node_mut(id) {
                if bypass { node.bypassed = !all } else { node.muted = !all }
            }
        }
        self.changed(cx);
    }

    /// Puts a labelled box around the selection.
    pub(super) fn group_selected(&mut self, cx: &mut Context<Self>) {
        let sizes = super::geometry::Sizes::of(&self.theme);
        let boxes: Vec<_> = self.selected.iter().filter_map(|id| self.spec.node(*id)).map(|n| super::geometry::node_box(n, &sizes)).collect();
        let Some(lo) = boxes.iter().map(|b| b.0).reduce(|a, b| (a.0.min(b.0), a.1.min(b.1))) else { return };
        let hi = boxes.iter().map(|((x, y), (w, h))| (x + w, y + h)).fold(lo, |a, b| (a.0.max(b.0), a.1.max(b.1)));
        let label = format!("{} {}", labels::tr("alchemy.group.name"), self.spec.groups.len() + 1);
        let at = (lo.0 as i32 - GROUP_MARGIN, lo.1 as i32 - GROUP_MARGIN * 2);
        let size = ((hi.0 - lo.0) as i32 + GROUP_MARGIN * 2, (hi.1 - lo.1) as i32 + GROUP_MARGIN * 3);
        self.spec.groups.push(Group { label, at, size });
        self.changed(cx);
    }

    /// Joins `from` to `to`, or shows why not.
    pub(super) fn link(&mut self, from: Pin, to: Pin, cx: &mut Context<Self>) {
        match self.spec.link(from, to) {
            Ok(()) => {
                self.notice = None;
                self.changed(cx);
            }
            Err(reason) => {
                self.notice = Some(labels::refusal(reason));
                cx.notify();
            }
        }
    }

    pub(super) fn set_param(&mut self, id: NodeId, key: &str, value: ParamValue, cx: &mut Context<Self>) {
        if let Some(node) = self.spec.node_mut(id) {
            node.set(key, value);
            self.changed(cx);
        }
    }

    /// Asks agents for every waiting request.
    pub(super) fn ask_agents(&mut self, cx: &mut Context<Self>) {
        let requests: Vec<_> = self.evaluation.pending().into_iter().cloned().collect();
        let Some(graph) = self.graph.clone().filter(|_| !requests.is_empty()) else { return };
        self.run = RunState::Asking { asked: requests.len(), answered: 0 };
        self.failed.clear(); // every waiting node is asked again
        cx.emit(AlchemyEvent::Ask(graph, requests));
        cx.notify();
    }

    /// Stop: stops waiting for the answers asked; any that still arrive are not kept.
    pub(super) fn stop(&mut self, cx: &mut Context<Self>) {
        let Some(graph) = self.graph.clone() else { return };
        (self.run, self.notice) = (RunState::Idle, Some(labels::tr("alchemy.run.stopped")));
        cx.emit(AlchemyEvent::Stop(graph));
        cx.notify();
    }

    /// Redo: asks again for node `node`'s answer; the earlier one stays until a new one comes.
    pub(super) fn redo(&mut self, node: NodeId, cx: &mut Context<Self>) {
        if let Some(request) = self.evaluation.answered.get(&node).cloned() {
            self.retry(request, cx);
        }
    }

    /// Writes every output as posts.
    pub(super) fn write_outputs(&mut self, cx: &mut Context<Self>) {
        let writings = self.evaluation.writings.clone();
        if let Some(graph) = self.graph.clone().filter(|_| !writings.is_empty()) {
            cx.emit(AlchemyEvent::Write(graph, writings));
        }
    }

    /// The shell started `started` of the requests (`notice`: why some or all were not).
    pub fn asking(&mut self, started: usize, notice: Option<String>, cx: &mut Context<Self>) {
        self.run = if started == 0 { RunState::Idle } else { RunState::Asking { asked: started, answered: 0 } };
        self.notice = notice;
        cx.notify();
    }

    /// The shell wrote `count` posts.
    pub fn wrote(&mut self, count: usize, cx: &mut Context<Self>) {
        self.run = RunState::Wrote(count);
        cx.notify();
    }
}
