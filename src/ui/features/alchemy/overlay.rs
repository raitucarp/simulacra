//! What floats over the bench at the pointer: the Add menu (its search field on top, then
//! the matching nodes or the nested families) or the selection's menu.

use super::add_menu::{matches, Addable};
use super::icons::node_icon;
use super::labels::{node_name, tr};
use super::panel::AlchemyPanel;
use crate::ui::components::DevId;
use crate::ui::dev_ids;
use crate::ui::icons::LucideIcon;
use gpui_kit::component::input::Input;
use gpui_kit::component::Sizable;
use gpui_kit::*;

impl AlchemyPanel {
    fn match_row(&self, index: usize, what: Addable, cx: &mut Context<Self>) -> impl IntoElement {
        let (icon, name) = match what {
            Addable::Kind(kind) => (node_icon(kind), node_name(kind)),
            Addable::Operator(key) => (crate::ui::features::text_studio::op_icon(key), tr(&format!("studio.op.{key}.name"))),
        };
        let hover = self.theme.hover_bg;
        div()
            .dev_id(dev_ids::item(dev_ids::ALCHEMY_ADD_MATCH, &index.to_string()))
            .flex()
            .items_center()
            .gap(self.theme.spacing_xs)
            .px(self.theme.spacing_sm)
            .py(self.theme.spacing_2xs)
            .rounded(self.theme.radius_sm)
            .hover(move |d| d.bg(hover))
            .cursor_pointer()
            .child(icon.icon().size(self.theme.icon_size_sm).text_color(self.theme.text_secondary))
            .child(div().text_size(self.theme.font_size_sm).text_color(self.theme.text_primary).child(name))
            .on_click(cx.listener(move |this, _, _, cx| this.pick(what, cx)))
    }

    /// The Add menu (search on top, then matches or the nested families) or a node's menu.
    pub(super) fn menu_overlay(&self, cx: &mut Context<Self>) -> Option<impl IntoElement> {
        let at = self.menu_at?;
        let theme = &self.theme;
        let mut body = div().occlude().on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation()).on_mouse_down(MouseButton::Right, |_, _, cx| cx.stop_propagation()).flex().flex_col().gap(theme.spacing_xs);
        if self.adding.is_some() {
            let query = self.search.read(cx).value().to_string();
            let found = matches(&query);
            let rows: Vec<_> = found.into_iter().enumerate().map(|(i, what)| self.match_row(i, what, cx)).collect();
            let search = div().p(theme.spacing_xs).rounded(theme.radius_md).bg(theme.bg_elevated).border(theme.border_width_hairline).border_color(theme.border).child(Input::new(&self.search).small().prefix(LucideIcon::Search.icon()));
            body = body.w(theme.alchemy_add_width).child(search);
            if query.trim().is_empty() {
                body = body.children(self.menu.view());
            } else {
                let list = div().max_h(theme.alchemy_add_height).overflow_hidden().p(theme.spacing_xs).rounded(theme.radius_md).bg(theme.bg_elevated).border(theme.border_width_hairline).border_color(theme.border);
                body = body.child(if rows.is_empty() { list.text_size(theme.font_size_xs).text_color(theme.text_muted).child(tr("alchemy.add.no_match")) } else { list.children(rows) });
            }
        } else {
            body = body.children(self.menu.view());
        }
        Some(deferred(anchored().position(point(px(at.0), px(at.1))).snap_to_window_with_margin(theme.spacing_md).child(div().dev_id(dev_ids::ALCHEMY_ADD).child(body))))
    }
}
