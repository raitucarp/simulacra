//! The inspector of the selected connection, floating at the board's top right: its type,
//! direction, line, colour and label, its "why" note (written or opened), flipping its ends
//! and removing it.

use crate::ui::components::NamedButton;
use super::events::CanvasEvent;
use super::link_controls::{DASHES, DIRECTIONS, ROUTES, WEIGHTS};
use super::panel::CanvasPanel;
use crate::domain::canvas::derived::is_derived;
use crate::domain::canvas::Connection;
use crate::ui::components::DevId;
use crate::ui::dev_ids;
use crate::ui::features::data::tr;
use crate::ui::icons::LucideIcon;
use crate::ui::menus::render_menu;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::component::menu::DropdownMenu;
use gpui_kit::component::{Icon, Sizable};
use gpui_kit::*;
use rust_i18n::t;
use std::rc::Rc;

/// Keeps the selected connection's label in step with the label field.
pub(super) fn watch_label(label: &Entity<InputState>, window: &mut Window, cx: &mut Context<CanvasPanel>) -> Subscription {
    cx.subscribe_in(label, window, |this, field, event: &InputEvent, _, cx| {
        if !matches!(event, InputEvent::Change) {
            return;
        }
        let words = field.read(cx).value().trim().to_string();
        let current = this.link.and_then(|id| this.spec()?.link(id)).map(|link| link.label.clone());
        if current.is_some_and(|label| label != words) {
            this.restyle_as("label", cx, |link| link.label = words);
        }
    })
}

impl CanvasPanel {
    /// Selects connection `id` and puts its label in the field.
    pub(super) fn select_link(&mut self, id: u32, window: &mut Window, cx: &mut Context<Self>) {
        self.link = (!is_derived(id)).then_some(id);
        self.selection.clear();
        let label = self.spec().and_then(|spec| spec.link(id)).map(|link| link.label.clone()).unwrap_or_default();
        self.label.update(cx, |field, cx| field.set_value(label, window, cx));
        cx.notify();
    }

    fn row(&self, key: &str, control: impl IntoElement) -> Div {
        let theme = &self.theme;
        let name = div().text_size(theme.font_size_xs).text_color(theme.text_muted).child(tr(key));
        div().flex().flex_col().gap(theme.spacing_xs).child(name).child(control)
    }

    /// Two controls side by side, sharing the width.
    fn pair(&self, left: Div, right: Div) -> Div {
        div().flex().gap(self.theme.control_gap).child(left.flex_1().min_w_0()).child(right.flex_1().min_w_0())
    }

    fn actions(&self, link: &Connection, cx: &mut Context<Self>) -> Div {
        let theme = &self.theme;
        let why = match link.why.clone() {
            Some(post) => Button::new("canvas-why-open").small().outline().icon(Icon::new(LucideIcon::StickyNote)).label(t!("canvas.link.why_open").to_string()).on_click(cx.listener(move |_, _, _, cx| cx.emit(CanvasEvent::OpenPost(post.clone())))),
            None => Button::new("canvas-why-write").small().outline().icon(Icon::new(LucideIcon::PenLine)).label(t!("canvas.link.why_write").to_string()).on_click(cx.listener({
                let id = link.id;
                move |this, _, _, cx| this.ask(cx, |canvas| CanvasEvent::WriteWhy(canvas, id))
            })),
        };
        let flip = Button::new("canvas-link-flip").small().ghost().icon(Icon::new(LucideIcon::ArrowLeftRight)).named(t!("canvas.link.flip").to_string()).on_click(cx.listener(|this, _, _, cx| this.restyle(cx, |link| std::mem::swap(&mut link.from, &mut link.to))));
        let remove = Button::new("canvas-link-remove").small().ghost().icon(Icon::new(LucideIcon::Trash)).named(t!("canvas.link.remove").to_string()).on_click(cx.listener(|this, _, window, cx| this.remove_selected(window, cx)));
        div().flex().items_center().gap(theme.control_gap).child(why).child(div().ml_auto().flex().gap(theme.spacing_xs).child(flip).child(remove))
    }

    /// The inspector, while a connection is selected.
    pub(super) fn render_inspector(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let link = self.link.and_then(|id| self.spec()?.link(id)).cloned()?;
        let theme = &self.theme;
        let menu = Rc::new(self.type_menu(cx));
        let kind_name = tr(&format!("canvas.link.kind.{}", link.kind.key()));
        let kind = Button::new("canvas-link-kind").small().outline().icon(Icon::new(super::link_controls::kind_icon(link.kind))).label(kind_name).dropdown_caret(true).dropdown_menu(move |popup, window, cx| render_menu(popup, &menu, window, cx));
        let panel = div()
            .dev_id(dev_ids::CANVAS_INSPECTOR)
            .absolute()
            .top(theme.spacing_md)
            .right(theme.spacing_md)
            .w(theme.canvas_inspector_width)
            .p(theme.card_padding)
            .flex()
            .flex_col()
            .gap(theme.stack_gap)
            .rounded(theme.radius_lg)
            .bg(theme.bg_card)
            .border(theme.border_width_hairline)
            .border_color(theme.border)
            .shadow_lg()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(self.pair(self.row("canvas.link.type", kind), self.row("canvas.link.label", Input::new(&self.label).small())))
            .child(self.pair(self.row("canvas.link.direction.title", self.switch(DIRECTIONS, link.direction, |l, v| l.direction = v, cx)), self.row("canvas.link.routing.title", self.switch(ROUTES, link.routing, |l, v| l.routing = v, cx))))
            .child(self.pair(self.row("canvas.link.dash.title", self.switch(DASHES, link.style.dash, |l, v| l.style.dash = v, cx)), self.row("canvas.link.weight.title", self.switch(WEIGHTS, link.style.weight, |l, v| l.style.weight = v, cx))))
            .child(self.row("canvas.link.colour", self.swatches(link.style.tint, cx)))
            .child(self.actions(&link, cx));
        Some(panel.into_any_element())
    }
}
