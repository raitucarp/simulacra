//! The page tree: a pane beside the text, or a drawer over it.

use super::tree_row::{separator, tree_row, Marks};
use crate::ui::atoms::ElevationExt;
use crate::ui::components::{observed, DevId};
use crate::ui::dev_ids;
use crate::ui::features::docs::actions::{DocsAction, Send};
use crate::ui::features::docs::panel::DocsPanel;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::*;

const SCROLL_ID: &str = "docs-tree-scroll";
const SCRIM_ID: &str = "docs-drawer-scrim";
const TAB_ORDER: isize = 0;

impl DocsPanel {
    fn render_tree(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = self.theme.clone();
        let current = self.history.current().unwrap_or_default().to_string();
        let rows: Vec<AnyElement> = self
            .tree_rows()
            .iter()
            .map(|row| match row.key() {
                None => separator(row, &theme).into_any_element(),
                Some(key) => {
                    let marks = Marks { active: row.is_page(&current), cursor: self.tree_has_focus && key == self.tree_cursor };
                    observed(tree_row(row, key, marks, cx, &theme)).into_any_element()
                }
            })
            .collect();
        div()
            .id(SCROLL_ID)
            .role(Role::Tree)
            .track_focus(&self.tree_focus)
            .tab_index(TAB_ORDER)
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| this.on_tree_key(event, window, cx)))
            .size_full()
            .overflow_y_scroll()
            .track_scroll(&self.tree_scroll)
            .p(theme.panel_padding_compact)
            .flex()
            .flex_col()
            .children(rows)
    }

    /// The tree as a pane.
    pub(super) fn render_tree_pane(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = &self.theme;
        div()
            .dev_id(dev_ids::DOCS_TREE)
            .role(Role::Navigation)
            .flex_none()
            .relative()
            .w(theme.docs_tree_width)
            .h_full()
            .bg(theme.bg_sidebar)
            .border_r(theme.border_width_hairline)
            .border_color(theme.border_subtle)
            .child(self.render_tree(cx))
            .vertical_scrollbar(&self.tree_scroll)
    }

    /// The tree as a drawer over a scrim that closes it.
    pub(super) fn render_tree_drawer(&self, send: &Send, cx: &mut Context<Self>) -> impl IntoElement {
        let (theme, close) = (&self.theme, send.clone());
        let scrim = div().id(SCRIM_ID).absolute().inset_0().bg(theme.bg_scrim).on_click(move |_, window, cx| close(DocsAction::Drawer, window, cx));
        let panel = div()
            .dev_id(dev_ids::DOCS_DRAWER)
            .role(Role::Navigation)
            .absolute()
            .top_0()
            .bottom_0()
            .left_0()
            .w(theme.docs_drawer_width)
            .max_w_full()
            .occlude()
            .bg(theme.bg_sidebar)
            .border_r(theme.border_width_hairline)
            .border_color(theme.border)
            .elevation_shadow(theme)
            .child(self.render_tree(cx))
            .vertical_scrollbar(&self.tree_scroll);
        div().absolute().top(theme.feed_header_height).bottom_0().left_0().right_0().child(scrim).child(panel)
    }
}
