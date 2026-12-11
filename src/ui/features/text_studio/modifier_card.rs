//! One modifier of the stack: its header (order, icon, name, switch, fold, remove) and, unfolded,
//! its hint, parameters, how its stage went and what it changed.

use crate::ui::components::NamedButton;
use super::diff::stage_diff;
use super::params::param_rows;
use super::{op_icon, send, tr, StudioEvent, StudioView};
use crate::domain::text_ops::{get, Modifier, Stage, StageStatus};
use crate::ui::components::DevId;
use crate::ui::dev_ids;
use crate::ui::icons::LucideIcon;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::{Icon, Sizable};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::base::Disableable;
use gpui_kit::*;

fn id_of(modifier: &Modifier, part: &str) -> ElementId {
    dev_ids::item(dev_ids::STUDIO_MODIFIER, &format!("{}-{part}", modifier.id))
}

fn icon_button(modifier: &Modifier, part: &str, icon: LucideIcon, tip: &str, event: StudioEvent, view: &StudioView) -> Button {
    let tip = tr(tip);
    Button::new(id_of(modifier, part)).ghost().xsmall().icon(Icon::new(icon)).named(tip).on_click(send(&view.on_event, event))
}

fn header(modifier: &Modifier, index: usize, view: &StudioView) -> Div {
    let theme = &view.theme;
    let op = get(&modifier.op);
    let (icon, ai) = op.map_or((LucideIcon::WandSparkles, false), |op| (op_icon(op.icon()), op.is_ai()));
    let name = div().flex_1().min_w_0().truncate().text_size(theme.font_size_sm).font_weight(FontWeight::SEMIBOLD).text_color(theme.text_primary).child(tr(&format!("studio.op.{}.name", modifier.op)));
    let badge = ai.then(|| div().flex_none().text_color(theme.accent_agent_text).child(Icon::new(LucideIcon::Bot).size(theme.icon_size_xs)));
    let last = index + 1 == view.studio.stack.modifiers.len();
    let (fold_icon, switch_icon) = (if modifier.collapsed { LucideIcon::ChevronRight } else { LucideIcon::ChevronDown }, if modifier.enabled { LucideIcon::Eye } else { LucideIcon::EyeOff });
    div()
        .flex()
        .items_center()
        .gap(theme.spacing_3xs)
        .child(icon_button(modifier, "fold", fold_icon, "studio.fold", StudioEvent::Fold(modifier.id), view))
        .child(div().flex_none().text_color(theme.accent_brand_text).child(Icon::new(icon).size(theme.icon_size_sm)))
        .child(name)
        .children(badge)
        .child(icon_button(modifier, "up", LucideIcon::ArrowUp, "studio.move_up", StudioEvent::Move(modifier.id, -1), view).disabled(index == 0))
        .child(icon_button(modifier, "down", LucideIcon::ArrowDown, "studio.move_down", StudioEvent::Move(modifier.id, 1), view).disabled(last))
        .child(icon_button(modifier, "switch", switch_icon, "studio.switch", StudioEvent::Toggle(modifier.id), view))
        .child(icon_button(modifier, "remove", LucideIcon::Trash, "studio.remove", StudioEvent::Remove(modifier.id), view))
}

fn note(text: String, color: Rgba, view: &StudioView) -> Div {
    div().text_size(view.theme.font_size_xs).text_color(color).child(text)
}

/// How the stage went: a diff, a "Run" for an AI stage, or why it passed its text through.
fn outcome(modifier: &Modifier, stage: &Stage, view: &StudioView) -> AnyElement {
    let theme = &view.theme;
    match &stage.status {
        StageStatus::Done if stage.input == stage.output => note(tr("studio.no_change"), theme.text_muted, view).into_any_element(),
        StageStatus::Done => stage_diff(stage, view).into_any_element(),
        StageStatus::Disabled => note(tr("studio.switched_off"), theme.text_muted, view).into_any_element(),
        StageStatus::Unknown => note(tr("studio.unknown_op"), theme.warning, view).into_any_element(),
        StageStatus::Failed(_) => note(tr("studio.failed"), theme.accent_danger, view).into_any_element(),
        StageStatus::Waiting { .. } if view.running.contains(&modifier.id) => note(tr("studio.running"), theme.accent_agent, view).into_any_element(),
        StageStatus::Waiting { .. } => {
            let run = Button::new(id_of(modifier, "run")).primary().xsmall().icon(Icon::new(LucideIcon::Play)).label(tr("studio.run")).on_click(send(&view.on_event, StudioEvent::Run(modifier.id)));
            div().flex().items_center().gap(theme.control_gap).child(note(tr("studio.needs_agent"), theme.text_muted, view).flex_1()).child(run).into_any_element()
        }
    }
}

/// The unfolded part.
fn body(modifier: &Modifier, stage: &Stage, view: &StudioView) -> Div {
    let theme = &view.theme;
    let specs = get(&modifier.op).map_or(&[][..], |op| op.params());
    let hint = div().text_size(theme.font_size_xs).text_color(theme.text_secondary).child(tr(&format!("studio.op.{}.hint", modifier.op)));
    let done = stage.status == StageStatus::Done && stage.input != stage.output;
    let apply = done.then(|| {
        let label = if view.agent_post && !view.from_editor { tr("studio.quote_here") } else { tr("studio.apply_here") }; // U-15: says it posts
        Button::new(id_of(modifier, "apply")).ghost().xsmall().icon(Icon::new(LucideIcon::Check)).label(label).on_click(send(&view.on_event, StudioEvent::Apply(Some(modifier.id))))
    });
    div()
        .flex()
        .flex_col()
        .gap(theme.spacing_sm)
        .child(hint)
        .when(!specs.is_empty(), |body| body.child(param_rows(modifier, specs, view)))
        .child(outcome(modifier, stage, view))
        .children(apply.map(|apply| div().flex().justify_end().child(apply)))
}

/// The card.
pub(super) fn modifier_card(modifier: &Modifier, stage: &Stage, index: usize, view: &StudioView) -> impl IntoElement {
    let theme = &view.theme;
    div()
        .dev_id(dev_ids::item(dev_ids::STUDIO_MODIFIER, &modifier.id.to_string()))
        .flex()
        .flex_col()
        .gap(theme.spacing_xs)
        .p(theme.spacing_sm)
        .rounded(theme.radius_md)
        .bg(theme.bg_card)
        .border(theme.border_width_hairline)
        .border_color(if modifier.enabled { theme.border_subtle } else { theme.border })
        .when(!modifier.enabled, |card| card.opacity(theme.settings_disabled_opacity))
        .child(header(modifier, index, view))
        .when(!modifier.collapsed, |card| card.child(body(modifier, stage, view)))
}
