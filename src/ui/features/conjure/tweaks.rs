//! The tweak chips under a preview ("warmer", "older", "more contrarian", "shorter
//! sentences", "different era") and a one-line box for the user's own tweak.

use crate::ui::components::NamedButton;
use super::labels::{section, tr};
use super::model::{ConjureEvent, ConjureSheet, ConjureStatus};
use super::sheet::{send, ConjureAction};
use crate::state::forge::conjure::Tweak;
use crate::theme::ThemeTokens;
use crate::ui::dev_ids;
use crate::ui::icons::LucideIcon;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::input::{Textarea, TextareaState};
use gpui_kit::component::{Icon, Sizable};
use gpui_kit::base::Disableable;
use gpui_kit::*;

const FREE_ID: &str = "conjure-tweak-free";

fn icon(tweak: &Tweak) -> LucideIcon {
    match tweak {
        Tweak::Warmer => LucideIcon::Sun,
        Tweak::Older => LucideIcon::Hourglass,
        Tweak::MoreContrarian => LucideIcon::Swords,
        Tweak::ShorterSentences => LucideIcon::Minimize2,
        Tweak::DifferentEra => LucideIcon::Landmark,
        Tweak::Free(_) => LucideIcon::Send,
    }
}

/// The chips and the free-text box; a running chip spins and the others wait.
pub(super) fn render_tweaks(sheet: &ConjureSheet, input: &Entity<TextareaState>, on_event: &ConjureAction, theme: &ThemeTokens) -> Div {
    let running = match sheet.status {
        ConjureStatus::Running(key) => Some(key),
        _ => None,
    };
    let chips = Tweak::PRESETS.map(|tweak| {
        let run = send(on_event, ConjureEvent::Tweak(tweak.clone()));
        Button::new(dev_ids::item(dev_ids::CONJURE_TWEAK, tweak.key()))
            .outline()
            .xsmall()
            .icon(Icon::new(icon(&tweak)))
            .label(tr(&format!("tweak.{}", tweak.key())))
            .loading(running == Some(Some(tweak.key())))
            .disabled(running.is_some())
            .on_click(move |_, window, cx| run(window, cx))
    });
    let apply = send(on_event, ConjureEvent::TweakFree);
    let free = Button::new(FREE_ID).ghost().small().icon(Icon::new(icon(&Tweak::Free(String::new())))).named(tr("tweak.free")).disabled(running.is_some()).on_click(move |_, window, cx| apply(window, cx));
    let field = div()
        .flex_1()
        .min_w_0()
        .px(theme.spacing_xs)
        .rounded(theme.radius_md)
        .border(theme.border_width_hairline)
        .border_color(theme.border_subtle)
        .bg(theme.input_bg)
        .text_size(theme.font_size_xs)
        .child(Textarea::new(input).bordered(false));
    div()
        .flex()
        .flex_col()
        .gap(theme.spacing_xs)
        .child(section(tr("tweaks"), theme))
        .child(div().flex().flex_wrap().gap(theme.spacing_xs).children(chips))
        .child(div().flex().items_center().gap(theme.spacing_xs).child(field).child(free))
}
