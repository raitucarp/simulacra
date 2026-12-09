//! The left column: the hero, the big prompt box, the example chips (or the panel size), the
//! two knobs, the posts to react to, and Generate / Roll at random.

use super::knobs::{render_inspiration, render_knobs};
use super::labels::{art, example_label, muted, section, tr};
use super::model::{ConjureEvent, ConjureMode, ConjureSheet};
use super::sheet::{send, ConjureAction, ConjureInputs};
use crate::state::forge::conjure::ExampleChip;
use crate::theme::ThemeTokens;
use crate::ui::components::DevId;
use crate::ui::dev_ids;
use crate::ui::icons::LucideIcon;
use crate::ui::illustration::ConjureArt;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::input::Textarea;
use gpui_kit::component::{Icon, Sizable};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::base::Disableable;
use gpui_kit::*;

const SCROLL_ID: &str = "conjure-prompt-pane";
const STOP_ID: &str = "conjure-stop";

/// The scrollable prompt column.
pub(super) fn render_prompt_pane(inputs: &ConjureInputs<'_>) -> Stateful<Div> {
    let (sheet, theme, on_event) = (inputs.sheet, inputs.theme, &inputs.on_event);
    let panel = sheet.mode == ConjureMode::Panel;
    let (hero_art, hint) = if panel { (ConjureArt::Panel, tr("hint.panel")) } else { (ConjureArt::Hero, tr("hint.one")) };
    let hero = div().flex().items_center().gap(theme.inline_gap).child(art(hero_art, theme.conjure_hero_art_width)).child(muted(hint, theme).flex_1());
    let editor = div()
        .p(theme.spacing_sm)
        .rounded(theme.radius_md)
        .border(theme.border_width_hairline)
        .border_color(theme.border_strong)
        .bg(theme.input_bg)
        .text_size(theme.font_size_sm)
        .child(Textarea::new(inputs.prompt).bordered(false))
        .dev_id(dev_ids::CONJURE_PROMPT);
    let label = if panel { tr("prompt_label.panel") } else { tr("prompt_label.one") };
    div()
        .id(SCROLL_ID)
        .w(theme.conjure_prompt_width)
        .flex_none()
        .h_full()
        .overflow_y_scroll()
        .p(theme.panel_padding)
        .flex()
        .flex_col()
        .gap(theme.stack_gap)
        .border_r(theme.border_width_hairline)
        .border_color(theme.border_subtle)
        .child(hero)
        .child(section(label, theme))
        .child(editor)
        .when(!panel, |pane| pane.child(section(tr("examples"), theme)).child(examples(sheet, on_event, theme)))
        .child(render_knobs(sheet, on_event, theme))
        .children(render_inspiration(sheet, on_event, theme))
        .child(actions(sheet, on_event, theme))
}

/// One illustrated chip per example, three to a row.
fn examples(sheet: &ConjureSheet, on_event: &ConjureAction, theme: &ThemeTokens) -> Div {
    let chips = ExampleChip::ALL.map(|chip| {
        let picked = sheet.example == Some(chip);
        let hover = theme.hover_bg;
        div()
            .dev_id(dev_ids::item(dev_ids::CONJURE_EXAMPLE, chip.key()))
            .w(theme.conjure_chip_width)
            .p(theme.spacing_2xs)
            .flex()
            .items_center()
            .gap(theme.spacing_xs)
            .rounded(theme.radius_md)
            .border(theme.border_width_hairline)
            .cursor_pointer()
            .map(|c| if picked { c.bg(theme.accent_brand_subtle).border_color(theme.accent_brand) } else { c.border_color(theme.border_subtle).hover(move |s| s.bg(hover)) })
            .on_click({
                let pick = send(on_event, ConjureEvent::PickExample(chip));
                move |_, window, cx| pick(window, cx)
            })
            .child(art(ConjureArt::example(chip), theme.conjure_chip_art_width))
            .child(div().flex_1().min_w_0().truncate().text_size(theme.font_size_xs).text_color(theme.text_secondary).child(example_label(chip)))
    });
    div().flex().flex_wrap().gap(theme.spacing_xs).children(chips)
}

/// Generate (or Stop while it runs) and Roll at random.
fn actions(sheet: &ConjureSheet, on_event: &ConjureAction, theme: &ThemeTokens) -> Div {
    let running = sheet.is_running();
    let generate = send(on_event, ConjureEvent::Generate);
    let roll = send(on_event, ConjureEvent::RollOffline);
    let stop = send(on_event, ConjureEvent::Stop);
    let main = Button::new(dev_ids::CONJURE_GENERATE)
        .primary()
        .small()
        .icon(Icon::new(LucideIcon::WandSparkles))
        .label(if sheet.has_preview() { tr("regenerate") } else { tr("generate") })
        .loading(running)
        .disabled(running)
        .on_click(move |_, window, cx| generate(window, cx));
    let second = if running {
        Button::new(STOP_ID).ghost().small().icon(Icon::new(LucideIcon::CircleStop)).label(tr("stop")).on_click(move |_, window, cx| stop(window, cx))
    } else {
        Button::new(dev_ids::CONJURE_ROLL).ghost().small().icon(Icon::new(LucideIcon::Dices)).label(tr("roll")).tooltip(tr("roll_hint")).on_click(move |_, window, cx| roll(window, cx))
    };
    div().flex().flex_wrap().gap(theme.control_gap).child(main).child(second)
}
