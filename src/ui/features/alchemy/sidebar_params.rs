//! Editing one setting in the sidebar: a number's steppers, a choice's options as buttons, a
//! text field, and pickers for a post (search the library), a collection, a frame, a
//! publication, an agent or an operator.

use crate::ui::components::NamedButton;
use super::labels::{option_name, param_name, tr};
use super::panel::AlchemyPanel;
use crate::domain::alchemy::transmute::operators;
use crate::domain::alchemy::{Node, NodeId, ParamDef, ParamKind, ParamValue};
use crate::ui::dev_ids;
use crate::ui::icons::LucideIcon;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::input::Input;
use gpui_kit::component::{Icon, Sizable};
use gpui_kit::*;

/// Most posts a search lists.
const POST_MATCHES: usize = 6;

impl AlchemyPanel {
    fn pick_button(&self, id: NodeId, key: &'static str, value: String, label: String, on: bool, cx: &mut Context<Self>) -> Button {
        let element = dev_ids::item(dev_ids::ALCHEMY_PICK, &format!("{key}-{value}"));
        let button = Button::new(element).xsmall().label(label).on_click(cx.listener(move |this, _, _, cx| this.set_param(id, key, ParamValue::Text(value.clone()), cx)));
        if on { button.primary() } else { button.ghost() }
    }

    fn picks(&self, node: &Node, key: &'static str, options: Vec<(String, String)>, empty: &str, cx: &mut Context<Self>) -> Div {
        if options.is_empty() {
            return div().text_size(self.theme.font_size_xs).text_color(self.theme.text_muted).child(tr(empty));
        }
        let now = node.text(key);
        let buttons: Vec<Button> = options.into_iter().map(|(value, label)| {
            let on = value == now;
            self.pick_button(node.id, key, value, label, on, cx)
        }).collect();
        div().flex().flex_wrap().gap(self.theme.spacing_2xs).children(buttons)
    }

    fn stepper(&self, node: &Node, key: &'static str, step: f64, cx: &mut Context<Self>) -> Div {
        let id = node.id;
        let value = node.number(key);
        let button = |icon: LucideIcon, by: f64, cx: &mut Context<Self>| {
            let element = dev_ids::item(dev_ids::ALCHEMY_PARAM, &format!("{key}-{}", if by < 0.0 { "less" } else { "more" }));
            Button::new(element).ghost().small().icon(Icon::new(icon)).named(rust_i18n::t!(if by < 0.0 { "a11y.decrease" } else { "a11y.increase" }).to_string()).on_click(cx.listener(move |this, _, _, cx| this.set_param(id, key, ParamValue::Number(value + by), cx)))
        };
        let less = button(LucideIcon::Minus, -step, cx);
        let more = button(LucideIcon::Plus, step, cx);
        div().flex().items_center().gap(self.theme.spacing_xs).child(less).child(div().min_w(self.theme.alchemy_stepper_width).text_center().text_color(self.theme.text_primary).child(format!("{value}"))).child(more)
    }

    fn post_picker(&self, node: &Node, def: &ParamDef, cx: &mut Context<Self>) -> Div {
        let query = self.field.read(cx).value().to_string();
        let found = if query.trim().is_empty() { Vec::new() } else { self.library.find(&query, POST_MATCHES) };
        let current = div().text_size(self.theme.font_size_xs).text_color(self.theme.text_secondary).child(self.shown_value(node, def));
        let options = found.into_iter().map(|(id, text)| (id.as_str().to_string(), text)).collect();
        div().flex().flex_col().gap(self.theme.spacing_xs).child(current).child(Input::new(&self.field).small()).child(self.picks(node, def.key, options, "alchemy.sidebar.type_to_find", cx))
    }

    fn editor_body(&self, node: &Node, def: &ParamDef, cx: &mut Context<Self>) -> Div {
        let field_here = self.field_for == Some((node.id, def.key));
        match def.kind {
            ParamKind::Number { step, .. } => self.stepper(node, def.key, step, cx),
            ParamKind::Choice(options) => {
                let options = options.iter().map(|o| (o.to_string(), option_name(o))).collect();
                self.picks(node, def.key, options, "alchemy.param.unset", cx)
            }
            ParamKind::Text if field_here => div().child(Input::new(&self.field).small()),
            ParamKind::Text => div().child(self.shown_value(node, def)),
            ParamKind::Post if field_here => self.post_picker(node, def, cx),
            ParamKind::Post => div().child(self.shown_value(node, def)),
            ParamKind::Collection => self.picks(node, def.key, self.choices.collections.clone(), "alchemy.sidebar.no_collections", cx),
            ParamKind::Frame => self.picks(node, def.key, self.choices.frames.clone(), "alchemy.sidebar.no_frames", cx),
            ParamKind::Publication => self.picks(node, def.key, self.choices.publications.clone(), "alchemy.sidebar.no_publications", cx),
            ParamKind::Agent => self.picks(node, def.key, self.choices.agents.clone(), "alchemy.sidebar.no_agents", cx),
            ParamKind::Operator => {
                let options = operators().iter().map(|op| (op.key().to_string(), tr(&format!("studio.op.{}.name", op.key())))).collect();
                self.picks(node, def.key, options, "alchemy.add.no_operators_reason", cx)
            }
        }
    }

    /// Setting `def` of `node`, named, with its editor.
    pub(super) fn param_editor(&self, node: &Node, def: &ParamDef, cx: &mut Context<Self>) -> Div {
        let name = div().text_size(self.theme.font_size_xs).font_weight(FontWeight::SEMIBOLD).text_color(self.theme.text_secondary).child(param_name(def.key));
        div().flex().flex_col().gap(self.theme.spacing_2xs).child(name).child(self.editor_body(node, def, cx).text_size(self.theme.font_size_xs))
    }
}
