//! The shelf beside the board: posts to drag onto it (or add with "+"), from four tabs —
//! recent posts, a search, a collection, and the thread open in the inspector. Posts already
//! on the canvas are marked.

use super::events::ShelfRow;
use super::panel::{CanvasPanel, ShelfTab};
use crate::theme::ThemeTokens;
use crate::ui::components::segmented::{segment_pill, segmented_track, Segment};
use crate::ui::components::DevId;
use crate::ui::dev_ids;
use crate::ui::features::data::tr;
use crate::ui::icons::LucideIcon;
use gpui_kit::component::input::Input;
use gpui_kit::component::{Icon, Sizable};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

/// Most rows a tab lists.
const MAX_ROWS: usize = 60;

const TABS: [(ShelfTab, &str, LucideIcon); 4] = [
    (ShelfTab::Recent, "recent", LucideIcon::Clock),
    (ShelfTab::Search, "search", LucideIcon::Search),
    (ShelfTab::Collections, "collections", LucideIcon::Bookmark),
    (ShelfTab::Thread, "thread", LucideIcon::MessageSquare),
];

/// A post being dragged from the shelf.
#[derive(Clone)]
pub(super) struct DraggedPost {
    pub post: crate::domain::PostId,
    pub text: SharedString,
    pub look: GhostLook,
}

/// The colours and sizes of the dragged ghost.
#[derive(Clone, Copy)]
pub(super) struct GhostLook {
    pub bg: Rgba,
    pub edge: Rgba,
    pub ink: Rgba,
    pub pad: Pixels,
    pub hairline: Pixels,
    pub width: Pixels,
}

impl Render for DraggedPost {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let look = self.look;
        div().p(look.pad).rounded(look.pad).bg(look.bg).border(look.hairline).border_color(look.edge).text_color(look.ink).max_w(look.width).truncate().child(self.text.clone())
    }
}

impl CanvasPanel {
    fn shelf_rows(&self, cx: &App) -> Vec<ShelfRow> {
        let shelf = &self.data.shelf;
        let rows: Vec<ShelfRow> = match self.shelf_tab {
            ShelfTab::Recent => shelf.recent.clone(),
            ShelfTab::Thread => shelf.thread.clone(),
            ShelfTab::Collections => shelf.collections.get(self.collection).map(|(_, rows)| rows.clone()).unwrap_or_default(),
            ShelfTab::Search => {
                let query = self.search.read(cx).value().trim().to_lowercase();
                let hits = shelf.everything.iter().filter(|row| !query.is_empty() && row.text.to_lowercase().contains(&query));
                hits.take(MAX_ROWS).cloned().collect()
            }
        };
        rows.into_iter().take(MAX_ROWS).collect()
    }

    fn shelf_row(&self, row: ShelfRow, cx: &mut Context<Self>) -> Stateful<Div> {
        let theme = &self.theme;
        let placed = self.spec().is_some_and(|spec| spec.holds(&row.post));
        let look = GhostLook { bg: theme.bg_card, edge: theme.accent_brand, ink: theme.text_primary, pad: theme.spacing_sm, hairline: theme.border_width_hairline, width: theme.canvas_shelf_width };
        let dragged = DraggedPost { post: row.post.clone(), text: row.text.clone(), look };
        let post = row.post.clone();
        let add = div().dev_id(dev_ids::item(dev_ids::CANVAS_SHELF_ADD, row.post.as_str())).flex_none().text_color(theme.text_muted).when(!placed, |d| d.cursor_pointer().hover(|d| d.text_color(theme.accent_brand_text))).child(Icon::new(if placed { LucideIcon::Check } else { LucideIcon::Plus }).size(theme.icon_size_sm)).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
            if !this.spec().is_some_and(|spec| spec.holds(&post)) {
                this.place_at(post.clone(), this.centre_point(), cx);
            }
        }));
        let words = div().flex_1().min_w_0().flex().flex_col().child(div().text_size(theme.font_size_sm).text_color(theme.text_primary).line_clamp(2).child(row.text.clone())).child(div().text_size(theme.font_size_micro).text_color(theme.text_muted).truncate().child(row.author.clone()));
        div()
            .id(dev_ids::item(dev_ids::CANVAS_SHELF_ROW, row.post.as_str()))
            .flex()
            .items_start()
            .gap(theme.inline_gap)
            .p(theme.spacing_xs)
            .rounded(theme.radius_md)
            .cursor_grab()
            .hover(|d| d.bg(theme.bg_app))
            .when(placed, |d| d.opacity(theme.vault_muted_opacity))
            .on_drag(dragged, |drag, _, _, cx| cx.new(|_| drag.clone()))
            .child(words)
            .child(add)
    }

    fn shelf_tabs(&self, cx: &mut Context<Self>) -> Div {
        let theme = &self.theme;
        let pills = TABS.map(|(tab, key, icon)| {
            let segment = Segment { id: dev_ids::item(dev_ids::CANVAS_SHELF_TAB, key), icon, label: tr(&format!("canvas.shelf.tab.{key}")), active: self.shelf_tab == tab, active_icon_color: theme.accent_brand };
            let panel = cx.entity().downgrade();
            segment_pill(segment, theme, move |_, cx| {
                let _ = panel.update(cx, |this, cx| {
                    this.shelf_tab = tab;
                    cx.notify();
                });
            })
        });
        segmented_track(theme).children(pills)
    }

    fn collection_chips(&self, cx: &mut Context<Self>) -> Div {
        let theme = &self.theme;
        let chips = self.data.shelf.collections.iter().enumerate().map(|(index, (name, _))| {
            let active = index == self.collection;
            div().dev_id(dev_ids::item(dev_ids::CANVAS_SHELF_TAB, &format!("collection-{index}"))).px(theme.spacing_sm).rounded(theme.radius_full).border(theme.border_width_hairline).border_color(if active { theme.accent_brand } else { theme.border }).text_size(theme.font_size_xs).cursor_pointer().child(name.clone()).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                this.collection = index;
                cx.notify();
            }))
        });
        div().flex().flex_wrap().gap(theme.spacing_xs).children(chips)
    }

    /// The shelf, while it is open.
    pub(super) fn render_shelf(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let theme = self.theme.clone();
        if !self.aids.shelf {
            return None;
        }
        let rows: Vec<_> = self.shelf_rows(cx).into_iter().map(|row| self.shelf_row(row, cx)).collect();
        let empty = rows.is_empty().then(|| div().p(theme.spacing_sm).text_size(theme.font_size_sm).text_color(theme.text_muted).child(tr(&format!("canvas.shelf.empty.{}", self.tab_key()))));
        let head = div().flex().flex_col().gap(theme.stack_gap).child(self.shelf_tabs(cx)).when(self.shelf_tab == ShelfTab::Search, |d| d.child(Input::new(&self.search).small())).when(self.shelf_tab == ShelfTab::Collections, |d| d.child(self.collection_chips(cx)));
        let list = div().id("canvas-shelf-list").flex_1().min_h_0().overflow_y_scroll().flex().flex_col().gap(theme.spacing_2xs).children(rows).children(empty);
        Some(shelf_frame(&theme).child(head).child(list).into_any_element())
    }

    fn tab_key(&self) -> &'static str {
        TABS.iter().find(|(tab, _, _)| *tab == self.shelf_tab).map_or("recent", |(_, key, _)| key)
    }
}

fn shelf_frame(theme: &ThemeTokens) -> gpui_kit::base::ObservedElement<Stateful<Div>> {
    div().dev_id(dev_ids::CANVAS_SHELF).flex_none().w(theme.canvas_shelf_width).h_full().p(theme.spacing_sm).flex().flex_col().gap(theme.stack_gap).bg(theme.bg_card).border_r(theme.border_width_hairline).border_color(theme.border)
}
