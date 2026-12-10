//! The inspector's Properties section under the focused post: its properties as chips (with
//! Add and Manage), then the posts using it as a property value, grouped by key ("Used as
//! 'source' by 3 posts"), each group expanding to its posts. Each part without anything shows
//! its small picture. Nothing on a locked post.

use crate::ui::components::NamedButton;
use super::chip::{property_chip, ChipParts, OpenTarget};
use super::keys::{key_icon, key_label, kind_icon, target_title};
use super::picker::send;
use super::PropertyEvent;
use crate::domain::post::properties::properties_of;
use crate::domain::Post;
use crate::i18n::plural_key;
use crate::state::store::PropertyBacklinks;
use crate::state::AppState;
use crate::theme::ThemeTokens;
use crate::ui::components::DevId;
use crate::ui::dev_ids;
use crate::ui::features::data::sheet::heading;
use crate::ui::features::data::{tr, DataAction, DataEvent, DataSource};
use crate::ui::icons::LucideIcon;
use crate::ui::illustration::{EmptyKey, Illustration};
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::{Icon, Sizable};
use gpui_kit::*;
use rust_i18n::t;
use std::rc::Rc;

/// A small picture beside a line saying what is missing.
fn empty_line(art: EmptyKey, key: &str, theme: &ThemeTokens) -> Div {
    div().flex().items_center().gap(theme.spacing_sm).child(Illustration::empty(art).width(theme.art_compact_width)).child(div().flex_1().min_w_0().text_size(theme.font_size_2xs).text_color(theme.text_muted).child(tr(key)))
}

fn open_target(on_event: &DataAction) -> OpenTarget {
    let on_event = on_event.clone();
    Rc::new(move |id, window, cx| on_event(DataEvent::Property(PropertyEvent::Open(id)), window, cx))
}

fn header(post: &Post, on_event: &DataAction, theme: &ThemeTokens) -> Div {
    let add = Button::new("inspector-property-add").ghost().xsmall().icon(Icon::new(LucideIcon::Plus)).label(tr("properties.menu.add")).on_click(send(on_event, PropertyEvent::Add(post.id.clone(), None)));
    let manage = Button::new("inspector-property-manage").ghost().small().icon(Icon::new(LucideIcon::Sliders)).named(tr("properties.menu.manage")).on_click(send(on_event, PropertyEvent::Manage(post.id.clone())));
    let title = div().flex_1().text_size(theme.font_size_xs).font_weight(FontWeight::SEMIBOLD).text_color(theme.text_primary).child(tr("properties.menu.title"));
    div().flex().items_center().gap(theme.inline_gap).child(Icon::new(LucideIcon::Waypoints).size(theme.icon_size_sm).text_color(theme.accent_brand_text)).child(title).child(add).child(manage)
}

fn chips(state: &AppState, post: &Post, on_event: &DataAction, theme: &ThemeTokens) -> Div {
    let shown = properties_of(post);
    if shown.is_empty() {
        return empty_line(EmptyKey::NoProperties, "properties.empty.inspector", theme);
    }
    let chips = shown.iter().enumerate().map(|(at, shown)| {
        let target = state.get_post(&shown.property.value);
        let parts = ChipParts { scope: format!("inspector-{}-{at}", post.id), property: &shown.property, annotation: shown.annotation, target, author: target.map(|target| state.author_of(target)), show_key: true };
        property_chip(parts, Some(open_target(on_event)), theme)
    });
    div().flex().flex_wrap().gap(theme.spacing_xs).children(chips)
}

fn group(state: &AppState, group: &PropertyBacklinks, open: bool, on_event: &DataAction, theme: &ThemeTokens) -> Div {
    let count = group.posts.len();
    let plural = plural_key("properties.backlinks.used_as", count);
    let label = t!(plural.as_str(), key = key_label(&group.key), count = count).to_string();
    let chevron = if open { LucideIcon::ChevronDown } else { LucideIcon::ChevronRight };
    let hover = theme.hover_bg;
    let toggle = div().id(SharedString::from(format!("property-backlinks-{}", group.key.replace(' ', "_")))).flex().items_center().gap(theme.inline_gap).px(theme.spacing_xs).py(theme.spacing_3xs).rounded(theme.radius_sm).cursor_pointer().hover(move |row| row.bg(hover)).on_click(send(on_event, PropertyEvent::ToggleBacklinks(group.key.clone()))).child(Icon::new(chevron).size(theme.icon_size_xs).text_color(theme.text_muted)).child(Icon::new(key_icon(&group.key)).size(theme.icon_size_xs).text_color(theme.accent_brand_text)).child(div().text_size(theme.font_size_xs).text_color(theme.text_secondary).child(label));
    let posts = group.posts.iter().filter(|_| open).filter_map(|id| state.get_post(id)).map(|post| {
        let author = state.author_of(post).name.clone();
        let line = div().flex_1().min_w_0().truncate().text_color(theme.text_muted).child(target_title(Some(post)));
        div().id(SharedString::from(format!("property-backlink-{}-{}", group.key.replace(' ', "_"), post.id))).ml(theme.spacing_lg).flex().items_center().gap(theme.inline_gap).px(theme.spacing_xs).rounded(theme.radius_sm).cursor_pointer().hover(move |row| row.bg(hover)).text_size(theme.font_size_2xs).on_click(send(on_event, PropertyEvent::Open(post.id.clone()))).child(Icon::new(kind_icon(post)).size(theme.icon_size_xs).text_color(theme.text_muted)).child(div().flex_none().font_weight(FontWeight::MEDIUM).text_color(theme.text_secondary).child(author)).child(line)
    });
    div().flex().flex_col().gap(theme.spacing_3xs).child(toggle).children(posts)
}

fn backlinks(state: &AppState, post: &Post, source: &DataSource, theme: &ThemeTokens) -> Div {
    let groups = state.property_backlinks(&post.id);
    let title = heading(tr("properties.backlinks.title"), theme);
    if groups.is_empty() {
        return div().flex().flex_col().gap(theme.spacing_xs).child(title).child(empty_line(EmptyKey::NoPropertyBacklinks, "properties.backlinks.empty", theme));
    }
    let open = &source.ideas.properties.open_backlinks;
    let rows = groups.iter().map(|item| group(state, item, open.contains(&item.key), &source.on_event, theme));
    div().flex().flex_col().gap(theme.spacing_xs).child(title).children(rows)
}

/// The section of the focused `post`; `None` on a locked post or without the data controls.
pub fn render_properties_section(state: &AppState, post: &Post, source: Option<&DataSource>, theme: &ThemeTokens) -> Option<AnyElement> {
    let source = source.filter(|_| !post.is_locked())?;
    let section = div()
        .dev_id(dev_ids::PROPERTY_INSPECTOR)
        .mx(theme.panel_padding)
        .my(theme.spacing_sm)
        .p(theme.spacing_sm)
        .rounded(theme.radius_md)
        .border(theme.border_width_hairline)
        .border_color(theme.border_subtle)
        .flex()
        .flex_col()
        .gap(theme.spacing_sm)
        .child(header(post, &source.on_event, theme))
        .child(chips(state, post, &source.on_event, theme))
        .child(backlinks(state, post, source, theme));
    Some(section.into_any_element())
}
