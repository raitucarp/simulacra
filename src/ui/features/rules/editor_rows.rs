//! One line of the editor: the chip naming the kind, a chip for a value from a list, a field
//! for typed words, and a button to remove the line.

use crate::ui::components::NamedButton;
use super::editor::DraftView;
use super::labels::{action_label, action_value, condition_label, condition_value, trigger_label, trigger_value};
use super::menus::{action_menu, condition_menu, trigger_menu, value_menu};
use super::values::{action_values, condition_values, trigger_values};
use super::{send, DraftEvent, RulesAction, RulesEvent};
use crate::domain::rules::RuleScope;
use crate::theme::ThemeTokens;
use crate::ui::icons::LucideIcon;
use crate::ui::menus::{render_menu, MenuSpec};
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::menu::DropdownMenu;
use gpui_kit::component::Sizable;
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::component::Icon;
use gpui_kit::*;
use std::rc::Rc;

/// A line before it is drawn.
pub(super) struct ChipLine {
    pub id: String,
    pub kind: (String, MenuSpec),
    pub value: Option<(String, MenuSpec)>,
    pub field: Option<Entity<InputState>>,
    pub remove: Option<DraftEvent>,
}

/// A chip opening `menu`.
pub(super) fn chip(id: String, label: String, menu: MenuSpec) -> impl IntoElement {
    let menu = Rc::new(menu);
    Button::new(SharedString::from(id)).outline().small().label(label).dropdown_caret(true).dropdown_menu(move |popup, window, cx| render_menu(popup, &menu, window, cx))
}

/// A "+ Add …" button under a section, as wide as its words, opening `menu`.
pub(super) fn add_chip(id: &'static str, label: String, menu: MenuSpec) -> Div {
    let menu = Rc::new(menu);
    div().flex().child(Button::new(id).ghost().small().icon(Icon::new(LucideIcon::Plus)).label(label).dropdown_menu(move |popup, window, cx| render_menu(popup, &menu, window, cx)))
}

pub(super) fn render_line(line: ChipLine, on_event: &RulesAction, theme: &ThemeTokens) -> Div {
    let value = line.value.map(|(label, menu)| chip(format!("{}-value", line.id), label, menu));
    let field = line.field.map(|field| div().w(theme.rule_field_width).child(Input::new(&field).small()));
    let remove = line.remove.map(|event| {
        let remove = send(on_event, RulesEvent::Draft(event));
        Button::new(SharedString::from(format!("{}-remove", line.id))).ghost().small().icon(Icon::new(LucideIcon::X)).named(rust_i18n::t!("a11y.remove").to_string()).on_click(move |_, window, cx| remove(window, cx))
    });
    let kind = chip(format!("{}-kind", line.id), line.kind.0, line.kind.1);
    div().flex().flex_wrap().items_center().gap(theme.spacing_xs).child(kind).children(value).children(field).children(remove)
}

/// The "When" line.
pub(super) fn when_line(draft: &DraftView<'_>, on_event: &RulesAction) -> ChipLine {
    let when = &draft.spec.when;
    let on_one_post = matches!(draft.spec.scope, RuleScope::Watch(_));
    let names = draft.names();
    let value = trigger_value(&names, when).map(|label| (label, value_menu("rule.when.value", trigger_values(when, draft.agent_ids()), when, |v| trigger_value(&names, v).unwrap_or_default(), DraftEvent::When, on_event)));
    let field = super::choices::trigger_text(when).map(|_| draft.when_field.clone());
    ChipLine { id: "rule-when".into(), kind: (trigger_label(when), trigger_menu(when, on_one_post, draft.now, on_event)), value, field, remove: None }
}

/// The condition at `index`.
pub(super) fn condition_line(draft: &DraftView<'_>, index: usize, on_event: &RulesAction) -> ChipLine {
    let condition = &draft.spec.conditions[index];
    let names = draft.names();
    let pick = move |c| DraftEvent::Condition(index, c);
    let value = condition_value(&names, condition).map(|label| (label, value_menu(&format!("rule.if.{index}.value"), condition_values(condition, draft.agent_ids()), condition, |v| condition_value(&names, v).unwrap_or_default(), pick, on_event)));
    let field = super::choices::condition_text(condition).and_then(|_| draft.condition_fields.get(index).cloned());
    ChipLine { id: format!("rule-if-{index}"), kind: (condition_label(condition), condition_menu(Some(condition), pick, on_event)), value, field, remove: Some(DraftEvent::RemoveCondition(index)) }
}

/// The action at `index`.
pub(super) fn action_line(draft: &DraftView<'_>, index: usize, on_event: &RulesAction) -> ChipLine {
    let action = &draft.spec.then[index];
    let names = draft.names();
    let pick = move |a| DraftEvent::Action(index, a);
    let value = action_value(&names, action).map(|label| (label, value_menu(&format!("rule.then.{index}.value"), action_values(action, draft.agent_ids()), action, |v| action_value(&names, v).unwrap_or_default(), pick, on_event)));
    let field = super::choices::action_text(action).and_then(|_| draft.action_fields.get(index).cloned());
    let remove = (draft.spec.then.len() > 1).then_some(DraftEvent::RemoveAction(index));
    ChipLine { id: format!("rule-then-{index}"), kind: (action_label(action), action_menu(Some(action), pick, on_event)), value, field, remove }
}
