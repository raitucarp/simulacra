//! #456, P19: when the post a thread answers is no longer here (deleted, or in the Trash), the
//! chain opens with "A post no longer here", its threadline running down into the first card.

use super::inspector::InspectorContext;
use crate::ui::icons::LucideIcon;
use gpui_kit::component::Icon;
use gpui_kit::{div, AnyElement, IntoElement, ParentElement, Styled};
use rust_i18n::t;

/// The stand-in row over the chain, when `missing`.
pub(super) fn render_parent_gone(ctx: &InspectorContext<'_>, missing: bool) -> Option<AnyElement> {
    if !missing {
        return None;
    }
    let theme = ctx.theme;
    let line = div().w(theme.border_width_threadline).flex_1().min_h(theme.threadline_min_height).mt(theme.spacing_3xs).bg(theme.border_subtle);
    let marker = div()
        .flex_shrink_0()
        .w(theme.post_avatar_col_width)
        .flex()
        .flex_col()
        .items_center()
        .pt(theme.spacing_sm)
        .child(Icon::new(LucideIcon::Trash).size(theme.icon_size_sm).text_color(theme.text_muted))
        .child(line);
    let text = div().py(theme.spacing_sm).text_size(theme.font_size_xs).italic().text_color(theme.text_muted).child(t!("properties.missing_target").to_string());
    Some(div().w_full().px(theme.panel_padding).flex().gap(theme.spacing_md).child(marker).child(text).into_any_element())
}
