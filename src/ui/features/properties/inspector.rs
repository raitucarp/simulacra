//! The inspector's Properties part under the focused post: its properties as chips, with Add and
//! Manage. P19 (U-37): a post without properties shows it folded to one line ("Properties",
//! "Add property…"); opening or folding it is remembered for every post. The posts using this
//! one as a property value are listed under "Links here" ([`super::links`]). Nothing on a
//! locked post.

use super::chip::{property_chip, ChipParts, OpenTarget};
use super::picker::send;
use super::PropertyEvent;
use crate::domain::post::properties::properties_of;
use crate::domain::Post;
use crate::state::AppState;
use crate::theme::ThemeTokens;
use crate::ui::components::{DevId, NamedButton};
use crate::ui::dev_ids;
use crate::ui::features::data::{tr, DataAction, DataEvent, DataSource};
use crate::ui::icons::LucideIcon;
use crate::ui::illustration::{EmptyKey, Illustration};
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::{Icon, Sizable};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;
use std::rc::Rc;

/// Opens (`true`) or folds the part.
pub type ShowProperties = Rc<dyn Fn(bool, &mut Window, &mut App)>;

/// Whether the part is open and what opening or folding it does.
pub struct PropertiesFold {
    /// As the user last left it; unset: open when the post has properties.
    pub open: Option<bool>,
    pub on_show: ShowProperties,
}

fn open_target(on_event: &DataAction) -> OpenTarget {
    let on_event = on_event.clone();
    Rc::new(move |id, window, cx| on_event(DataEvent::Property(PropertyEvent::Open(id)), window, cx))
}

/// The chevron title (folds and opens), the count, Add and, when open, Manage.
fn header(post: &Post, count: usize, open: bool, fold: &PropertiesFold, on_event: &DataAction, theme: &ThemeTokens) -> Div {
    let (chevron, tip) = if open { (LucideIcon::ChevronDown, "properties.inspector.hide") } else { (LucideIcon::ChevronRight, "properties.inspector.show") };
    let on_show = fold.on_show.clone();
    let toggle = Button::new(dev_ids::PROPERTY_INSPECTOR_TOGGLE).ghost().xsmall().icon(Icon::new(chevron)).label(tr("properties.menu.title")).tooltip(tr(tip)).on_click(move |_, window, cx| on_show(!open, window, cx));
    let count = (count > 0).then(|| div().text_size(theme.font_size_2xs).text_color(theme.text_muted).child(count.to_string()));
    let add = Button::new("inspector-property-add").ghost().xsmall().icon(Icon::new(LucideIcon::Plus)).label(tr("properties.menu.add")).on_click(send(on_event, PropertyEvent::Add(post.id.clone(), None)));
    let manage = open.then(|| Button::new("inspector-property-manage").ghost().small().icon(Icon::new(LucideIcon::Sliders)).named(tr("properties.menu.manage")).on_click(send(on_event, PropertyEvent::Manage(post.id.clone()))));
    div().flex().items_center().gap(theme.inline_gap).child(toggle).children(count).child(div().flex_1()).child(add).children(manage)
}

/// The chips, or a small picture beside a line saying there are none yet.
fn chips(state: &AppState, post: &Post, on_event: &DataAction, theme: &ThemeTokens) -> Div {
    let shown = properties_of(post);
    if shown.is_empty() {
        let art = Illustration::empty(EmptyKey::NoProperties).width(theme.art_compact_width);
        let line = div().flex_1().min_w_0().text_size(theme.font_size_2xs).text_color(theme.text_muted).child(tr("properties.empty.inspector"));
        return div().flex().items_center().gap(theme.spacing_sm).child(art).child(line);
    }
    let chips = shown.iter().enumerate().map(|(at, shown)| {
        let target = state.get_post(&shown.property.value);
        let parts = ChipParts { scope: format!("inspector-{}-{at}", post.id), property: &shown.property, annotation: shown.annotation, target, author: target.map(|target| state.author_of(target)), show_key: true };
        property_chip(parts, Some(open_target(on_event)), theme)
    });
    div().flex().flex_wrap().gap(theme.spacing_xs).children(chips)
}

/// The part of the focused `post`; `None` on a locked post or without the data controls.
pub fn render_properties_section(state: &AppState, post: &Post, source: Option<&DataSource>, fold: &PropertiesFold, theme: &ThemeTokens) -> Option<AnyElement> {
    let source = source.filter(|_| !post.is_locked())?;
    let count = properties_of(post).len();
    let open = fold.open.unwrap_or(count > 0);
    let section = div()
        .dev_id(dev_ids::PROPERTY_INSPECTOR)
        .mx(theme.panel_padding)
        .my(theme.spacing_xs)
        .px(theme.spacing_sm)
        .py(if open { theme.spacing_sm } else { theme.spacing_3xs })
        .rounded(theme.radius_md)
        .border(theme.border_width_hairline)
        .border_color(theme.border_subtle)
        .flex()
        .flex_col()
        .gap(theme.spacing_sm)
        .child(header(post, count, open, fold, &source.on_event, theme))
        .when(open, |section| section.child(chips(state, post, &source.on_event, theme)));
    Some(section.into_any_element())
}
