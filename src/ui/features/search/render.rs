//! The Search page: title, field, filter chips, the meaning note, then the results (or the
//! prompt, or why nothing was found). Arrow keys and Enter are caught before the field. The
//! result rows are children of the scrolled page itself, so the selected one is scrolled into
//! view as the arrows move (P15).

use crate::ui::components::DevId;
use crate::ui::dev_ids;
use super::chips::{active_chips, QUICK_FILTERS};
use super::rows::result_row;
use super::saved_row::saved_row;
use super::{SearchAction, SearchEvent, SearchView};
use crate::theme::ThemeTokens;
use crate::ui::components::chip::{choice_chip, chip_row};
use crate::ui::components::{art_state, hero_band, ArtAction, ArtState};
use crate::ui::icons::LucideIcon;
use crate::ui::illustration::{EmptyKey, GuideKey, Illustration};
use gpui_kit::component::input::Input;
use gpui_kit::*;
use crate::ui::features::data::tr;
use crate::ui::features::guides::{coach_mark, CoachMark};
use rust_i18n::t;

const ROOT_ID: &str = dev_ids::SEARCH;
const ACTIVE_ID: &str = "search-filter";
const QUICK_ID: &str = "search-quick";
const VERSIONS_ID: &str = "search-versions";
/// The mark a removable chip ends with.
const REMOVE_MARK: &str = "×";

/// The table view's events as the page's (post properties).
fn table_action(on_event: &SearchAction) -> crate::ui::features::properties::table::TableAction {
    let on_event = on_event.clone();
    std::rc::Rc::new(move |event, window, cx| on_event(SearchEvent::Table(event), window, cx))
}

/// The event a navigation key asks for, if it is one.
fn key_event(key: &str) -> Option<SearchEvent> {
    match key {
        "down" => Some(SearchEvent::Step(true)),
        "up" => Some(SearchEvent::Step(false)),
        "enter" => Some(SearchEvent::Confirm),
        _ => None,
    }
}

fn chip(id: String, label: &str, selected: bool, event: SearchEvent, on_event: &SearchAction, theme: &ThemeTokens) -> Stateful<Div> {
    let on_event = on_event.clone();
    choice_chip(SharedString::from(id), label, selected, theme, move |window, cx| on_event(event.clone(), window, cx))
}

fn chips(view: &SearchView<'_>, theme: &ThemeTokens) -> Div {
    let active = active_chips(view.query).into_iter().enumerate().map(|(n, chip_of)| {
        let label = format!("{} {REMOVE_MARK}", chip_of.label);
        chip(format!("{ACTIVE_ID}-{n}"), &label, true, SearchEvent::RemoveFilter(chip_of.filter, chip_of.negated), &view.on_event, theme)
    });
    let quick = QUICK_FILTERS.iter().filter(|filter| !view.query.filters.contains(filter)).enumerate().map(|(n, filter)| {
        chip(format!("{QUICK_ID}-{n}"), &filter.to_text(), false, SearchEvent::ToggleFilter(filter.clone()), &view.on_event, theme)
    });
    let label = div().flex_none().text_size(theme.font_size_xs).text_color(theme.text_muted).child(t!("search.page.filters").to_string());
    let versions = chip(VERSIONS_ID.to_string(), &t!("search.page.include_versions"), view.include_versions, SearchEvent::ToggleVersions, &view.on_event, theme); // Q6
    let on_table = table_action(&view.on_event);
    let table = crate::ui::features::properties::table::table_toggle(view.table.is_some(), &on_table, theme); // post properties
    div().flex().items_center().flex_wrap().gap(theme.control_gap).child(label).child(chip_row(theme).children(active).children(quick).child(versions).child(table)).children(coach_mark(CoachMark::SearchFilters, theme))
}

fn header(view: &SearchView<'_>, theme: &ThemeTokens) -> Div {
    let title = div().text_size(theme.font_size_xl).font_weight(FontWeight::SEMIBOLD).text_color(theme.text_primary).child(t!("search.page.title").to_string());
    let count = (!view.query.is_empty()).then(|| div().text_size(theme.font_size_sm).text_color(theme.text_muted).child(crate::i18n::t_count("search.page.count", view.rows.len())));
    hero_band(theme).flex().items_baseline().gap(theme.control_gap).child(title).children(count)
}

fn field(view: &SearchView<'_>, theme: &ThemeTokens) -> Div {
    div().w_full().rounded(theme.radius_md).border(theme.border_width_hairline).border_color(theme.border).bg(theme.bg_card).p(theme.spacing_xs).child(Input::new(view.input).cleanable(true))
}

/// P18: a search that found nothing offers "Remove filters" (while any is set) and "Clear search".
fn no_match_actions(state: ArtState, view: &SearchView<'_>) -> ArtState {
    if view.query.is_empty() || !view.rows.is_empty() {
        return state;
    }
    let send = |id, icon, key: &str, all: bool| {
        let on_event = view.on_event.clone();
        ArtAction::new(id, icon, t!(key), move |window, cx| on_event(SearchEvent::Clear(all), window, cx))
    };
    let filtered = !view.query.filters.is_empty() || !view.query.excluded_filters.is_empty();
    let clear = send(dev_ids::SEARCH_EMPTY_CLEAR, LucideIcon::X, "empty.search.clear", true);
    match filtered {
        true => state.action(send(dev_ids::SEARCH_EMPTY_FILTERS, LucideIcon::Filter, "empty.search.remove_filters", false)).secondary(clear),
        false => state.action(clear),
    }
}

/// The results below the top block: each row, or one block (the table, the prompt, why
/// nothing was found).
fn results(view: &SearchView<'_>, theme: &ThemeTokens) -> Vec<AnyElement> {
    let (title, hint) = match (view.query.is_empty(), view.rows.is_empty()) {
        (true, _) => ("search.page.prompt_title", "search.page.prompt_hint"),
        (false, true) => ("search.page.empty_title", "search.page.empty_hint"),
        (false, false) if view.table.is_some() => return vec![div().children(view.table.map(|table| crate::ui::features::properties::table::render_property_table(table, &table_action(&view.on_event), theme))).into_any_element()],
        (false, false) => return view.rows.iter().enumerate().map(|(n, row)| result_row(n, row, view.selected == Some(n), &view.on_event, theme).into_any_element()).collect(),
    };
    let art = if view.query.is_empty() { Illustration::scene(GuideKey::Search).width(theme.art_compact_width) } else { Illustration::empty(EmptyKey::NoResults).width(theme.art_empty_width) };
    let state = no_match_actions(ArtState::titled(art, tr(title), tr(hint)), view);
    vec![div().py(theme.section_gap).flex().justify_center().child(art_state(state, theme).child(crate::ui::features::docs::learn_more(crate::docs::LearnTopic::Search, theme))).into_any_element()]
}

/// The page.
pub fn render_search_page(view: SearchView<'_>, theme: &ThemeTokens) -> AnyElement {
    let note = view.note.map(|note| div().text_size(theme.font_size_xs).text_color(theme.text_muted).child(note.to_string()));
    let top = div().w_full().max_w(theme.search_page_max_width).pb(theme.section_gap).flex().flex_col().gap(theme.section_gap).child(header(&view, theme)).child(field(&view, theme)).child(chips(&view, theme)).children(saved_row(&view, theme)).children(note);
    let results = results(&view, theme).into_iter().map(|block| div().w_full().max_w(theme.search_page_max_width).child(block));
    let on_event = view.on_event.clone();
    div()
        .dev_id(ROOT_ID)
        .size_full()
        .overflow_y_scroll()
        .track_scroll(view.scroll)
        .bg(theme.bg_app)
        .flex()
        .flex_col()
        .items_center()
        .px(theme.panel_padding)
        .py(theme.panel_padding)
        .capture_key_down(move |event: &KeyDownEvent, window, cx| {
            if event.keystroke.modifiers.modified() {
                return;
            }
            if let Some(wanted) = key_event(event.keystroke.key.as_str()) {
                window.prevent_default();
                cx.stop_propagation();
                on_event(wanted, window, cx);
            }
        })
        .child(top)
        .children(results)
        .into_any_element()
}

#[cfg(test)]
pub(super) fn key_event_for_tests(key: &str) -> Option<SearchEvent> {
    key_event(key)
}
