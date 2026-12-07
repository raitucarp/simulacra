//! The property block under a post's body: one chip per property, the first few of them and a
//! "+N" chip opening every property of the post. Nothing on a post without properties, nor on
//! a locked one (its properties would say what it is about).

use super::chip::{property_chip, ChipParts};
use super::{PropertyEvent, VISIBLE_CHIPS};
use crate::domain::post::properties::properties_of;
use crate::domain::Post;
use crate::theme::ThemeTokens;
use crate::ui::components::DevId;
use crate::ui::dev_ids;
use crate::ui::features::data::DataEvent;
use crate::ui::features::post::{PostCardHandlers, PostLookup};
use gpui_kit::*;

/// The "+N" chip, opening every property of the post.
fn more_chip(post: &Post, hidden: usize, handlers: &PostCardHandlers, theme: &ThemeTokens) -> Stateful<Div> {
    let hover = theme.hover_bg;
    let chip = div()
        .id(SharedString::from(format!("property-more-{}", post.id)))
        .px(theme.spacing_xs)
        .py(theme.spacing_3xs)
        .rounded(theme.radius_full)
        .border(theme.border_width_hairline)
        .border_color(theme.border_subtle)
        .text_size(theme.font_size_2xs)
        .text_color(theme.text_muted)
        .cursor_pointer()
        .hover(move |style| style.bg(hover))
        .child(format!("+{hidden}"));
    let Some(on_event) = handlers.data.as_ref().map(|data| data.on_event.clone()) else { return chip };
    let id = post.id.clone();
    chip.on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation()).on_click(move |_, window, cx| {
        cx.stop_propagation();
        on_event(DataEvent::Property(PropertyEvent::Manage(id.clone())), window, cx);
    })
}

/// The block of `post`, or `None` when it has no properties (or is locked).
pub fn render_property_block<L: PostLookup>(post: &Post, lookup: L, theme: &ThemeTokens, handlers: &PostCardHandlers) -> Option<AnyElement> {
    let shown = properties_of(post);
    if shown.is_empty() || post.is_locked() {
        return None;
    }
    let chips = shown.iter().take(VISIBLE_CHIPS).enumerate().map(|(at, shown)| {
        let target = lookup.find_post(shown.property.value.as_str());
        let parts = ChipParts { scope: format!("{}-{at}", post.id), property: &shown.property, annotation: shown.annotation, target, author: target.map(|target| lookup.author_of(target)), show_key: true };
        property_chip(parts, Some(handlers.on_open_post.clone()), theme)
    });
    let hidden = shown.len().saturating_sub(VISIBLE_CHIPS);
    let more = (hidden > 0).then(|| more_chip(post, hidden, handlers, theme));
    Some(div().dev_id(dev_ids::item(dev_ids::PROPERTY_BLOCK, post.id.as_str())).flex().flex_wrap().items_center().gap(theme.spacing_xs).children(chips).children(more).into_any_element())
}
