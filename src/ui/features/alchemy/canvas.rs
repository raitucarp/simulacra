//! The bench on screen: the run bar, then the canvas (grid and links painted under labelled
//! groups and node cards, the minimap over them, the Add or node menu floating at the
//! pointer) beside the properties sidebar. With no graph open, the gallery.

use super::geometry::to_screen;
use super::minimap::paint_minimap;
use super::paint::BenchPainter;
use super::panel::AlchemyPanel;
use crate::ui::components::DevId;
use crate::ui::dev_ids;
use crate::ui::features::mind_graph::viewport::Frame;
use gpui_kit::*;
use std::rc::Rc;

impl AlchemyPanel {
    fn painter_canvas(&self, top: bool) -> impl IntoElement {
        let (spec, view, theme, gesture) = (self.spec.clone(), self.view, self.theme.clone(), self.gesture);
        let slot = Rc::clone(&self.frame);
        canvas(
            move |bounds, _, _| {
                if !top {
                    slot.set(Some(Frame::from(bounds)));
                }
            },
            move |bounds, (), window, _| {
                let painter = BenchPainter { spec: &spec, view, frame: Frame::from(bounds), theme: &theme, gesture };
                if top { paint_minimap(&painter, window) } else { painter.paint(window) }
            },
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full()
    }

    fn group_boxes(&self, frame: &Frame) -> Vec<AnyElement> {
        let theme = &self.theme;
        self.spec.groups.iter().enumerate().map(|(index, group)| {
            let (x, y) = to_screen(self.view, frame, (group.at.0 as f32, group.at.1 as f32));
            let (w, h) = (group.size.0 as f32 * self.view.zoom, group.size.1 as f32 * self.view.zoom);
            div()
                .dev_id(dev_ids::item(dev_ids::ALCHEMY_GROUP, &index.to_string()))
                .absolute()
                .left(px(x - frame.x))
                .top(px(y - frame.y))
                .w(px(w))
                .h(px(h))
                .p(theme.spacing_xs)
                .rounded(theme.radius_lg)
                .bg(theme.bg_callout)
                .border(theme.border_width_hairline)
                .border_color(theme.border_subtle)
                .text_size(theme.font_size_xs)
                .text_color(theme.text_muted)
                .child(group.label.clone())
                .into_any_element()
        }).collect()
    }

    fn render_bench(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let frame = self.frame();
        let groups = frame.map(|f| self.group_boxes(&f)).unwrap_or_default();
        let nodes: Vec<AnyElement> = frame.map(|f| self.spec.nodes.iter().map(|n| self.node_card(n, &f, cx).into_any_element()).collect()).unwrap_or_default();
        div()
            .dev_id(dev_ids::ALCHEMY_CANVAS)
            .relative()
            .flex_1()
            .min_w_0()
            .h_full()
            .overflow_hidden()
            .bg(self.theme.bg_app)
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::on_key))
            .on_mouse_down(MouseButton::Left, cx.listener(Self::on_press))
            .on_mouse_down(MouseButton::Middle, cx.listener(Self::on_press_middle))
            .on_mouse_down(MouseButton::Right, cx.listener(Self::on_secondary_press))
            .on_mouse_move(cx.listener(Self::on_move))
            .on_mouse_up(MouseButton::Left, cx.listener(Self::on_release))
            .on_mouse_up(MouseButton::Middle, cx.listener(Self::on_release))
            .on_scroll(cx.listener(Self::on_scroll))
            .child(self.painter_canvas(false))
            .children(groups)
            .children(nodes)
            .child(self.painter_canvas(true))
            .children(self.menu_overlay(cx))
    }
}

impl Render for AlchemyPanel {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.graph.is_none() {
            return div().size_full().bg(self.theme.bg_app).child(self.render_gallery(cx)).into_any_element();
        }
        self.sync_field(window, cx);
        div()
            .dev_id(dev_ids::ALCHEMY)
            .size_full()
            .flex()
            .flex_col()
            .bg(self.theme.bg_app)
            .child(self.render_run_bar(cx))
            .child(div().flex_1().min_h_0().flex().child(self.render_bench(cx)).child(self.render_sidebar(cx)))
            .into_any_element()
    }
}
