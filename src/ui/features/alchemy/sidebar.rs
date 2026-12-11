//! The properties sidebar: with one node selected, its name and what it does, every setting
//! (with pickers for posts, collections, agents and operators), mute and bypass, the numbers
//! it measured and its whole result (an agent's answer with Redo); with none, the graph's
//! counts and a hint.

use super::icons::{family_color, node_icon};
use super::labels::{family_name, metric_label, node_hint, node_name, tr};
use super::panel::{AlchemyPanel, RunState};
use crate::domain::alchemy::{Library, Node, NodeState, ParamKind, ParamValue, Value};
use crate::ui::components::DevId;
use crate::ui::dev_ids;
use crate::ui::icons::LucideIcon;
use crate::ui::illustration::{AlchemyArt, Illustration};
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::{Icon, Sizable};
use gpui_kit::*;

impl AlchemyPanel {
    /// The selected node, when exactly one is.
    pub(super) fn single(&self) -> Option<&Node> {
        let mut ids = self.selected.iter();
        match (ids.next(), ids.next()) {
            (Some(id), None) => self.spec.node(*id),
            _ => None,
        }
    }

    /// Keeps the sidebar's text field on the selected node's text (or post search) setting.
    pub(super) fn sync_field(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let target = self.single().and_then(|node| node.kind.params().iter().find(|d| matches!(d.kind, ParamKind::Text | ParamKind::Post)).map(|d| (node.id, d.key)));
        if target == self.field_for {
            return;
        }
        self.field_for = target;
        let text = target.and_then(|(id, key)| self.spec.node(id).filter(|n| !matches!(n.kind.param(key).map(|d| d.kind), Some(ParamKind::Post))).map(|n| n.text(key)));
        self.field.update(cx, |input, cx| input.set_value(text.unwrap_or_default(), window, cx));
    }

    /// The text field changed: a text setting takes its value; a post search re-lists.
    pub(super) fn field_changed(&mut self, cx: &mut Context<Self>) {
        let Some((id, key)) = self.field_for else { return };
        let value = self.field.read(cx).value().to_string();
        let Some(node) = self.spec.node(id) else { return };
        match node.kind.param(key).map(|d| d.kind) {
            Some(ParamKind::Text) if node.text(key) != value => self.set_param(id, key, ParamValue::Text(value), cx),
            _ => cx.notify(),
        }
    }

    fn heading(&self, key: &str) -> Div {
        div().text_size(self.theme.font_size_xs).font_weight(FontWeight::SEMIBOLD).text_color(self.theme.text_secondary).child(tr(key))
    }

    fn whole_result(&self, value: &Value) -> String {
        match value {
            Value::Fragments(parts) => parts.join("\n"),
            Value::Posts(ids) => ids.iter().filter_map(|id| self.library.post_text(id)).collect::<Vec<_>>().join("\n\n"),
            other => other.preview(),
        }
    }

    fn measured(&self, node: &Node) -> Option<Div> {
        let Some(NodeState::Ready(values)) = self.evaluation.state(node.id) else { return None };
        let metrics = values.iter().find_map(|v| match v {
            Value::Metrics(m) => Some(m.clone()),
            Value::Style(s) => Some(s.metrics()),
            _ => None,
        })?;
        let row = |(label, value): &(crate::domain::alchemy::Label, f64)| div().flex().justify_between().gap(self.theme.spacing_sm).child(div().min_w_0().truncate().child(metric_label(label))).child(div().text_color(self.theme.text_primary).child(format!("{value}")));
        Some(div().flex().flex_col().gap(self.theme.spacing_2xs).text_size(self.theme.font_size_xs).text_color(self.theme.text_secondary).child(self.heading("alchemy.sidebar.measured")).children(metrics.rows.iter().map(row)))
    }

    fn toggles(&self, node: &Node, cx: &mut Context<Self>) -> Div {
        let toggle = |id: &'static str, key: &'static str, icon: LucideIcon, on: bool, bypass: bool| {
            let button = Button::new(id).small().icon(Icon::new(icon)).label(tr(key)).on_click(cx.listener(move |this, _, _, cx| this.toggle_selected(bypass, cx)));
            if on { button.primary() } else { button.outline() }
        };
        div().flex().gap(self.theme.spacing_xs).child(toggle(dev_ids::ALCHEMY_MUTE, "alchemy.node_menu.mute", LucideIcon::EyeOff, node.muted, false)).child(toggle(dev_ids::ALCHEMY_BYPASS, "alchemy.node_menu.bypass", LucideIcon::Spline, node.bypassed, true))
    }

    /// Redo (U-14): an agent's answer can be asked again, while nothing else is being asked.
    fn redo_button(&self, node: &Node, cx: &mut Context<Self>) -> Option<Button> {
        let asking = matches!(self.run, RunState::Asking { asked, answered } if answered < asked);
        let id = node.id;
        let button = Button::new(dev_ids::ALCHEMY_REDO).ghost().xsmall().icon(Icon::new(LucideIcon::RefreshCw)).label(tr("alchemy.sidebar.redo"));
        (self.evaluation.answered.contains_key(&id) && !asking).then(|| button.on_click(cx.listener(move |this, _, _, cx| this.redo(id, cx))))
    }

    fn node_details(&self, node: &Node, cx: &mut Context<Self>) -> Div {
        let title = div().flex().items_center().gap(self.theme.spacing_xs)
            .child(node_icon(node.kind).icon().size(self.theme.icon_size_md).text_color(family_color(node.kind.family(), &self.theme)))
            .child(div().flex_1().min_w_0().font_weight(FontWeight::SEMIBOLD).text_color(self.theme.text_primary).child(node_name(node.kind)))
            .child(div().text_size(self.theme.font_size_2xs).text_color(self.theme.text_muted).child(family_name(node.kind.family())));
        let hint = div().text_size(self.theme.font_size_xs).text_color(self.theme.text_secondary).child(node_hint(node.kind));
        let art = AlchemyArt::of_family(node.kind.family().key()).map(|art| div().flex().justify_center().child(Illustration::asset(art.path(), AlchemyArt::KIND).width(self.theme.alchemy_family_art_width)));
        let head = div().flex().items_center().justify_between().child(self.heading("alchemy.sidebar.result")).children(self.redo_button(node, cx));
        let settings = node.kind.params().iter().map(|def| self.param_editor(node, def, cx));
        let result = self.evaluation.state(node.id).and_then(|s| s.output(0)).map(|v| self.whole_result(v)).filter(|t| !t.is_empty());
        let result = result.map(|text| div().flex().flex_col().gap(self.theme.spacing_2xs).child(head).child(div().p(self.theme.spacing_sm).rounded(self.theme.radius_sm).bg(self.theme.bg_elevated).text_size(self.theme.font_size_xs).text_color(self.theme.text_primary).child(text)));
        div().flex().flex_col().gap(self.theme.spacing_md).children(art).child(title).child(hint).children(settings).child(self.toggles(node, cx)).children(self.measured(node)).children(result)
    }

    fn graph_details(&self) -> Div {
        let counts = rust_i18n::t!("alchemy.sidebar.counts", nodes = self.spec.nodes.len(), links = self.spec.links.len()).to_string();
        div().flex().flex_col().gap(self.theme.spacing_sm)
            .child(div().font_weight(FontWeight::SEMIBOLD).text_color(self.theme.text_primary).child(self.title.clone()))
            .child(div().text_size(self.theme.font_size_xs).text_color(self.theme.text_secondary).child(counts))
            .child(div().text_size(self.theme.font_size_xs).text_color(self.theme.text_muted).child(tr("alchemy.sidebar.hint")))
    }

    /// The sidebar beside the canvas.
    pub(super) fn render_sidebar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let body = match self.single() {
            Some(node) => self.node_details(node, cx),
            None => self.graph_details(),
        };
        div()
            .dev_id(dev_ids::ALCHEMY_SIDEBAR)
            .w(self.theme.alchemy_sidebar_width)
            .flex_none()
            .h_full()
            .overflow_y_scroll()
            .p(self.theme.spacing_md)
            .bg(self.theme.bg_sidebar)
            .border_l(self.theme.border_width_hairline)
            .border_color(self.theme.border)
            .child(body)
    }
}
