//! The radial picker that opens where a new connection was dropped: the eight types in a
//! ring, each with its picture, and "Custom" in the middle. Picking one draws the
//! connection and selects it, so the inspector can restyle or name it.

use super::panel::{CanvasPanel, Pending};
use crate::domain::canvas::{Connection, LinkKind};
use crate::ui::components::DevId;
use crate::ui::dev_ids;
use crate::ui::features::mind_graph::viewport::Frame;
use crate::ui::illustration::{Illustration, LinkArt};
use gpui_kit::*;
use rust_i18n::t;

/// The types on the ring (Custom sits in the middle).
const RING: [LinkKind; 8] = [
    LinkKind::Supports, LinkKind::Causes, LinkKind::LeadsTo, LinkKind::Answers,
    LinkKind::PartOf, LinkKind::ExampleOf, LinkKind::QuestionFor, LinkKind::Contradicts,
];
const HALF: f32 = 2.0;

impl CanvasPanel {
    /// Draws the pending connection as `kind` (a custom one starts with a stock name).
    pub(super) fn pick_link(&mut self, kind: LinkKind, window: &mut Window, cx: &mut Context<Self>) {
        let Some(Pending { from, to, .. }) = self.pending.take() else { return };
        let mut link = Connection::new(0, &from, &to, kind);
        if kind == LinkKind::Custom {
            link.label = t!("canvas.link.custom_default").to_string();
        }
        let mut made = None;
        self.edit(cx, |spec| made = spec.connect(link).ok());
        if let Some(id) = made {
            self.select_link(id, window, cx);
        }
    }

    fn type_button(&self, kind: LinkKind, (x, y): (f32, f32), cx: &mut Context<Self>) -> Stateful<Div> {
        let theme = &self.theme;
        let size = theme.canvas_radial_button;
        let art = Illustration::asset(LinkArt::of(kind).path(), LinkArt::KIND).width(theme.canvas_link_icon_size);
        let name = crate::ui::features::data::tr(&format!("canvas.link.kind.{}", kind.key()));
        div()
            .id(dev_ids::item(dev_ids::CANVAS_LINK_TYPE, kind.key()))
            .absolute()
            .left(px(x) - size / HALF)
            .top(px(y) - size / HALF)
            .size(size)
            .flex()
            .items_center()
            .justify_center()
            .rounded(theme.radius_full)
            .bg(theme.bg_card)
            .border(theme.border_width_hairline)
            .border_color(theme.border)
            .shadow_md()
            .cursor_pointer()
            .hover(|d| d.border_color(theme.accent_brand))
            .tooltip(move |window, cx| gpui_kit::component::tooltip::Tooltip::new(name.clone()).build(window, cx))
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| this.pick_link(kind, window, cx)))
            .child(art)
    }

    /// The ring around the drop point (relative to `frame`).
    pub(super) fn render_picker(&self, frame: &Frame, cx: &mut Context<Self>) -> Option<AnyElement> {
        let pending = self.pending.as_ref()?;
        let theme = &self.theme;
        let diameter = theme.canvas_radial_size;
        let radius = (diameter - theme.canvas_radial_button).as_f32() / HALF;
        let centre = diameter.as_f32() / HALF;
        let ring = RING.iter().enumerate().map(|(i, kind)| {
            let angle = std::f32::consts::TAU * i as f32 / RING.len() as f32 - std::f32::consts::FRAC_PI_2;
            self.type_button(*kind, (centre + radius * angle.cos(), centre + radius * angle.sin()), cx)
        });
        let ring: Vec<_> = ring.collect();
        let middle = self.type_button(LinkKind::Custom, (centre, centre), cx);
        let picker = div()
            .dev_id(dev_ids::CANVAS_LINK_PICKER)
            .absolute()
            .left(px(pending.at.0 - frame.x) - diameter / HALF)
            .top(px(pending.at.1 - frame.y) - diameter / HALF)
            .size(diameter)
            .rounded(theme.radius_full)
            .bg(super::paint::faded(theme.bg_app, theme.canvas_group_fill_opacity))
            .children(ring)
            .child(middle);
        Some(picker.into_any_element())
    }
}
