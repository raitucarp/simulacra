//! P19: the property half of the inspector's "Links here": the posts using the focused post as a
//! property value, grouped by key ("Used as 'source' by 3 posts"), each group opening to its posts.

use super::keys::{key_icon, key_label, kind_icon, target_title};
use super::PropertyEvent;
use crate::domain::Post;
use crate::i18n::plural_key;
use crate::state::store::PropertyBacklinks;
use crate::state::AppState;
use crate::theme::ThemeTokens;
use crate::ui::components::{Activate, KeyboardStop};
use crate::ui::features::data::{DataAction, DataEvent, DataSource};
use crate::ui::icons::LucideIcon;
use gpui_kit::component::Icon;
use gpui_kit::*;
use rust_i18n::t;
use std::rc::Rc;

/// Sends `event` when pressed.
fn activate(on_event: &DataAction, event: PropertyEvent) -> Activate {
    let on_event = on_event.clone();
    Rc::new(move |window, cx| on_event(DataEvent::Property(event.clone()), window, cx))
}

/// The groups of posts using `post` as a property value; none on a locked post.
pub fn property_link_groups(state: &AppState, post: &Post, source: &DataSource, theme: &ThemeTokens) -> Vec<Div> {
    if post.is_locked() {
        return Vec::new();
    }
    let open = &source.ideas.properties.open_backlinks;
    state.property_backlinks(&post.id).iter().map(|item| group(state, item, open.contains(&item.key), &source.on_event, theme)).collect()
}

/// How many posts the groups of `post` hold.
pub fn property_link_count(state: &AppState, post: &Post) -> usize {
    if post.is_locked() {
        return 0;
    }
    state.property_backlinks(&post.id).iter().map(|group| group.posts.len()).sum()
}

fn group(state: &AppState, group: &PropertyBacklinks, open: bool, on_event: &DataAction, theme: &ThemeTokens) -> Div {
    let count = group.posts.len();
    let plural = plural_key("properties.backlinks.used_as", count);
    let label = t!(plural.as_str(), key = key_label(&group.key), count = count).to_string();
    let chevron = if open { LucideIcon::ChevronDown } else { LucideIcon::ChevronRight };
    let (hover, slug) = (theme.hover_bg, group.key.replace(' ', "_"));
    let toggle = div()
        .id(SharedString::from(format!("property-backlinks-{slug}")))
        .flex()
        .items_center()
        .gap(theme.inline_gap)
        .px(theme.spacing_xs)
        .py(theme.spacing_3xs)
        .rounded(theme.radius_sm)
        .cursor_pointer()
        .hover(move |row| row.bg(hover))
        .pressable(theme, label.clone(), activate(on_event, PropertyEvent::ToggleBacklinks(group.key.clone())))
        .child(Icon::new(chevron).size(theme.icon_size_xs).text_color(theme.text_muted))
        .child(Icon::new(key_icon(&group.key)).size(theme.icon_size_xs).text_color(theme.accent_brand_text))
        .child(div().text_size(theme.font_size_xs).text_color(theme.text_secondary).child(label));
    let posts = group.posts.iter().filter(|_| open).filter_map(|id| state.get_post(id)).map(|post| post_row(state, post, &slug, on_event, theme));
    div().flex().flex_col().gap(theme.spacing_3xs).child(toggle).children(posts)
}

fn post_row(state: &AppState, post: &Post, slug: &str, on_event: &DataAction, theme: &ThemeTokens) -> Stateful<Div> {
    let (author, title, hover) = (state.author_of(post).name.clone(), target_title(Some(post)), theme.hover_bg);
    div()
        .id(SharedString::from(format!("property-backlink-{slug}-{}", post.id)))
        .ml(theme.spacing_lg)
        .flex()
        .items_center()
        .gap(theme.inline_gap)
        .px(theme.spacing_xs)
        .rounded(theme.radius_sm)
        .cursor_pointer()
        .hover(move |row| row.bg(hover))
        .text_size(theme.font_size_2xs)
        .pressable(theme, format!("{author}: {title}"), activate(on_event, PropertyEvent::Open(post.id.clone())))
        .child(Icon::new(kind_icon(post)).size(theme.icon_size_xs).text_color(theme.text_muted))
        .child(div().flex_none().font_weight(FontWeight::MEDIUM).text_color(theme.text_secondary).child(author))
        .child(div().flex_1().min_w_0().truncate().text_color(theme.text_muted).child(title))
}
