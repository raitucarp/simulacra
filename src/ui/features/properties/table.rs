//! The table view of a set of posts: a row per post, a column per property key with the posts
//! it points at as small chips. The keys used are chips that show or hide their column; a
//! column's header sorts by it (ascending, descending, off) and its funnel keeps only the rows
//! with that property. Without any property in the set, its picture says so.

use super::keys::{key_icon, key_label, kind_icon, target_title};
use crate::domain::post::properties::table::{build_table, TableColumn, TableSpec};
use crate::domain::views::rapid_log::one_line;
use crate::domain::{Post, PostId};
use crate::state::AppState;
use crate::theme::ThemeTokens;
use crate::ui::components::chip::choice_chip;
use crate::ui::components::{art_state, ArtState, DevId};
use crate::ui::dev_ids;
use crate::ui::features::data::sheet::hint;
use crate::ui::features::data::tr;
use crate::ui::icons::LucideIcon;
use crate::ui::illustration::{EmptyKey, Illustration};
use gpui_kit::component::Icon;
use gpui_kit::*;
use std::rc::Rc;

/// What the table asks of its page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TableEvent {
    /// Switches between the list and the table.
    Toggle,
    /// Shows or hides the column of a key.
    Column(String),
    /// Sorts by a column: ascending, descending, then not at all.
    Sort(String),
    /// Keeps only the rows with a column's property, or every row again.
    Filter(String),
    Open(PostId),
}

pub type TableAction = Rc<dyn Fn(TableEvent, &mut Window, &mut App) + 'static>;

/// A post in a cell.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TableCell {
    pub id: PostId,
    pub title: String,
    pub icon: LucideIcon,
}

/// A row: the post, then one cell per column.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TableLine {
    pub post: PostId,
    pub title: String,
    pub cells: Vec<Vec<TableCell>>,
}

/// The table as the page shows it.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TableView {
    pub spec: TableSpec,
    pub available: Vec<TableColumn>,
    pub columns: Vec<String>,
    pub lines: Vec<TableLine>,
}

/// The table of posts `ids` (in their order) as `spec` asks; locked posts stay out.
pub fn table_view(state: &AppState, ids: &[PostId], spec: &TableSpec) -> TableView {
    let posts: Vec<&Post> = ids.iter().filter_map(|id| state.get_post(id)).filter(|post| !post.is_locked()).collect();
    let title = |id: &PostId| target_title(state.get_post(id));
    let table = build_table(&posts, spec, title);
    let cell = |id: &PostId| TableCell { id: id.clone(), title: title(id), icon: state.get_post(id).filter(|post| !post.is_locked()).map_or(LucideIcon::MessageSquare, kind_icon) };
    let lines = table.rows.iter().map(|row| TableLine { post: row.post.clone(), title: state.get_post(&row.post).map(one_line).unwrap_or_default(), cells: row.cells.iter().map(|targets| targets.iter().map(cell).collect()).collect() }).collect();
    TableView { spec: spec.clone(), available: table.available, columns: table.columns, lines }
}

fn send(on_event: &TableAction, event: TableEvent) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
    let on_event = on_event.clone();
    move |_, window, cx| on_event(event.clone(), window, cx)
}

/// The list/table switch of a page.
pub fn table_toggle(on: bool, on_event: &TableAction, theme: &ThemeTokens) -> AnyElement {
    let on_event = on_event.clone();
    let chip = choice_chip(SharedString::from("property-table-toggle"), &tr("properties.table.toggle"), on, theme, move |window, cx| on_event(TableEvent::Toggle, window, cx));
    div().dev_id(dev_ids::PROPERTY_TABLE_TOGGLE).child(chip).into_any_element()
}

fn picker(view: &TableView, on_event: &TableAction, theme: &ThemeTokens) -> Div {
    let chips = view.available.iter().map(|column| {
        let on_event = on_event.clone();
        let (key, label) = (column.key.clone(), format!("{} · {}", key_label(&column.key), column.uses));
        choice_chip(SharedString::from(format!("property-column-{}", key.replace(' ', "_"))), &label, view.columns.contains(&key), theme, move |window, cx| on_event(TableEvent::Column(key.clone()), window, cx))
    });
    div().flex().flex_wrap().items_center().gap(theme.spacing_xs).child(div().text_size(theme.font_size_xs).text_color(theme.text_muted).child(tr("properties.table.columns"))).children(chips)
}

fn header_cell(view: &TableView, key: &str, on_event: &TableAction, theme: &ThemeTokens) -> Div {
    let sort = view.spec.sort.as_ref().filter(|sort| sort.key == key).map(|sort| if sort.descending { LucideIcon::ArrowDown } else { LucideIcon::ArrowUp });
    let filtered = view.spec.filter.as_ref().is_some_and(|filter| filter.key == key);
    let id = key.replace(' ', "_");
    let label = div().id(SharedString::from(format!("property-sort-{id}"))).flex_1().min_w_0().flex().items_center().gap(theme.spacing_3xs).cursor_pointer().on_click(send(on_event, TableEvent::Sort(key.to_string()))).child(Icon::new(key_icon(key)).size(theme.icon_size_xs).text_color(theme.accent_brand_text)).child(div().truncate().child(key_label(key))).child(Icon::new(sort.unwrap_or(LucideIcon::ArrowUpDown)).size(theme.icon_size_xs).text_color(if sort.is_some() { theme.accent_brand_text } else { theme.text_muted }));
    let funnel = div().id(SharedString::from(format!("property-filter-{id}"))).cursor_pointer().on_click(send(on_event, TableEvent::Filter(key.to_string()))).child(Icon::new(LucideIcon::Filter).size(theme.icon_size_xs).text_color(if filtered { theme.accent_brand_text } else { theme.text_muted }));
    div().w(theme.saved_chip_max_width).flex_none().flex().items_center().gap(theme.spacing_3xs).child(label).child(funnel)
}

fn target(cell: &TableCell, at: String, on_event: &TableAction, theme: &ThemeTokens) -> Stateful<Div> {
    let hover = theme.hover_bg;
    div().id(SharedString::from(at)).flex().items_center().gap(theme.spacing_3xs).px(theme.spacing_xs).rounded(theme.radius_full).border(theme.border_width_hairline).border_color(theme.border_subtle).cursor_pointer().hover(move |chip| chip.bg(hover)).on_click(send(on_event, TableEvent::Open(cell.id.clone()))).child(Icon::new(cell.icon).size(theme.icon_size_xs).text_color(theme.text_muted)).child(div().min_w_0().truncate().child(cell.title.clone()))
}

fn line(at: usize, line: &TableLine, on_event: &TableAction, theme: &ThemeTokens) -> Div {
    let title = div().id(SharedString::from(format!("property-row-{at}"))).flex_1().min_w_0().truncate().cursor_pointer().text_color(theme.text_primary).on_click(send(on_event, TableEvent::Open(line.post.clone()))).child(line.title.clone());
    let cells = line.cells.iter().enumerate().map(|(column, targets)| div().w(theme.saved_chip_max_width).flex_none().flex().flex_wrap().gap(theme.spacing_3xs).children(targets.iter().enumerate().map(|(n, cell)| target(cell, format!("property-cell-{at}-{column}-{n}"), on_event, theme))));
    let row = div().flex().items_start().gap(theme.spacing_sm).px(theme.spacing_sm).py(theme.spacing_xs).border_t(theme.border_width_hairline).border_color(theme.border_subtle).text_size(theme.font_size_xs);
    row.child(title).children(cells)
}

/// The table, or its picture when the posts have no properties.
pub fn render_property_table(view: &TableView, on_event: &TableAction, theme: &ThemeTokens) -> AnyElement {
    let root = div().flex().flex_col().gap(theme.spacing_sm);
    if view.available.is_empty() {
        let art = Illustration::empty(EmptyKey::NoPropertyTable).width(theme.art_empty_width);
        return root.py(theme.section_gap).items_center().child(art_state(ArtState::titled(art, tr("properties.table.empty_title"), tr("properties.table.empty_hint")), theme)).dev_id(dev_ids::PROPERTY_TABLE).into_any_element();
    }
    let header = div().flex().items_center().gap(theme.spacing_sm).px(theme.spacing_sm).py(theme.spacing_xs).text_size(theme.font_size_xs).font_weight(FontWeight::SEMIBOLD).text_color(theme.text_secondary).child(div().flex_1().child(tr("properties.table.post"))).children(view.columns.iter().map(|key| header_cell(view, key, on_event, theme)));
    let lines = view.lines.iter().enumerate().map(|(at, item)| line(at, item, on_event, theme));
    let none = view.lines.is_empty().then(|| hint(tr("properties.table.no_rows"), theme));
    let table = div().rounded(theme.radius_md).border(theme.border_width_hairline).border_color(theme.border_subtle).bg(theme.bg_card).overflow_hidden().flex().flex_col().child(header).children(lines);
    root.child(picker(view, on_event, theme)).child(table).children(none).dev_id(dev_ids::PROPERTY_TABLE).into_any_element()
}
