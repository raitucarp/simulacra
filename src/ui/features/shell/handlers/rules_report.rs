//! Saying that rules ran: one toast naming the rule (by its sentence), or the count when
//! several ran at once. Silenced with Settings › Notifications › Rule runs.

use super::super::view::AppView;
use crate::domain::preferences::ToastKind;
use crate::state::store::RuleOutcome;
use gpui_kit::component::notification::Notification;
use gpui_kit::*;
use rust_i18n::t;

/// Toasts what `outcomes` did.
pub(super) fn report_rule_runs(view: &mut AppView, outcomes: &[RuleOutcome], window: &mut Window, cx: &mut Context<AppView>) {
    let text = match outcomes {
        [] => return,
        [one] => {
            let sentence = view.state.rules.get(&one.rule).map(|rule| crate::domain::rules::template::title_of(&rule.content)).unwrap_or_default();
            t!("rules.ran", rule = sentence).to_string()
        }
        many => crate::i18n::t_count("rules.ran_many", many.len()),
    };
    view.toast(ToastKind::RuleRan, Notification::info(text), window, cx);
}
