//! The toolbar: the tree drawer's button (where the tree is not a pane), back and forward, the
//! screen's title and the search box.

use crate::ui::components::NamedButton;
use crate::ui::components::DevId;
use crate::ui::dev_ids;
use crate::ui::features::docs::actions::{DocsAction, Send};
use crate::ui::features::docs::layout::DocsLayout;
use crate::ui::features::docs::panel::DocsPanel;
use crate::ui::icons::LucideIcon;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::input::Input;
use gpui_kit::component::{Disableable, Icon, Sizable};
use gpui_kit::*;
use rust_i18n::t;

/// A toolbar button sending `action`.
fn button(id: &'static str, icon: LucideIcon, key: &'static str, action: DocsAction, send: &Send) -> Button {
    let send = send.clone();
    Button::new(id).ghost().small().icon(Icon::new(icon)).named(t!(key).to_string()).on_click(move |_, window, cx| send(action.clone(), window, cx))
}

impl DocsPanel {
    pub(super) fn render_toolbar(&self, layout: DocsLayout, send: &Send, cx: &mut Context<Self>) -> Div {
        let theme = &self.theme;
        let drawer = (!layout.tree).then(|| button(dev_ids::DOCS_PAGES, LucideIcon::Menu, "docs.pages", DocsAction::Drawer, send));
        let back = button(dev_ids::DOCS_BACK, LucideIcon::ArrowLeft, "docs.back", DocsAction::Back, send).disabled(!self.history.can_go_back());
        let forward = button(dev_ids::DOCS_FORWARD, LucideIcon::ArrowRight, "docs.forward", DocsAction::Forward, send).disabled(!self.history.can_go_forward());
        let title = div().flex_1().min_w_0().truncate().text_size(theme.font_size_sm).font_weight(FontWeight::SEMIBOLD).text_color(theme.text_primary).child(t!("docs.title").to_string());
        div()
            .flex_none()
            .w_full()
            .h(theme.feed_header_height)
            .px(theme.spacing_sm)
            .flex()
            .items_center()
            .gap(theme.spacing_xs)
            .border_b(theme.border_width_hairline)
            .border_color(theme.border_subtle)
            .children(drawer)
            .child(back)
            .child(forward)
            .child(title)
            .child(self.render_search_box(cx))
    }

    fn render_search_box(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = &self.theme;
        let icon = Icon::new(LucideIcon::Search).size(theme.icon_size_md).text_color(theme.text_muted);
        div()
            .dev_id(dev_ids::DOCS_SEARCH)
            .role(Role::Search)
            .w(theme.docs_search_width)
            .min_w_0()
            .capture_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| this.on_search_key(event, window, cx)))
            .child(Input::new(&self.search.input).small().prefix(icon).cleanable(true))
    }
}
