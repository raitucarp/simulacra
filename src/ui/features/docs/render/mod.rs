//! The docs screen: a toolbar (back, forward, search) over the page tree, the reading pane and
//! the page's contents.

mod blocks;
mod boxes;
mod callout;
mod cards;
mod contents;
mod ctx;
mod figure;
mod files;
mod footer;
mod header;
mod level;
mod reader;
mod results;
mod table;
mod text;
mod toolbar;
mod tree;
mod tree_row;
mod version;
mod zoom;

use super::actions::{DocsAction, Send};
use super::layout::DocsLayout;
use super::panel::{DocsPanel, FindInDocs, GoBack, GoForward, DOCS_KEY_CONTEXT};
use crate::ui::components::{measured_width, DevId};
use crate::ui::dev_ids;
use crate::ui::responsive::LayoutClass;
use gpui_kit::*;
use std::rc::Rc;

const WIDTH_ID: &str = "docs-width";

impl DocsPanel {
    /// Hands actions to this screen.
    fn sender(&self, cx: &Context<Self>) -> Send {
        let panel = cx.entity().downgrade();
        Rc::new(move |action: DocsAction, window, cx| {
            let _ = panel.update(cx, |this, cx| this.act(action, window, cx));
        })
    }

    /// The panes under the toolbar.
    fn render_panes(&mut self, layout: DocsLayout, send: &Send, cx: &mut Context<Self>) -> Div {
        let tree = layout.tree.then(|| self.render_tree_pane(cx));
        let rail = (layout.rail && !self.is_searching()).then(|| self.render_contents_rail(send));
        let body = match self.is_searching() {
            true => self.render_results(send).into_any_element(),
            false => self.render_reader(layout, send, cx).into_any_element(),
        };
        div().flex_1().min_h_0().w_full().flex().children(tree).child(div().flex_1().min_w_0().h_full().child(body)).children(rail)
    }
}

impl Render for DocsPanel {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (width, probe) = measured_width(WIDTH_ID, window, cx);
        let layout = DocsLayout::of(LayoutClass::of_window(window, &self.theme), width, &self.theme);
        let send = self.sender(cx);
        self.tree_has_focus = self.tree_focus.is_focused(window);
        let shown = self.drawer && !layout.tree;
        self.drawer_return.sync(usize::from(shown), None, window, cx); // U-27: the keyboard back to the Pages button
        let drawer = shown.then(|| self.render_tree_drawer(&send, cx));
        let zoom = self.render_zoom(&send, width, window);
        let toolbar = self.render_toolbar(layout, &send, cx);
        let panes = self.render_panes(layout, &send, cx);
        // P17: with no page that way, the key and the side buttons go on to the window's Back.
        let back = |forward: bool| cx.listener(move |this, _: &MouseDownEvent, _, cx| if this.step_pages(forward, cx) { cx.stop_propagation() });
        div()
            .dev_id(dev_ids::DOCS)
            .role(Role::Main)
            .key_context(DOCS_KEY_CONTEXT)
            .relative()
            .size_full()
            .flex()
            .flex_col()
            .bg(self.theme.bg_app)
            .on_action(cx.listener(|this, _: &GoBack, _, cx| if !this.step_pages(false, cx) { cx.propagate() }))
            .on_action(cx.listener(|this, _: &GoForward, _, cx| if !this.step_pages(true, cx) { cx.propagate() }))
            .on_action(cx.listener(|this, _: &FindInDocs, window, cx| this.focus_search(window, cx)))
            .on_mouse_down(MouseButton::Navigate(NavigationDirection::Back), back(false))
            .on_mouse_down(MouseButton::Navigate(NavigationDirection::Forward), back(true))
            .capture_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| this.on_escape(event, window, cx)))
            .child(probe)
            .child(toolbar)
            .child(panes)
            .children(drawer)
            .children(zoom)
    }
}
