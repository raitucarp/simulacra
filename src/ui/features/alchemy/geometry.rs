//! Where things are on the bench, in bench units (pixels at zoom 1): node boxes, socket
//! dots, link knots and reroute dots, and what lies under the pointer. The camera reuses
//! the Mind Graph viewport: fitted 1:1 to the frame, its zoom is pixels per bench unit.

use crate::domain::alchemy::{AlchemySpec, Node, NodeId, Pin};
use crate::domain::graph::layout::LayoutPoint;
use crate::theme::ThemeTokens;
use crate::ui::features::mind_graph::viewport::{Fit, Frame, Viewport};

/// The sizes a node is laid out with.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sizes {
    pub width: f32,
    pub header: f32,
    pub row: f32,
    pub socket: f32,
    pub preview: f32,
}

impl Sizes {
    pub fn of(theme: &ThemeTokens) -> Self {
        Self {
            width: theme.alchemy_node_width.as_f32(),
            header: theme.alchemy_header_height.as_f32(),
            row: theme.alchemy_row_height.as_f32(),
            socket: theme.alchemy_socket_size.as_f32(),
            preview: theme.alchemy_preview_height.as_f32(),
        }
    }
}

/// How many socket rows a node has (inputs and outputs side by side).
pub fn socket_rows(node: &Node) -> usize {
    node.kind.inputs().len().max(node.kind.outputs().len())
}

/// The height of `node`: header, socket rows, one row per setting, the preview strip.
pub fn node_height(node: &Node, sizes: &Sizes) -> f32 {
    sizes.header + (socket_rows(node) + node.kind.params().len()) as f32 * sizes.row + sizes.preview
}

/// The box of `node`: top-left corner and size.
pub fn node_box(node: &Node, sizes: &Sizes) -> ((f32, f32), (f32, f32)) {
    ((node.at.0 as f32, node.at.1 as f32), (sizes.width, node_height(node, sizes)))
}

/// The centre of socket `port` of `node` (an output on the right edge, an input on the left).
pub fn socket_at(node: &Node, port: u8, output: bool, sizes: &Sizes) -> (f32, f32) {
    let x = node.at.0 as f32 + if output { sizes.width } else { 0.0 };
    (x, node.at.1 as f32 + sizes.header + (f32::from(port) + 0.5) * sizes.row)
}

/// Bench point of a link's middle knot (where a reroute dot is pulled from).
pub fn knot(from: (f32, f32), to: (f32, f32)) -> (f32, f32) {
    ((from.0 + to.0) / 2.0, (from.1 + to.1) / 2.0)
}

/// What lies under a bench point.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hit {
    Socket { pin: Pin, output: bool },
    Node(NodeId),
    /// A reroute dot: the link (by its input pin) and the dot's index.
    Reroute(Pin, usize),
    /// A link's middle knot (by its input pin).
    Knot(Pin),
    Empty,
}

fn near(a: (f32, f32), b: (f32, f32), reach: f32) -> bool {
    (a.0 - b.0).hypot(a.1 - b.1) <= reach
}

/// What is under `point`: sockets first (they overlap a node's edge), then dots, then nodes.
pub fn hit(spec: &AlchemySpec, point: (f32, f32), sizes: &Sizes) -> Hit {
    let reach = sizes.socket;
    for node in spec.nodes.iter().rev() {
        let sockets = (0..node.kind.inputs().len()).map(|p| (p, false)).chain((0..node.kind.outputs().len()).map(|p| (p, true)));
        for (port, output) in sockets {
            if near(socket_at(node, port as u8, output, sizes), point, reach) {
                return Hit::Socket { pin: Pin::new(node.id, port as u8), output };
            }
        }
    }
    for link in &spec.links {
        if let Some(index) = link.via.iter().position(|dot| near((dot.0 as f32, dot.1 as f32), point, reach)) {
            return Hit::Reroute(link.to, index);
        }
        if let Some((from, to)) = link_ends(spec, link.from, link.to, sizes) {
            let start = link.via.last().map(|dot| (dot.0 as f32, dot.1 as f32)).unwrap_or(from);
            if near(knot(start, to), point, reach) {
                return Hit::Knot(link.to);
            }
        }
    }
    spec.nodes
        .iter()
        .rev()
        .find(|node| {
            let ((x, y), (w, h)) = node_box(node, sizes);
            point.0 >= x && point.0 <= x + w && point.1 >= y && point.1 <= y + h
        })
        .map_or(Hit::Empty, |node| Hit::Node(node.id))
}

/// The bench points of a link's two sockets.
pub fn link_ends(spec: &AlchemySpec, from: Pin, to: Pin, sizes: &Sizes) -> Option<((f32, f32), (f32, f32))> {
    Some((socket_at(spec.node(from.node)?, from.port, true, sizes), socket_at(spec.node(to.node)?, to.port, false, sizes)))
}

/// The nodes whose boxes meet the rectangle between `a` and `b`.
pub fn boxed(spec: &AlchemySpec, a: (f32, f32), b: (f32, f32), sizes: &Sizes) -> Vec<NodeId> {
    let (lo, hi) = ((a.0.min(b.0), a.1.min(b.1)), (a.0.max(b.0), a.1.max(b.1)));
    spec.nodes
        .iter()
        .filter(|node| {
            let ((x, y), (w, h)) = node_box(node, sizes);
            x <= hi.0 && x + w >= lo.0 && y <= hi.1 && y + h >= lo.1
        })
        .map(|node| node.id)
        .collect()
}

/// The camera fit: the frame itself, so the zoom is pixels per bench unit.
pub fn fit(frame: &Frame) -> Fit {
    Fit::new(0.0, (frame.width, frame.height))
}

pub fn to_screen(view: Viewport, frame: &Frame, (x, y): (f32, f32)) -> (f32, f32) {
    view.to_screen(frame, fit(frame), LayoutPoint { x, y })
}

pub fn to_bench(view: Viewport, frame: &Frame, point: (f32, f32)) -> (f32, f32) {
    let p = view.to_layout(frame, fit(frame), point);
    (p.x, p.y)
}
