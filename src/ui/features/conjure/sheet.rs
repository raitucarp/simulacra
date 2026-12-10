//! The sheet: a scrim and an elevated card, the prompt on the left and what came of it on the
//! right (a preview card, a panel row, an explainer or a celebration). Wide, not tall.

use crate::ui::components::NamedButton;
use super::labels::tr;
use super::model::{ConjureEvent, ConjureMode, ConjureSheet};
use super::preview_pane::render_preview_pane;
use super::prompt_pane::render_prompt_pane;
use crate::theme::ThemeTokens;
use crate::ui::atoms::ElevationExt;
use crate::ui::components::{segment_pill, segmented_track, DevId, Segment};
use crate::ui::dev_ids;
use crate::ui::icons::LucideIcon;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::input::TextareaState;
use gpui_kit::component::{Icon, Sizable};
use crate::ui::feedback::ScrimExt;
use gpui_kit::*;
use std::rc::Rc;

const BACKDROP_ID: &str = "conjure-backdrop";
const CARD_ID: &str = "conjure-card";
const CLOSE_ID: &str = "conjure-close";
const ESCAPE_KEY: &str = "escape";

/// Sends one sheet event to the host.
pub type ConjureAction = Rc<dyn Fn(ConjureEvent, &mut Window, &mut App) + 'static>;

/// What the sheet renders from.
pub struct ConjureInputs<'a> {
    pub sheet: &'a ConjureSheet,
    /// The big prompt box, and the free-text tweak under the chips.
    pub prompt: &'a Entity<TextareaState>,
    pub tweak: &'a Entity<TextareaState>,
    pub focus: &'a FocusHandle,
    pub theme: &'a ThemeTokens,
    pub on_event: ConjureAction,
}

/// Wraps `on_event` for one event.
pub(super) fn send(on_event: &ConjureAction, event: ConjureEvent) -> impl Fn(&mut Window, &mut App) + 'static {
    let on_event = on_event.clone();
    move |window, cx| on_event(event.clone(), window, cx)
}

/// The overlay.
pub fn render_conjure_sheet(inputs: ConjureInputs<'_>) -> Stateful<Div> {
    let theme = inputs.theme;
    let (escape, dismiss) = (inputs.on_event.clone(), inputs.on_event.clone());
    let body = div().flex_1().min_h_0().flex().child(render_prompt_pane(&inputs)).child(render_preview_pane(&inputs));
    let card = card(theme).child(header(inputs.sheet, &inputs.on_event, theme)).child(body.dev_id(dev_ids::CONJURE));
    div()
        .id(BACKDROP_ID)
        .track_focus(inputs.focus)
        .on_key_down(move |event, window, cx| {
            if event.keystroke.key == ESCAPE_KEY {
                escape(ConjureEvent::Close, window, cx);
            }
        })
        .absolute()
        .inset_0()
        .occlude()
        .bg(theme.overlay)
        .flex()
        .items_center()
        .justify_center()
        .dismiss_on_click(false, move |window, cx| dismiss(ConjureEvent::Close, window, cx))
        .child(crate::ui::motion::MotionExt::slide_up(card, CARD_ID, theme))
}

/// The elevated card (clicks inside never reach the scrim).
fn card(theme: &ThemeTokens) -> Div {
    div()
        .w(theme.conjure_sheet_width)
        .max_w_full()
        .h(theme.conjure_sheet_height)
        .max_h_full()
        .flex()
        .flex_col()
        .overflow_hidden()
        .rounded(theme.radius_lg)
        .bg(theme.bg_elevated)
        .border(theme.border_width_hairline)
        .border_color(theme.border)
        .elevation_shadow(theme)
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
}

/// "One agent" or "A panel".
fn mode_tabs(sheet: &ConjureSheet, on_event: &ConjureAction, theme: &ThemeTokens) -> Div {
    let tabs = ConjureMode::ALL.map(|mode| {
        let icon = if mode == ConjureMode::One { LucideIcon::UserPlus } else { LucideIcon::Users };
        let segment = Segment { id: dev_ids::item(dev_ids::CONJURE_MODE, mode.key()), icon, label: tr(&format!("mode.{}", mode.key())), active: sheet.mode == mode, active_icon_color: theme.accent_brand_text };
        segment_pill(segment, theme, send(on_event, ConjureEvent::SetMode(mode)))
    });
    segmented_track(theme).w(theme.conjure_tabs_width).children(tabs)
}

fn header(sheet: &ConjureSheet, on_event: &ConjureAction, theme: &ThemeTokens) -> Div {
    let titles = div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .gap(theme.spacing_3xs)
        .child(div().text_size(theme.font_size_sm).font_weight(FontWeight::SEMIBOLD).text_color(theme.text_primary).child(tr("title")))
        .child(div().truncate().text_size(theme.font_size_2xs).text_color(theme.text_muted).child(tr("subtitle")));
    let close = send(on_event, ConjureEvent::Close);
    let close = Button::new(CLOSE_ID).ghost().small().icon(Icon::new(LucideIcon::X)).named(tr("close")).on_click(move |_, window, cx| close(window, cx));
    div()
        .flex()
        .items_center()
        .gap(theme.inline_gap)
        .px(theme.card_padding)
        .py(theme.spacing_sm)
        .border_b(theme.border_width_hairline)
        .border_color(theme.border_subtle)
        .child(Icon::new(LucideIcon::WandSparkles).size(theme.icon_size_sm).text_color(theme.accent_brand_text))
        .child(titles)
        .child(mode_tabs(sheet, on_event, theme))
        .child(close)
}
