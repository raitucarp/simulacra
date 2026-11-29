//! The quest map: a line's nodes as a graph that branches and meets again. The roads are
//! curves on a canvas (the ones walked in the accent colour) and the nodes are buttons over
//! it; picking one shows its card.

use super::super::panel::JourneyPanel;
use super::super::text::quest_title;
use crate::domain::journey::quests::{LineId, NodeState, QuestNode};
use crate::theme::ThemeTokens;
use crate::ui::components::{observed, DevId};
use crate::ui::dev_ids;
use crate::ui::features::insights::chart::paint::StrokeBatch;
use crate::ui::features::mind_graph::viewport::Frame;
use crate::ui::icons::LucideIcon;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::Icon;
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

const SCROLL_ID: &str = "journey-map-scroll";
const HALF: f32 = 2.0;

/// A road between two nodes, as their places on the grid, and whether it was walked.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Road {
    pub from: (f32, f32),
    pub to: (f32, f32),
    pub walked: bool,
}

/// How many columns and rows a line takes, and the first row it uses.
pub(super) fn grid(line: LineId) -> (usize, usize, u8) {
    let places = || line.nodes().iter().map(|node| node.place);
    let columns = places().map(|(column, _)| column).max().unwrap_or_default() as usize + 1;
    let first = places().map(|(_, row)| row).min().unwrap_or_default();
    let last = places().map(|(_, row)| row).max().unwrap_or_default();
    (columns, (last - first) as usize + 1, first)
}

/// The middle of `node`'s cell, in cells.
pub(super) fn centre(node: &QuestNode, first_row: u8) -> (f32, f32) {
    (f32::from(node.place.0) + 1.0 / HALF, f32::from(node.place.1 - first_row) + 1.0 / HALF)
}

impl JourneyPanel {
    /// Every road of the shown line.
    fn roads(&self) -> Vec<Road> {
        let (_, _, first) = grid(self.line);
        let reached = |id: &str| self.data.quests.record(self.line, id).is_some();
        self.line
            .nodes()
            .iter()
            .flat_map(|node| node.next.targets().into_iter().filter_map(|id| self.line.node(id)).map(move |target| (node, target)))
            .map(|(node, target)| Road { from: centre(node, first), to: centre(target, first), walked: reached(node.id) && reached(target.id) })
            .collect()
    }

    pub(super) fn quest_map(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = &self.theme;
        let (columns, rows, first) = grid(self.line);
        let (width, height) = (theme.journey_map_column * columns as f32, theme.journey_map_row * rows as f32);
        let nodes: Vec<AnyElement> = self.line.nodes().iter().map(|node| self.map_node(node, first, cx)).collect();
        let map = div().dev_id(dev_ids::JOURNEY_MAP).relative().flex_none().w(width).h(height).mx_auto().child(roads_canvas(self.roads(), theme.clone())).children(nodes);
        div().id(SCROLL_ID).w_full().overflow_x_scroll().child(map)
    }

    /// One node: a round button with its state, the title under it.
    fn map_node(&self, node: &'static QuestNode, first_row: u8, cx: &mut Context<Self>) -> AnyElement {
        let theme = &self.theme;
        let state = self.data.quests.state_of(self.line, node);
        let (icon, colour) = node_look(state, theme);
        let shown = self.shown_node().is_some_and(|shown| shown.id == node.id);
        let hidden = state == NodeState::Ahead;
        let disc = node_disc(icon, colour, shown, theme);
        let title = quest_title(node);
        let label_height = theme.font_size_2xs * theme.line_height_body;
        let label = div().h(label_height).w(theme.journey_map_label_width).line_height(label_height).text_size(theme.font_size_2xs).text_center().truncate().text_color(if hidden { theme.text_muted } else { theme.text_primary }).child(title.clone());
        let (x, y) = centre(node, first_row);
        let (left, top) = (theme.journey_map_column * x - theme.journey_map_column / HALF, theme.journey_map_row * y - theme.journey_map_row / HALF);
        let button = div()
            .id(dev_ids::item(dev_ids::JOURNEY_NODE, node.id))
            .absolute()
            .left(left)
            .top(top)
            .w(theme.journey_map_column)
            .h(theme.journey_map_row)
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(theme.spacing_3xs)
            .cursor_pointer()
            .when(hidden, |button| button.opacity(theme.vault_muted_opacity))
            .tooltip(move |window, cx| Tooltip::new(title.clone()).build(window, cx))
            .on_click(cx.listener(move |panel, _, _, cx| panel.show_node(node.id, cx)))
            // As tall as the label, so the disc sits in the middle of its cell, on the roads.
            .child(div().flex_none().h(label_height))
            .child(disc)
            .child(label);
        observed(button).into_any_element()
    }
}

/// The round button of a node, ringed while it is the one shown.
fn node_disc(icon: LucideIcon, colour: Rgba, shown: bool, theme: &ThemeTokens) -> impl IntoElement {
    div()
        .size(theme.journey_map_node)
        .rounded(theme.radius_full)
        .flex()
        .items_center()
        .justify_center()
        .bg(theme.bg_elevated)
        .border(theme.journey_map_edge)
        .border_color(if shown { theme.text_primary } else { colour })
        .child(Icon::new(icon).size(theme.icon_size_md).text_color(colour))
}

/// The icon and colour of a node's state (never the colour alone).
fn node_look(state: NodeState, theme: &ThemeTokens) -> (LucideIcon, Rgba) {
    match state {
        NodeState::Ahead => (LucideIcon::Lock, theme.border_strong),
        NodeState::Active => (LucideIcon::Compass, theme.accent_brand),
        NodeState::Choosing => (LucideIcon::Split, theme.accent_dialectic),
        NodeState::Done => (LucideIcon::Check, theme.accent_success),
    }
}

/// The roads, from cell to cell, under the nodes.
fn roads_canvas(roads: Vec<Road>, theme: ThemeTokens) -> impl IntoElement {
    canvas(|_, _, _| (), move |bounds, (), window, _| {
        let frame = Frame::from(bounds);
        let (cell_width, cell_height) = (theme.journey_map_column.as_f32(), theme.journey_map_row.as_f32());
        let place = |(x, y): (f32, f32)| (frame.x + x * cell_width, frame.y + y * cell_height);
        for (walked, colour) in [(false, theme.border), (true, theme.accent_success)] {
            let mut batch = StrokeBatch::new(theme.journey_map_edge, colour);
            for road in roads.iter().filter(|road| road.walked == walked) {
                let (from, to) = (place(road.from), place(road.to));
                let bend = ((from.0 + to.0) / HALF, if road.from.1 < road.to.1 { from.1.max(to.1) } else { from.1.min(to.1) });
                batch.curve(from, to, bend, window);
            }
            batch.finish(window);
        }
    })
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}
