//! `<Files>`: a listing of folders and files.

use crate::docs::FileNode;
use crate::theme::ThemeTokens;
use crate::ui::icons::LucideIcon;
use gpui_kit::component::Icon;
use gpui_kit::*;

/// The listing, folders open.
pub(super) fn files(nodes: &[FileNode], theme: &ThemeTokens) -> Div {
    let mut rows = Vec::new();
    collect(nodes, 0, theme, &mut rows);
    div()
        .w_full()
        .p(theme.card_padding)
        .flex()
        .flex_col()
        .gap(theme.spacing_2xs)
        .rounded(theme.radius_md)
        .border(theme.border_width_hairline)
        .border_color(theme.border_subtle)
        .bg(theme.bg_card)
        .children(rows)
}

fn collect(nodes: &[FileNode], depth: usize, theme: &ThemeTokens, rows: &mut Vec<Div>) {
    for node in nodes {
        rows.push(row(node, depth, theme));
        collect(node.children.as_deref().unwrap_or_default(), depth + 1, theme, rows);
    }
}

fn row(node: &FileNode, depth: usize, theme: &ThemeTokens) -> Div {
    let icon = if node.children.is_some() { LucideIcon::Folder } else { LucideIcon::FileText };
    div()
        .flex()
        .items_center()
        .gap(theme.spacing_xs)
        .pl(theme.docs_tree_indent * depth as f32)
        .font_family(theme.font_family_mono.clone())
        .text_size(theme.font_size_sm)
        .text_color(theme.text_secondary)
        .child(Icon::new(icon).size(theme.icon_size_lg).text_color(theme.text_muted))
        .child(div().min_w_0().truncate().child(node.name.clone()))
}
