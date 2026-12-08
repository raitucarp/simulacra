//! A node's settings on its card: a number with − and + steppers, a choice that cycles on a
//! click, and the rest (text, a post, a collection, a frame, a publication, an agent, an
//! operator) shown as their current value; clicking one selects the node so the sidebar can
//! edit it.

use super::labels::{option_name, param_name, tr};
use super::panel::AlchemyPanel;
use crate::domain::alchemy::{Library, Node, NodeId, ParamDef, ParamKind, ParamValue};
use crate::domain::PostId;
use crate::ui::icons::LucideIcon;
use gpui_kit::*;

/// Characters of a value shown on a card before it is cut.
const SHOWN_CHARS: usize = 28;

fn cut(text: &str) -> String {
    match text.char_indices().nth(SHOWN_CHARS) {
        Some((at, _)) => format!("{}…", &text[..at]),
        None => text.to_string(),
    }
}

impl AlchemyPanel {
    /// What setting `def` of `node` holds, in words.
    pub(super) fn shown_value(&self, node: &Node, def: &ParamDef) -> String {
        let raw = node.text(def.key);
        let named = |list: &[(String, String)]| list.iter().find(|(id, _)| *id == raw).map(|(_, name)| name.clone());
        let shown = match def.kind {
            ParamKind::Number { .. } => format!("{}", node.number(def.key)),
            ParamKind::Choice(_) => option_name(&raw),
            ParamKind::Post => self.library.post_text(&PostId::new(raw.clone())).unwrap_or_default(),
            ParamKind::Collection => named(&self.choices.collections).unwrap_or_default(),
            ParamKind::Frame => named(&self.choices.frames).unwrap_or_default(),
            ParamKind::Publication => named(&self.choices.publications).unwrap_or_default(),
            ParamKind::Agent => named(&self.choices.agents).unwrap_or_default(),
            ParamKind::Operator if !raw.is_empty() => tr(&format!("studio.op.{raw}.name")),
            ParamKind::Text | ParamKind::Operator => raw,
        };
        if shown.trim().is_empty() { tr("alchemy.param.unset") } else { cut(&shown) }
    }

    fn step(&mut self, id: NodeId, key: &'static str, by: f64, cx: &mut Context<Self>) {
        let Some(node) = self.spec.node(id) else { return };
        let value = node.number(key) + by;
        self.set_param(id, key, ParamValue::Number(value), cx);
    }

    fn cycle(&mut self, id: NodeId, key: &'static str, options: &'static [&'static str], cx: &mut Context<Self>) {
        let Some(node) = self.spec.node(id) else { return };
        let now = node.text(key);
        let next = options.iter().position(|o| *o == now).map_or(0, |i| (i + 1) % options.len());
        self.set_param(id, key, ParamValue::Text(options[next].to_string()), cx);
    }

    fn param_button(&self, icon: LucideIcon, cx: &mut Context<Self>, run: impl Fn(&mut Self, &mut Context<Self>) + 'static) -> Div {
        div()
            .px(px(self.theme.spacing_2xs.as_f32() * self.view.zoom))
            .rounded(px(self.theme.radius_sm.as_f32() * self.view.zoom))
            .hover(|d| d.bg(self.theme.hover_bg))
            .cursor_pointer()
            .child(icon.icon().size(px(self.theme.icon_size_xs.as_f32() * self.view.zoom)).text_color(self.theme.text_secondary))
            .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, _, cx| {
                cx.stop_propagation();
                run(this, cx);
            }))
    }

    fn value_part(&self, node: &Node, def: &ParamDef, cx: &mut Context<Self>) -> Div {
        let (id, key) = (node.id, def.key);
        let value = div().flex_1().min_w_0().truncate().text_color(self.theme.text_primary).child(self.shown_value(node, def));
        match def.kind {
            ParamKind::Number { step, .. } => div()
                .flex_1()
                .flex()
                .items_center()
                .child(self.param_button(LucideIcon::Minus, cx, move |this, cx| this.step(id, key, -step, cx)))
                .child(value.text_center())
                .child(self.param_button(LucideIcon::Plus, cx, move |this, cx| this.step(id, key, step, cx))),
            ParamKind::Choice(options) => div()
                .flex_1()
                .min_w_0()
                .flex()
                .items_center()
                .child(value)
                .child(self.param_button(LucideIcon::ChevronsUpDown, cx, move |this, cx| this.cycle(id, key, options, cx))),
            _ => value,
        }
    }

    /// One row per setting of `node`.
    pub(super) fn param_rows(&self, node: &Node, cx: &mut Context<Self>) -> Vec<Div> {
        let scaled = |size: Pixels| px(size.as_f32() * self.view.zoom);
        node.kind
            .params()
            .iter()
            .map(|def| {
                div()
                    .h(scaled(self.theme.alchemy_row_height))
                    .px(scaled(self.theme.spacing_sm))
                    .flex()
                    .items_center()
                    .gap(scaled(self.theme.spacing_xs))
                    .text_size(scaled(self.theme.font_size_2xs))
                    .child(div().flex_none().text_color(self.theme.text_muted).child(param_name(def.key)))
                    .child(self.value_part(node, def, cx))
            })
            .collect()
    }
}
