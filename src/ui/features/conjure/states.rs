//! The right column when there is no preview to show: the empty hero, work in progress, the
//! no-key / quiet-hours explainer with the offline roll, a failure, and the celebration.

use super::labels::{art, tr, tr_with};
use super::model::{ConjureEvent, ConjureSheet};
use super::sheet::{send, ConjureAction};
use crate::state::forge::conjure::Gate;
use crate::theme::ThemeTokens;
use crate::ui::components::{art_state, ArtState, DevId};
use crate::ui::dev_ids;
use crate::ui::icons::LucideIcon;
use crate::ui::illustration::{ConjureArt, Illustration, NoticeKey};
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::{Icon, Sizable};
use gpui_kit::*;

const ANYWAY_ID: &str = "conjure-generate-anyway";
const SETTINGS_ID: &str = "conjure-open-ai-settings";
const RETRY_ROLL_ID: &str = "conjure-failed-roll";
const ANOTHER_ID: &str = "conjure-another";
const NAME_SEPARATOR: &str = ", ";

fn button(id: &'static str, icon: LucideIcon, label: String, primary: bool, on_click: impl Fn(&mut Window, &mut App) + 'static) -> Button {
    let base = Button::new(id).small().icon(Icon::new(icon)).label(label);
    let base = if primary { base.primary() } else { base.outline() };
    base.on_click(move |_, window, cx| on_click(window, cx))
}

fn buttons(theme: &ThemeTokens) -> Div {
    div().flex().flex_wrap().justify_center().gap(theme.control_gap)
}

/// Nothing generated yet.
pub(super) fn empty(theme: &ThemeTokens) -> Div {
    art_state(ArtState::titled(art(ConjureArt::Hero, theme.conjure_state_art_width), tr("empty.title"), tr("empty.hint")), theme)
}

/// Waiting for the model.
pub(super) fn working(theme: &ThemeTokens) -> Div {
    art_state(ArtState::hint(Illustration::notice(NoticeKey::Working).width(theme.art_notice_width), tr("working")), theme)
}

/// Why the request did not go out, and what can be done instead.
pub(super) fn explainer(gate: Gate, on_event: &ConjureAction, theme: &ThemeTokens) -> impl IntoElement {
    let roll = button(dev_ids::CONJURE_ROLL_FALLBACK, LucideIcon::Dices, tr("roll"), true, send(on_event, ConjureEvent::RollOffline));
    let other = match gate {
        Gate::Quiet => button(ANYWAY_ID, LucideIcon::Moon, tr("gate.anyway"), false, send(on_event, ConjureEvent::GenerateAnyway)),
        _ => button(SETTINGS_ID, LucideIcon::KeyRound, tr("gate.settings"), false, send(on_event, ConjureEvent::OpenAiSettings)),
    };
    let key = gate.key();
    let state = ArtState::titled(art(ConjureArt::NoKey, theme.conjure_state_art_width), tr(&format!("gate.{key}.title")), tr(&format!("gate.{key}.hint")));
    art_state(state, theme).child(buttons(theme).child(roll).child(other)).dev_id(dev_ids::CONJURE_EXPLAINER)
}

/// The request failed; the offline roll is still there.
pub(super) fn failed(message: &str, on_event: &ConjureAction, theme: &ThemeTokens) -> Div {
    let state = ArtState::titled(Illustration::notice(NoticeKey::Error).width(theme.art_notice_width), tr("failed"), message.to_string());
    art_state(state, theme).child(buttons(theme).child(button(RETRY_ROLL_ID, LucideIcon::Dices, tr("roll"), false, send(on_event, ConjureEvent::RollOffline))))
}

/// "New agent born": who joined, and another go.
pub(super) fn born(sheet: &ConjureSheet, on_event: &ConjureAction, theme: &ThemeTokens) -> impl IntoElement {
    let names = sheet.born.join(NAME_SEPARATOR);
    let title = if sheet.born.len() > 1 { tr("born.title_many") } else { tr("born.title") };
    let state = ArtState::titled(art(ConjureArt::Born, theme.conjure_state_art_width), title, tr_with("born.hint", &[("names", names)]));
    let another = button(ANOTHER_ID, LucideIcon::Plus, tr("born.another"), true, send(on_event, ConjureEvent::Another));
    art_state(state, theme).child(buttons(theme).child(another)).dev_id(dev_ids::CONJURE_BORN)
}
