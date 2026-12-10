//! The Shelf: posts to pick from a collection, a search, a tag or a thread. Each post adds
//! with its + or drags onto the chain; a collection's posts drag in as one block.

use crate::ui::components::NamedButton;
use super::{send, ChainEvent, PublishAction, PublishEvent, ShelfRow, ShelfSource, ShelfView};
use crate::domain::PostId;
use crate::theme::ThemeTokens;
use crate::ui::components::chip::{choice_chip, chip_row};
use crate::ui::components::observed;
use crate::ui::components::segmented::{segment_pill, segmented_track, Segment};
use crate::ui::dev_ids;
use crate::ui::features::data::tr;
use crate::ui::icons::LucideIcon;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::input::Input;
use gpui_kit::base::Disableable;
use gpui_kit::component::Sizable;
use gpui_kit::*;
use rust_i18n::t;

/// A shelf post (or the shelf's whole pick) being dragged onto the chain.
#[derive(Clone)]
pub struct DraggedPost {
    /// `None`: every post of the pick, as one block.
    pub post: Option<PostId>,
    pub title: String,
    pub theme: ThemeTokens,
}

impl Render for DraggedPost {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let theme = &self.theme;
        div().max_w(theme.saved_chip_max_width).px(theme.spacing_sm).py(theme.spacing_xs).rounded(theme.radius_md).bg(theme.bg_elevated).border(theme.border_width_hairline).border_color(theme.accent_brand).text_size(theme.font_size_2xs).text_color(theme.text_primary).truncate().child(self.title.clone())
    }
}

fn source_icon(source: ShelfSource) -> LucideIcon {
    match source {
        ShelfSource::Collection => LucideIcon::Folder,
        ShelfSource::Search => LucideIcon::Search,
        ShelfSource::Tag => LucideIcon::Hash,
        ShelfSource::Thread => LucideIcon::MessagesSquare,
    }
}

fn sources(view: &ShelfView, on_event: &PublishAction, theme: &ThemeTokens) -> Div {
    let pills = ShelfSource::ALL.map(|source| {
        let label = tr(&format!("publish.shelf.{}", source.key()));
        let segment = Segment { id: dev_ids::item(dev_ids::PUBLISH_SHELF_SOURCE, source.key()), icon: source_icon(source), label: label.clone(), active: view.source == source, active_icon_color: theme.accent_brand };
        observed(segment_pill(segment, theme, send(on_event, PublishEvent::Source(source))).role(Role::Tab).aria_selected(view.source == source).aria_label(label))
    });
    segmented_track(theme).grid().grid_cols(2).children(pills)
}

fn choices(view: &ShelfView, on_event: &PublishAction, theme: &ThemeTokens) -> Div {
    if view.source == ShelfSource::Search {
        return div().w_full().child(Input::new(&view.query).small().cleanable(true));
    }
    let chips = view.choices.iter().map(|(key, label)| {
        let picked = view.picked.as_deref() == Some(key.as_str());
        choice_chip(SharedString::from(format!("publish-pick-{key}")), label, picked, theme, send(on_event, PublishEvent::Pick(key.clone())))
    });
    chip_row(theme).children(chips)
}

fn row(item: &ShelfRow, on_event: &PublishAction, theme: &ThemeTokens) -> impl IntoElement {
    let title = div().text_size(theme.font_size_sm).text_color(if item.added { theme.text_muted } else { theme.text_primary }).truncate().child(item.title.clone());
    let meta = div().text_size(theme.font_size_2xs).text_color(theme.text_muted).truncate().child(item.meta.clone());
    let add = send(on_event, PublishEvent::Chain(ChainEvent::Add(item.id.clone())));
    let icon = if item.added { LucideIcon::Check } else { LucideIcon::Plus };
    let button = Button::new(SharedString::from(format!("publish-shelf-add-{}", item.id))).ghost().small().icon(icon.icon()).disabled(item.added).named(t!("publish.shelf.add").to_string()).on_click(move |_, window, cx| add(window, cx));
    let words = div().flex_1().min_w_0().flex().flex_col().child(title).child(meta);
    let body = div().id(dev_ids::item(dev_ids::PUBLISH_SHELF_ROW, item.id.as_str())).w_full().px(theme.spacing_sm).py(theme.spacing_xs).rounded(theme.radius_sm).hover(|s| s.bg(theme.hover_bg)).flex().items_center().gap(theme.inline_gap).child(LucideIcon::GripVertical.icon().size(theme.icon_size_sm).text_color(theme.text_muted)).child(words).child(button);
    let dragged = DraggedPost { post: Some(item.id.clone()), title: item.title.clone(), theme: theme.clone() };
    observed(body.on_drag(dragged, |dragged, _, _, cx| cx.new(|_| dragged.clone())))
}

fn add_all(view: &ShelfView, on_event: &PublishAction, theme: &ThemeTokens) -> Option<impl IntoElement> {
    let block = view.source == ShelfSource::Collection && view.picked.is_some() && view.rows.iter().any(|row| !row.added);
    block.then(|| {
        let add = send(on_event, PublishEvent::Chain(ChainEvent::AddAll));
        let button = Button::new(dev_ids::PUBLISH_SHELF_ALL).outline().small().w_full().icon(LucideIcon::Layers.icon()).label(t!("publish.shelf.add_all").to_string()).on_click(move |_, window, cx| add(window, cx));
        let dragged = DraggedPost { post: None, title: t!("publish.shelf.add_all").to_string(), theme: theme.clone() };
        div().id("publish-shelf-block").w_full().child(button).on_drag(dragged, |dragged, _, _, cx| cx.new(|_| dragged.clone()))
    })
}

/// The Shelf pane.
pub(super) fn render_shelf(view: &ShelfView, on_event: &PublishAction, theme: &ThemeTokens) -> impl IntoElement {
    let rows = view.rows.iter().map(|item| row(item, on_event, theme));
    let empty = view.rows.is_empty().then(|| div().py(theme.spacing_md).text_size(theme.font_size_xs).text_color(theme.text_muted).child(tr(&format!("publish.shelf.empty.{}", view.source.key()))));
    let list = div().id("publish-shelf-list").flex_1().min_h_0().overflow_y_scroll().flex().flex_col().gap(theme.spacing_3xs).children(rows).children(empty);
    let head = div().text_size(theme.font_size_xs).font_weight(FontWeight::SEMIBOLD).text_color(theme.text_secondary).child(t!("publish.shelf.title").to_string());
    observed(div().id(dev_ids::PUBLISH_SHELF).size_full().p(theme.spacing_sm).flex().flex_col().gap(theme.spacing_sm).child(head).child(sources(view, on_event, theme)).child(choices(view, on_event, theme)).children(add_all(view, on_event, theme)).child(list)) // the developer API crops to it
}
