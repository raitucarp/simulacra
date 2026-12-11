//! The right column: whichever of the celebration, the explainer, a failure, work in progress
//! or the preview applies, and under a preview the tweak chips and Create / Open in Forge.

use super::labels::tr;
use super::model::{ConjureEvent, ConjureMode, ConjureSheet, ConjureStatus};
use super::panel_row::render_panel;
use super::preview::render_preview;
use super::sheet::{send, ConjureAction, ConjureInputs};
use super::states;
use super::tweaks::render_tweaks;
use crate::theme::ThemeTokens;
use crate::ui::dev_ids;
use crate::ui::icons::LucideIcon;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::{Icon, Sizable};
use gpui_kit::base::Disableable;
use gpui_kit::*;

const SCROLL_ID: &str = "conjure-preview-pane";

/// The scrollable right column.
pub(super) fn render_preview_pane(inputs: &ConjureInputs<'_>) -> Stateful<Div> {
    let (sheet, theme, on_event) = (inputs.sheet, inputs.theme, &inputs.on_event);
    let pane = div().id(SCROLL_ID).flex_1().min_w_0().h_full().overflow_y_scroll().p(theme.panel_padding).flex().flex_col().gap(theme.stack_gap);
    if let Some(state) = state(sheet, on_event, theme) {
        return pane.justify_center().child(state);
    }
    let Some(current) = sheet.current() else { return pane.justify_center().child(states::empty(theme)) };
    let preview = match sheet.mode {
        ConjureMode::One => render_preview(current, &sheet.changed, theme).into_any_element(),
        ConjureMode::Panel => render_panel(sheet, on_event, theme).into_any_element(),
    };
    let failure = match &sheet.status {
        ConjureStatus::Failed(message) => Some(div().text_size(theme.font_size_xs).text_color(theme.accent_danger_text).child(message.clone())),
        _ => None,
    };
    pane.children(offline_note(sheet, theme)).child(preview).children(failure).child(render_tweaks(sheet, inputs.tweak, on_event, theme)).child(actions(sheet, on_event, theme))
}

/// "Rolled offline" above a preview the model did not write.
fn offline_note(sheet: &ConjureSheet, theme: &ThemeTokens) -> Option<Div> {
    sheet.offline.then(|| div().text_size(theme.font_size_2xs).text_color(theme.text_muted).child(tr("offline_note")))
}

/// Create (one agent or the whole panel) and Open in Forge.
fn actions(sheet: &ConjureSheet, on_event: &ConjureAction, theme: &ThemeTokens) -> Div {
    let busy = sheet.is_running();
    let create_label = if sheet.mode == ConjureMode::Panel { tr("create_panel") } else { tr("create") };
    let create = send(on_event, ConjureEvent::Create);
    let forge = send(on_event, ConjureEvent::OpenInForge);
    let create = Button::new(dev_ids::CONJURE_CREATE).primary().small().icon(Icon::new(LucideIcon::Sparkles)).label(create_label).disabled(busy).on_click(move |_, window, cx| create(window, cx));
    let forge = Button::new(dev_ids::CONJURE_OPEN_FORGE).outline().small().icon(Icon::new(LucideIcon::Hammer)).label(tr("open_forge")).tooltip(tr("open_forge_hint")).disabled(busy).on_click(move |_, window, cx| forge(window, cx));
    div().flex().flex_wrap().justify_end().gap(theme.control_gap).child(forge).child(create)
}

/// The celebration, the explainer, a failure or work in progress, when one applies.
fn state(sheet: &ConjureSheet, on_event: &ConjureAction, theme: &ThemeTokens) -> Option<AnyElement> {
    if !sheet.born.is_empty() {
        return Some(states::born(sheet, on_event, theme).into_any_element());
    }
    match &sheet.status {
        ConjureStatus::Gated(gate) => Some(states::explainer(*gate, on_event, theme).into_any_element()),
        ConjureStatus::Failed(message) if !sheet.has_preview() => Some(states::failed(message, on_event, theme).into_any_element()),
        ConjureStatus::Running(None) if !sheet.has_preview() => Some(states::working(theme).into_any_element()),
        _ => None,
    }
}
