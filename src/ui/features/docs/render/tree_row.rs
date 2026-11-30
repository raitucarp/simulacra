//! One row of the page tree.

use crate::theme::ThemeTokens;
use crate::ui::dev_ids;
use crate::ui::features::docs::actions::DocsAction;
use crate::ui::features::docs::icons::docs_icon;
use crate::ui::features::docs::panel::DocsPanel;
use crate::ui::features::docs::tree_rows::{TreeKind, TreeRow};
use crate::ui::features::forge::widgets::focus_ring_shadow;
use crate::ui::icons::LucideIcon;
use gpui_kit::component::Icon;
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

const CHEVRON_ID: &str = "docs-tree-fold";

/// How a row is marked.
pub(super) struct Marks {
    /// The open page.
    pub active: bool,
    /// Where the arrow keys are.
    pub cursor: bool,
}

/// A group's heading.
pub(super) fn separator(row: &TreeRow, theme: &ThemeTokens) -> Div {
    div().pt(theme.spacing_md).pb(theme.spacing_2xs).pl(theme.spacing_sm + theme.docs_tree_indent * row.depth as f32).text_size(theme.font_size_2xs).font_weight(FontWeight::SEMIBOLD).text_color(theme.text_muted).child(row.title.clone())
}

fn row_icon(row: &TreeRow, theme: &ThemeTokens) -> Option<Icon> {
    let icon = match &row.kind {
        TreeKind::Link { .. } => Some(LucideIcon::ArrowRight),
        _ => row.icon.as_deref().and_then(docs_icon),
    };
    icon.map(|icon| Icon::new(icon).flex_none().size(theme.icon_size_md).text_color(theme.text_muted))
}

/// The chevron folding a folder; clicking it leaves the open page alone.
fn fold_button(path: &str, open: bool, cx: &mut Context<DocsPanel>, theme: &ThemeTokens) -> Stateful<Div> {
    let (folder, hover) = (path.to_string(), theme.text_primary);
    let icon = if open { LucideIcon::ChevronDown } else { LucideIcon::ChevronRight };
    div()
        .id(SharedString::from(format!("{CHEVRON_ID}-{path}")))
        .flex_none()
        .p(theme.spacing_2xs)
        .text_color(theme.text_muted)
        .hover(move |style| style.text_color(hover))
        .on_click(cx.listener(move |this, _, window, cx| {
            cx.stop_propagation();
            this.act(DocsAction::Folder(folder.clone()), window, cx);
        }))
        .child(Icon::new(icon).size(theme.icon_size_sm))
}

/// The row of a page, folder or link; choosing it opens the page.
pub(super) fn tree_row(row: &TreeRow, key: &str, marks: Marks, cx: &mut Context<DocsPanel>, theme: &ThemeTokens) -> Stateful<Div> {
    let (hover_bg, chosen) = (theme.hover_bg, key.to_string());
    let color = if marks.active { theme.text_primary } else { theme.text_secondary };
    let fold = if let TreeKind::Folder { path, open, .. } = &row.kind { Some((path, *open)) } else { None };
    div()
        .id(dev_ids::item(dev_ids::DOCS_TREE_ROW, key))
        .role(Role::TreeItem)
        .aria_level(row.depth + 1)
        .aria_label(row.title.clone())
        .aria_selected(marks.active)
        .when_some(fold, |row, (_, open)| row.aria_expanded(open))
        .w_full()
        .min_h(theme.nav_row_height)
        .pl(theme.spacing_sm + theme.docs_tree_indent * row.depth as f32)
        .pr(theme.spacing_2xs)
        .py(theme.spacing_2xs)
        .flex()
        .flex_none()
        .items_center()
        .gap(theme.spacing_xs)
        .rounded(theme.radius_sm)
        .cursor_pointer()
        .when(marks.active, |row| row.bg(theme.bg_tab_active))
        .when(!marks.active, |row| row.hover(move |style| style.bg(hover_bg)))
        .when(marks.cursor, |row| row.shadow(focus_ring_shadow(theme)))
        .on_click(cx.listener(move |this, _, window, cx| this.choose_tree_row(&chosen, window, cx)))
        .children(row_icon(row, theme))
        .child(div().flex_1().min_w_0().text_size(theme.font_size_label).text_color(color).when(marks.active, |label| label.font_weight(FontWeight::SEMIBOLD)).child(row.title.clone()))
        .children(fold.map(|(path, open)| fold_button(path, open, cx, theme)))
}
