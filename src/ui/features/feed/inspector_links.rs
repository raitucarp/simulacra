//! P19 (U-48): one "Links here" part under the focused post, in place of the separate backlink
//! and "Used by other posts" boxes. First every thought that embeds, quotes or links to it (N1,
//! newest first, each with its author and opening words; a click focuses its thread; a locked
//! thought shows only its placeholder excerpt), then the posts using it as a property value,
//! grouped by key. Nothing when no post points here.

use super::inspector::InspectorContext;
use crate::domain::post::refs::Backlink;
use crate::domain::Post;
use crate::ui::components::{DevId, KeyboardStop};
use crate::ui::dev_ids;
use crate::ui::features::properties::links::{property_link_count, property_link_groups};
use crate::ui::icons::LucideIcon;
use gpui_kit::component::Icon;
use gpui_kit::*;
use rust_i18n::t;

const ROW_ID: &str = "inspector-backlink-";

/// The part, or nothing when no post refers to `post`.
pub(super) fn render_links_here(ctx: &InspectorContext<'_>, post: &Post) -> Option<AnyElement> {
    let links = ctx.state.backlinks(&post.id);
    let source = ctx.callbacks.data.as_ref();
    let groups = source.map(|source| property_link_groups(ctx.state, post, source, ctx.theme)).unwrap_or_default();
    if links.is_empty() && groups.is_empty() {
        return None;
    }
    let count = links.len() + source.map_or(0, |_| property_link_count(ctx.state, post));
    let theme = ctx.theme;
    let section = div()
        .dev_id(dev_ids::LINKS_HERE)
        .mx(theme.panel_padding)
        .my(theme.spacing_xs)
        .p(theme.spacing_sm)
        .rounded(theme.radius_md)
        .border(theme.border_width_hairline)
        .border_color(theme.border_subtle)
        .flex()
        .flex_col()
        .gap(theme.spacing_3xs)
        .child(heading(count, ctx))
        .children(links.iter().map(|link| row(ctx, link)))
        .children(groups);
    Some(section.into_any_element())
}

/// The link icon, "Links here" and how many posts point here.
fn heading(count: usize, ctx: &InspectorContext<'_>) -> Div {
    let theme = ctx.theme;
    let title = div().text_size(theme.font_size_xs).font_weight(FontWeight::SEMIBOLD).text_color(theme.text_primary).child(t!("feed.links_here").to_string());
    let count = div().text_size(theme.font_size_2xs).text_color(theme.text_muted).child(count.to_string());
    let icon = Icon::new(LucideIcon::Link2).size(theme.icon_size_sm).text_color(theme.accent_brand_text);
    div().flex().items_center().gap(theme.inline_gap).pb(theme.spacing_3xs).child(icon).child(title).child(count)
}

fn row(ctx: &InspectorContext<'_>, link: &Backlink) -> Stateful<Div> {
    let theme = ctx.theme;
    let author = ctx.state.get_post(&link.from).map(|from| ctx.state.author_of(from).name.clone()).unwrap_or_default();
    let label = t!(&format!("post.refs_by.{}", link.kind.key()), excerpt = ctx.state.resolve_wikilink_fast(link.from.as_str())).to_string();
    let (on_select, id, hover) = (ctx.callbacks.on_select.clone(), link.from.clone(), theme.hover_bg);
    div()
        .id(SharedString::from(format!("{ROW_ID}{}", link.from)))
        .px(theme.spacing_xs)
        .py(theme.spacing_3xs)
        .rounded(theme.radius_sm)
        .cursor_pointer()
        .hover(move |row| row.bg(hover))
        .pressable(theme, format!("{author}: {label}"), std::rc::Rc::new(move |window, cx| on_select(id.clone(), window, cx)))
        .flex()
        .items_center()
        .gap(theme.inline_gap)
        .text_size(theme.font_size_xs)
        .child(div().font_weight(FontWeight::MEDIUM).text_color(theme.text_secondary).child(author))
        .child(div().min_w_0().truncate().text_color(theme.text_muted).child(label))
}
