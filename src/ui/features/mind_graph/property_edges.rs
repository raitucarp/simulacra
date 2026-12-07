//! Post properties in the Mind Graph: the legend's switch showing or hiding property edges,
//! and the key of each property edge written at its middle while one of its ends is focused.

use super::geometry::control_point;
use super::paint::ScenePainter;
use super::panel::MindGraphPanel;
use crate::domain::graph::{EdgeKind, GraphEdge};
use crate::ui::components::chip::choice_chip;
use crate::ui::components::DevId;
use crate::ui::dev_ids;
use gpui_kit::{div, fill, font, point, px, size, AnyElement, App, Bounds, Context, IntoElement, ParentElement, SharedString, TextAlign, TextRun, Window};
use rust_i18n::t;

/// Halves the sum of two coordinates.
const HALF: f32 = 2.0;

impl MindGraphPanel {
    /// The legend's switch.
    pub(super) fn render_property_toggle(&self, cx: &mut Context<Self>) -> AnyElement {
        let panel = cx.entity().downgrade();
        let label = t!("properties.graph.toggle").to_string();
        let chip = choice_chip("graph-property-edges", &label, self.property_edges, &self.theme, move |_, cx| {
            let _ = panel.update(cx, |this, cx| {
                this.property_edges = !this.property_edges;
                cx.notify();
            });
        });
        div().dev_id(dev_ids::GRAPH_PROPERTY_EDGES).child(chip).into_any_element()
    }
}

impl ScenePainter<'_> {
    /// Whether `edge` is drawn: property edges only while they are switched on.
    pub(super) fn shows(&self, edge: &GraphEdge) -> bool {
        edge.kind != EdgeKind::Property || self.options.property_edges
    }

    /// The keys of the property edges touching the focused node, at their middles.
    pub(super) fn paint_edge_labels(&self, window: &mut Window, cx: &mut App) {
        let Some(anchor) = self.anchor().filter(|_| self.options.property_edges) else { return };
        for edge in self.scene.model.edges().iter().filter(|edge| edge.kind == EdgeKind::Property && (edge.source == anchor || edge.target == anchor)) {
            if let Some(text) = self.scene.model.edge_label(edge) {
                self.paint_edge_label(edge, text, window, cx);
            }
        }
    }

    fn paint_edge_label(&self, edge: &GraphEdge, text: &str, window: &mut Window, cx: &mut App) {
        let theme = self.theme;
        let (font_size, pad) = (theme.font_size_2xs, theme.spacing_3xs);
        let line_height = font_size * theme.line_height_body;
        let run = TextRun { len: text.len(), font: font(theme.font_family_ui.clone()), color: theme.accent_dialectic.into(), background_color: None, underline: None, strikethrough: None };
        let line = window.text_system().shape_line(SharedString::from(text.to_string()), font_size, &[run], None);
        let (a, b) = (self.screen(edge.source), self.screen(edge.target));
        let ctrl = control_point(a, b, theme.graph_curve_bend);
        // The curve's middle: halfway between the chord's middle and its control point.
        let mid = (((a.0 + b.0) / HALF + ctrl.0) / HALF, ((a.1 + b.1) / HALF + ctrl.1) / HALF);
        let width = line.width() + pad * HALF;
        let backdrop = Bounds::new(point(px(mid.0) - width / HALF, px(mid.1) - line_height / HALF), size(width, line_height));
        window.paint_quad(fill(backdrop, theme.bg_elevated).corner_radii(theme.radius_xs).border_widths(theme.border_width_hairline).border_color(theme.accent_dialectic));
        let _ = line.paint(point(backdrop.origin.x + pad, backdrop.origin.y), line_height, TextAlign::Left, None, window, cx);
    }
}
