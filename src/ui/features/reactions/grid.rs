//! The picker's clickable parts: emoji cells in a scrolling grid, the tab strip (one emoji
//! per group) and the skin-tone swatches. P15: the arrow keys move the keyboard between the
//! cells (scrolling the one it lands on into view); Enter or Space picks.

use super::picker::tab_label;
use super::{send, PickerTab, PickerView, ReactionAction, ReactionEvent};
use crate::ui::keymap::{Dir, Reach, ReachKey, EMOJI_GRID_KEY_CONTEXT};
use gpui_kit::prelude::FluentBuilder;
use crate::domain::emoji::{group_emoji, SkinTone};
use crate::domain::PostId;
use crate::theme::ThemeTokens;
use crate::ui::components::KeyboardStop;
use crate::ui::icons::LucideIcon;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::scroll::ScrollableElement;
use std::rc::Rc;
use gpui_kit::component::{Icon, Selectable, Sizable};
use gpui_kit::*;
use rust_i18n::t;

const GRID_ID: &str = "emoji-picker-grid";
const CELL_ID: &str = "emoji-picker-cell";
const TAB_ID: &str = "emoji-picker-tab";
const TONE_ID: &str = "emoji-picker-tone";
/// The emoji each skin-tone swatch shows, in the tone.
const TONE_SAMPLE: &str = "\u{270B}";

/// One emoji cell: picking it reacts with it and closes the picker.
fn cell(index: usize, post: &PostId, glyph: &str, focus: Option<&FocusHandle>, on_event: &ReactionAction, theme: &ThemeTokens) -> Stateful<Div> {
    let pick = send(on_event, ReactionEvent::Pick(post.clone(), glyph.to_string()));
    let hover = theme.hover_bg;
    div()
        .id(SharedString::from(format!("{CELL_ID}-{index}")))
        .size(theme.emoji_cell_size)
        .flex()
        .items_center()
        .justify_center()
        .rounded(theme.radius_sm)
        .cursor_pointer()
        .text_size(theme.font_size_lg)
        .hover(move |style| style.bg(hover))
        .pressable(theme, glyph.to_string(), std::rc::Rc::new(pick))
        .when_some(focus, |cell, focus| cell.track_focus(focus))
        .child(glyph.to_string())
}

/// The cell `dir` of cell `at` in a grid of `count` cells, `columns` to a row (`None` past an edge).
pub(crate) fn grid_step(at: usize, count: usize, columns: usize, dir: Dir) -> Option<usize> {
    let columns = columns.max(1);
    let to = match dir {
        Dir::Left if !at.is_multiple_of(columns) => at - 1,
        Dir::Right if !(at + 1).is_multiple_of(columns) => at + 1,
        Dir::Up => at.checked_sub(columns)?,
        Dir::Down => at + columns,
        _ => return None,
    };
    (to < count).then_some(to)
}

/// How many cells the painted grid has on its first row.
fn grid_columns(scroll: &ScrollHandle, count: usize) -> usize {
    let top = |index: usize| scroll.bounds_for_item(index).map(|bounds| bounds.top());
    (1..count).take_while(|&index| top(index).is_some() && top(index) == top(0)).count() + 1
}

/// Moves the keyboard from the focused cell towards `dir` and scrolls it into view.
fn step_emoji(cells: &[FocusHandle], scroll: &ScrollHandle, count: usize, dir: Dir, window: &mut Window, cx: &mut App) {
    let shown = &cells[..count.min(cells.len())];
    let Some(at) = shown.iter().position(|cell| cell.is_focused(window)) else { return cx.propagate() };
    if let Some(to) = grid_step(at, shown.len(), grid_columns(scroll, shown.len()), dir) {
        window.focus(&shown[to], cx);
        scroll.scroll_to_item(to);
    }
}

/// The scrolling grid of `shown` emoji (the cells are its direct children, so it can scroll
/// one into view).
pub(super) fn emoji_grid(post: &PostId, shown: &[String], picker: &PickerView, on_event: &ReactionAction, theme: &ThemeTokens) -> AnyElement {
    let cells = shown.iter().enumerate().map(|(index, glyph)| cell(index, post, glyph, picker.cells.get(index), on_event, theme));
    let (handles, scroll, count) = (Rc::clone(&picker.cells), picker.scroll.clone(), shown.len());
    div()
        .id(GRID_ID)
        .h(theme.emoji_picker_grid_height)
        .overflow_y_scroll()
        .track_scroll(&picker.scroll)
        .vertical_scrollbar(&picker.scroll)
        .flex()
        .flex_wrap()
        .content_start()
        .key_context(EMOJI_GRID_KEY_CONTEXT)
        .on_action(move |action: &Reach, window, cx| match action.0 {
            ReachKey::Emoji(dir) => step_emoji(&handles, &scroll, count, dir, window, cx),
            _ => cx.propagate(),
        })
        .children(cells)
        .into_any_element()
}

/// The tab strip: a clock for the recent emoji, then each group's first emoji.
pub(super) fn tab_row(open: PickerTab, on_event: &ReactionAction, theme: &ThemeTokens) -> Div {
    let tabs = PickerTab::all().enumerate().map(|(index, tab)| {
        let select = send(on_event, ReactionEvent::SelectTab(tab));
        let button = Button::new(SharedString::from(format!("{TAB_ID}-{index}"))).ghost().xsmall().selected(tab == open).tooltip(tab_label(tab));
        let button = match tab {
            PickerTab::Recent => button.icon(Icon::new(LucideIcon::Clock)),
            PickerTab::Group(group) => button.label(group_emoji(group).first().map_or("", |emoji| emoji.glyph)),
        };
        button.on_click(move |_, window, cx| select(window, cx))
    });
    div().flex().flex_wrap().items_center().gap(theme.spacing_2xs).children(tabs)
}

/// Locale key of a tone's name (`None` is the default yellow).
fn tone_key(tone: Option<SkinTone>) -> &'static str {
    match tone {
        None => "reactions.picker.tone.default",
        Some(SkinTone::Light) => "reactions.picker.tone.light",
        Some(SkinTone::MediumLight) => "reactions.picker.tone.medium_light",
        Some(SkinTone::Medium) => "reactions.picker.tone.medium",
        Some(SkinTone::MediumDark) => "reactions.picker.tone.medium_dark",
        Some(SkinTone::Dark) => "reactions.picker.tone.dark",
    }
}

/// The skin-tone swatches, the chosen one selected.
pub(super) fn tone_row(chosen: Option<SkinTone>, on_event: &ReactionAction, theme: &ThemeTokens) -> Div {
    let sample = crate::domain::emoji::find_emoji(TONE_SAMPLE);
    let tones = std::iter::once(None).chain(SkinTone::ALL.into_iter().map(Some));
    let swatches = tones.enumerate().map(|(index, tone)| {
        let pick = send(on_event, ReactionEvent::SetTone(tone));
        let glyph = sample.map_or(TONE_SAMPLE, |emoji| emoji.in_tone(tone));
        Button::new(SharedString::from(format!("{TONE_ID}-{index}")))
            .ghost()
            .xsmall()
            .selected(tone == chosen)
            .label(glyph)
            .tooltip(t!(tone_key(tone)).to_string())
            .on_click(move |_, window, cx| pick(window, cx))
    });
    let label = div().flex_none().text_size(theme.font_size_2xs).text_color(theme.text_muted).child(t!("reactions.picker.skin_tone").to_string());
    div().flex().items_center().gap(theme.spacing_2xs).child(label).children(swatches)
}

#[cfg(test)]
pub(super) fn tone_keys() -> Vec<&'static str> {
    std::iter::once(None).chain(SkinTone::ALL.into_iter().map(Some)).map(tone_key).collect()
}
