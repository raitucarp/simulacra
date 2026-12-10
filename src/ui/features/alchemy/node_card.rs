//! One node on the bench, drawn at the camera's zoom: a header tinted by its family with its
//! icon and name, its sockets (coloured by type) with their names, its settings inline, and a
//! strip previewing its first output live (or why it waits or failed; a failed agent call
//! has its own strip with Retry, see `failure`).

use super::geometry::{socket_rows, to_screen, Sizes};
use super::icons::{family_color, node_icon, socket_color};
use super::labels::{node_name, port_name, problem, tr};
use super::panel::AlchemyPanel;
use crate::domain::alchemy::{Node, NodeState, Port};
use crate::ui::components::DevId;
use crate::ui::dev_ids;
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

/// Below this zoom a node shows its header only.
const DETAIL_ZOOM: f32 = 0.5;
const HALF: f32 = 2.0;

impl AlchemyPanel {
    fn scaled(&self, size: Pixels) -> Pixels {
        px(size.as_f32() * self.view.zoom)
    }

    fn socket_dot(&self, port: &Port, output: bool) -> Div {
        let side = self.theme.alchemy_socket_size.as_f32() * self.view.zoom;
        let edge = px(-side / HALF);
        let dot = div().absolute().size(px(side)).rounded(self.theme.radius_full).bg(socket_color(port.ty, &self.theme)).border(self.theme.border_width_hairline).border_color(self.theme.bg_card);
        if output { dot.right(edge) } else { dot.left(edge) }
    }

    fn socket_row(&self, node: &Node, row: usize) -> Div {
        let (inputs, outputs) = (node.kind.inputs(), node.kind.outputs());
        let label = |port: &Port| div().text_size(self.scaled(self.theme.font_size_2xs)).text_color(self.theme.text_secondary).child(port_name(port.key));
        div()
            .relative()
            .h(self.scaled(self.theme.alchemy_row_height))
            .px(self.scaled(self.theme.spacing_sm))
            .flex()
            .items_center()
            .justify_between()
            .children(inputs.get(row).map(|port| div().flex().items_center().child(self.socket_dot(port, false)).child(label(port))))
            .child(div().flex_1())
            .children(outputs.get(row).map(|port| div().flex().items_center().child(label(port)).child(self.socket_dot(port, true))))
    }

    fn header(&self, node: &Node) -> Div {
        let tint = family_color(node.kind.family(), &self.theme);
        let status = if node.muted { Some("alchemy.node.muted") } else if node.bypassed { Some("alchemy.node.bypassed") } else { None };
        div()
            .h(self.scaled(self.theme.alchemy_header_height))
            .px(self.scaled(self.theme.spacing_sm))
            .flex()
            .items_center()
            .gap(self.scaled(self.theme.spacing_xs))
            .bg(Rgba { a: tint.a * self.theme.graph_dim_opacity, ..tint })
            .border_b(self.theme.border_width_hairline)
            .border_color(tint)
            .child(node_icon(node.kind).icon().size(self.scaled(self.theme.icon_size_sm)).text_color(self.theme.text_primary))
            .child(div().flex_1().min_w_0().truncate().text_size(self.scaled(self.theme.font_size_xs)).font_weight(FontWeight::SEMIBOLD).text_color(self.theme.text_primary).child(node_name(node.kind)))
            .children(status.map(|key| div().text_size(self.scaled(self.theme.font_size_2xs)).text_color(self.theme.text_muted).child(tr(key))))
    }

    fn preview(&self, node: &Node) -> Div {
        let text = match self.evaluation.state(node.id) {
            Some(NodeState::Ready(_)) => self.evaluation.preview(node.id).unwrap_or_default(),
            Some(NodeState::Waiting(_)) => tr("alchemy.preview.waiting"),
            Some(NodeState::Blocked) => tr("alchemy.preview.blocked"),
            Some(NodeState::Failed(why)) => problem(*why),
            Some(NodeState::Muted) => tr("alchemy.preview.muted"),
            None => String::new(),
        };
        let failed = matches!(self.evaluation.state(node.id), Some(NodeState::Failed(_)));
        div()
            .h(self.scaled(self.theme.alchemy_preview_height))
            .px(self.scaled(self.theme.spacing_sm))
            .py(self.scaled(self.theme.spacing_2xs))
            .overflow_hidden()
            .bg(self.theme.bg_elevated)
            .text_size(self.scaled(self.theme.font_size_2xs))
            .text_color(if failed { self.theme.accent_danger_text } else { self.theme.text_muted })
            .child(text)
    }

    /// The node `node`, placed on the canvas.
    pub(super) fn node_card(&self, node: &Node, frame: &crate::ui::features::mind_graph::viewport::Frame, cx: &mut Context<Self>) -> impl IntoElement {
        let (x, y) = to_screen(self.view, frame, (node.at.0 as f32, node.at.1 as f32));
        let selected = self.selected.contains(&node.id);
        let detailed = self.view.zoom >= DETAIL_ZOOM;
        let rows = socket_rows(node);
        let strip = detailed.then(|| self.failure_strip(node, cx)).flatten();
        let failed = self.failure(node).is_some();
        div()
            .dev_id(dev_ids::item(dev_ids::ALCHEMY_NODE, &node.id.0.to_string()))
            .absolute()
            .left(px(x - frame.x))
            .top(px(y - frame.y))
            .w(self.scaled(self.theme.alchemy_node_width))
            .rounded(self.scaled(self.theme.radius_md))
            .bg(self.theme.bg_card)
            .border(if selected { self.theme.border_width_threadline } else { self.theme.border_width_hairline })
            .border_color(if selected { self.theme.accent_brand } else if failed { self.theme.accent_danger } else { self.theme.border })
            .when(node.muted, |d| d.opacity(self.theme.graph_dim_opacity))
            .flex()
            .flex_col()
            .child(self.header(node))
            .when(detailed, |d| d.children((0..rows).map(|row| self.socket_row(node, row))).children(self.param_rows(node, cx)).child(strip.unwrap_or_else(|| self.preview(node))))
            .when(!detailed, |d| d.h(self.scaled(px(super::geometry::node_height(node, &Sizes::of(&self.theme))))))
    }
}
