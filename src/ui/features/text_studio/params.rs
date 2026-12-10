//! A modifier's parameter controls: a stepper for numbers (with a dice for seeds), a row of
//! options for choices, and agent chips for a persona voice.

use crate::ui::components::NamedButton;
use super::{send, tr, StudioEvent, StudioView};
use crate::domain::text_ops::{Modifier, ParamKind, ParamSpec, ParamValue};
use crate::ui::dev_ids;
use crate::ui::icons::LucideIcon;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::{Icon, Selectable, Sizable};
use gpui_kit::base::Disableable;
use gpui_kit::*;

/// The key of the seed parameter, which also gets a dice.
const SEED: &str = "seed";

/// Element id of one control of a parameter.
fn control_id(modifier: &Modifier, spec: &ParamSpec, part: &str) -> ElementId {
    dev_ids::item(dev_ids::STUDIO_MODIFIER, &format!("{}-{}-{part}", modifier.id, spec.key))
}

/// A seed rolled from the current one: a fresh arrangement, still reproducible.
fn rolled(seed: i64, max: i64) -> i64 {
    (seed.wrapping_mul(7919).wrapping_add(104_729)).rem_euclid(max + 1)
}

fn set(view: &StudioView, modifier: &Modifier, spec: &ParamSpec, value: ParamValue) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
    send(&view.on_event, StudioEvent::SetParam(modifier.id, spec.key, value))
}

fn stepper(modifier: &Modifier, spec: &ParamSpec, view: &StudioView) -> Div {
    let theme = &view.theme;
    let ParamKind::Int { min, max, .. } = spec.kind else { return div() };
    let value = modifier.params.int(spec);
    let step = |part: &str, icon: LucideIcon, to: i64, off: bool| {
        Button::new(control_id(modifier, spec, part)).ghost().small().icon(Icon::new(icon)).named(rust_i18n::t!(match part { "down" => "a11y.decrease", "up" => "a11y.increase", _ => "a11y.reroll" }).to_string()).disabled(off).on_click(set(view, modifier, spec, ParamValue::Int(to)))
    };
    let shown = div().min_w(theme.icon_size_2xl).text_center().font_family(theme.font_family_mono.clone()).text_size(theme.font_size_xs).text_color(theme.text_primary).child(value.to_string());
    let dice = (spec.key == SEED).then(|| step("roll", LucideIcon::Dices, rolled(value, max), false).tooltip(tr("studio.reroll")));
    div().flex().items_center().gap(theme.spacing_3xs).child(step("down", LucideIcon::Minus, value - 1, value <= min)).child(shown).child(step("up", LucideIcon::Plus, value + 1, value >= max)).children(dice)
}

fn choices(modifier: &Modifier, spec: &ParamSpec, view: &StudioView) -> Div {
    let theme = &view.theme;
    let ParamKind::Choice { options, .. } = spec.kind else { return div() };
    let current = modifier.params.choice(spec);
    let buttons = options.iter().map(|option| {
        let value = ParamValue::Text((*option).to_string());
        Button::new(control_id(modifier, spec, option)).ghost().xsmall().selected(*option == current).label(tr(&format!("studio.choice.{option}"))).on_click(set(view, modifier, spec, value))
    });
    div().flex().flex_wrap().gap(theme.spacing_3xs).children(buttons)
}

fn agents(modifier: &Modifier, spec: &ParamSpec, view: &StudioView) -> Div {
    let theme = &view.theme;
    let current = modifier.params.text(spec.key);
    let any = std::iter::once((String::new(), tr("studio.any_agent")));
    let chips = any.chain(view.agents.iter().cloned()).map(|(id, name)| {
        let selected = id == current;
        Button::new(control_id(modifier, spec, if id.is_empty() { "any" } else { &id })).ghost().xsmall().selected(selected).label(name).on_click(set(view, modifier, spec, ParamValue::Text(id)))
    });
    div().flex().flex_wrap().gap(theme.spacing_3xs).children(chips)
}

/// One parameter: its name and its control.
fn param_row(modifier: &Modifier, spec: &ParamSpec, view: &StudioView) -> Div {
    let theme = &view.theme;
    let control = match spec.kind {
        ParamKind::Int { .. } => stepper(modifier, spec, view),
        ParamKind::Choice { .. } => choices(modifier, spec, view),
        ParamKind::Agent => agents(modifier, spec, view),
    };
    let name = div().text_size(theme.font_size_2xs).text_color(theme.text_muted).child(tr(&format!("studio.param.{}", spec.key)));
    div().flex().flex_col().gap(theme.spacing_3xs).child(name).child(control)
}

/// Every parameter of `modifier`'s operator.
pub(super) fn param_rows(modifier: &Modifier, specs: &[ParamSpec], view: &StudioView) -> Div {
    div().flex().flex_col().gap(view.theme.spacing_xs).children(specs.iter().map(|spec| param_row(modifier, spec, view)))
}
