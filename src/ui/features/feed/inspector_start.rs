//! The inspector of an empty network (P18, U-47). Instead of "Select any thought" beside a
//! stream with nothing to select, it lists what to do first, each step with its button: write
//! the first thought, create an agent, connect a model, add a source. A step already done shows
//! a check instead of its button.

use super::inspector::InspectorContext;
use super::inspector_outline::InspectorCommand;
use crate::agent::schedule::AgentsStatus;
use crate::theme::ThemeTokens;
use crate::ui::components::{art_state, ArtAction, ArtState, DevId};
use crate::ui::dev_ids;
use crate::ui::features::command_palette::CommandId;
use crate::ui::icons::LucideIcon;
use crate::ui::illustration::{EmptyKey, Illustration};
use gpui_kit::component::button::ButtonVariants;
use gpui_kit::component::Icon;
use gpui_kit::{div, AnyElement, Div, IntoElement, ParentElement, Styled};
use rust_i18n::t;

/// One first step: what it says, whether it is done, and its button.
struct Step {
    key: &'static str,
    done: bool,
    action: ArtAction,
}

fn steps(ctx: &InspectorContext<'_>) -> [Step; 4] {
    let state = ctx.state;
    let on = ctx.on_inspector.clone();
    let connect = ArtAction::new(dev_ids::INSPECTOR_START_MODEL, LucideIcon::KeyRound, t!("empty.connect_model"), move |window, cx| on(InspectorCommand::OpenAiSettings, window, cx));
    [
        Step { key: "empty.start.write", done: false, action: ArtAction::command(dev_ids::INSPECTOR_START_WRITE, LucideIcon::Pencil, t!("empty.start.write_button"), CommandId::NewThread) },
        Step { key: "empty.start.agent", done: !state.current_network_agents().is_empty(), action: ArtAction::command(dev_ids::INSPECTOR_START_AGENT, LucideIcon::UserPlus, t!("empty.create_agent"), CommandId::NewAgent) },
        Step { key: "empty.start.model", done: ctx.view.agents.is_none_or(|status| status != AgentsStatus::NoModel), action: connect },
        Step { key: "empty.start.source", done: state.current_documents().next().is_some(), action: ArtAction::command(dev_ids::INSPECTOR_START_SOURCE, LucideIcon::FileUp, t!("empty.add_source"), CommandId::ImportFile) },
    ]
}

fn step_row(at: usize, step: Step, theme: &ThemeTokens) -> Div {
    let text = div().flex_1().min_w_0().text_size(theme.font_size_sm).text_color(if step.done { theme.text_muted } else { theme.text_primary }).child(t!(step.key).to_string());
    let trailing: AnyElement = match (step.done, at) {
        (true, _) => div().flex().items_center().gap(theme.inline_gap).text_size(theme.font_size_xs).text_color(theme.accent_success_text).child(Icon::new(LucideIcon::CircleCheck).size(theme.icon_size_sm)).child(t!("empty.start.done").to_string()).into_any_element(),
        (false, 0) => step.action.button().primary().into_any_element(),
        (false, _) => step.action.button().outline().into_any_element(),
    };
    div().w_full().flex().items_center().gap(theme.control_gap).py(theme.spacing_xs).child(text).child(trailing)
}

/// The first steps of an empty network, under the inspector's idle picture.
pub(crate) fn render_start(ctx: &InspectorContext<'_>) -> impl IntoElement {
    let theme = ctx.theme;
    let art = Illustration::empty(EmptyKey::InspectorIdle).width(theme.art_compact_width);
    let head = art_state(ArtState::titled(art, t!("empty.start.title"), t!("empty.start.hint")), theme);
    let rows = steps(ctx).into_iter().enumerate().map(|(at, step)| step_row(at, step, theme));
    let list = div().w_full().max_w(theme.reader_measure_narrow_width).flex().flex_col().children(rows);
    div().dev_id(dev_ids::INSPECTOR_START).w_full().flex().flex_col().items_center().gap(theme.stack_gap).child(head).child(list)
}
