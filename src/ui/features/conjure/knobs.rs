//! "How surprising" and "how detailed" side by side, the panel's size, and the posts the
//! agent reacts to as removable chips.

use super::labels::{section, tr, tr_with};
use super::model::{ConjureEvent, ConjureMode, ConjureSheet};
use super::sheet::{send, ConjureAction};
use crate::state::forge::conjure::{MAX_PANEL, MIN_PANEL};
use crate::theme::ThemeTokens;
use crate::ui::features::forge::widgets::NumberSlider;
use crate::ui::icons::LucideIcon;
use gpui_kit::component::Icon;
use gpui_kit::*;

const SURPRISE_ID: &str = "conjure-surprise";
const DETAIL_ID: &str = "conjure-detail";
const SIZE_ID: &str = "conjure-panel-size";
const INSPIRATION_ID: &str = "conjure-inspiration";
const KNOB_RANGE: (u16, u16, u16) = (0, 100, 5);
/// Below this a knob reads "low", above [`HIGH`] "high".
const LOW: u16 = 34;
const HIGH: u16 = 66;
/// Characters of a post shown on its chip.
const CHIP_CHARS: usize = 36;

fn level(value: u16) -> String {
    tr(match value {
        v if v < LOW => "knob.low",
        v if v > HIGH => "knob.high",
        _ => "knob.mid",
    })
}

fn knob(id: &'static str, label: String, value: u8, theme: &ThemeTokens, on_event: &ConjureAction, event: fn(u8) -> ConjureEvent) -> Div {
    let on_event = on_event.clone();
    let slider = NumberSlider::new(id, label, u16::from(value), KNOB_RANGE, theme, move |v, window, cx| on_event(event(v as u8), window, cx)).format(level);
    div().flex_1().min_w_0().child(slider)
}

/// The sliders: the panel's size first in panel mode, then the two knobs in one row.
pub(super) fn render_knobs(sheet: &ConjureSheet, on_event: &ConjureAction, theme: &ThemeTokens) -> Div {
    let row = div()
        .flex()
        .gap(theme.inline_gap)
        .child(knob(SURPRISE_ID, tr("knob.surprise"), sheet.surprise, theme, on_event, ConjureEvent::SetSurprise))
        .child(knob(DETAIL_ID, tr("knob.detail"), sheet.detail, theme, on_event, ConjureEvent::SetDetail));
    let size = (sheet.mode == ConjureMode::Panel).then(|| {
        let on_event = on_event.clone();
        let range = (u16::from(MIN_PANEL), u16::from(MAX_PANEL), 1);
        NumberSlider::new(SIZE_ID, tr("panel_size"), u16::from(sheet.panel_size), range, theme, move |v, window, cx| on_event(ConjureEvent::SetPanelSize(v as u8), window, cx))
    });
    div().flex().flex_col().gap(theme.stack_gap).children(size).child(row)
}

/// "Reacting to" and one chip per post, each with a remove button.
pub(super) fn render_inspiration(sheet: &ConjureSheet, on_event: &ConjureAction, theme: &ThemeTokens) -> Option<Div> {
    if sheet.inspiration.is_empty() {
        return None;
    }
    let chips = sheet.inspiration.iter().enumerate().map(|(index, post)| {
        let mut text: String = post.text.chars().take(CHIP_CHARS).collect();
        if post.text.chars().count() > CHIP_CHARS {
            text.push('…');
        }
        let remove = send(on_event, ConjureEvent::RemoveInspiration(index));
        div()
            .id(SharedString::from(format!("{INSPIRATION_ID}-{index}")))
            .flex()
            .items_center()
            .gap(theme.spacing_2xs)
            .px(theme.spacing_xs)
            .py(theme.spacing_3xs)
            .rounded(theme.radius_md)
            .bg(theme.bg_card)
            .border(theme.border_width_hairline)
            .border_color(theme.border_subtle)
            .text_size(theme.font_size_2xs)
            .text_color(theme.text_secondary)
            .child(Icon::new(LucideIcon::Quote).size(theme.font_size_xs))
            .child(text)
            .child(div().id(SharedString::from(format!("{INSPIRATION_ID}-x-{index}"))).cursor_pointer().child(Icon::new(LucideIcon::X).size(theme.font_size_xs)).on_click(move |_, w, cx| remove(w, cx)))
    });
    let heading = tr_with("inspiration", &[("count", sheet.inspiration.len().to_string())]);
    Some(div().flex().flex_col().gap(theme.spacing_xs).child(section(heading, theme)).child(div().flex().flex_wrap().gap(theme.spacing_xs).children(chips)))
}
