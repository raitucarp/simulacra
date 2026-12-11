//! Saying that rules ran: one toast naming the rule (by its sentence) with Undo, or the count
//! when several ran at once, opening the History tab. Silenced with Settings › Notifications
//! › Rule runs.

use super::super::view::AppView;
use crate::domain::preferences::ToastKind;
use crate::state::store::RuleOutcome;
use crate::state::NavigationTab;
use crate::ui::features::rules::RulesTab;
use crate::ui::feedback::{undo_toast, UndoToast};
use gpui_kit::component::notification::Notification;
use gpui_kit::*;
use rust_i18n::t;
use std::rc::Rc;

/// One run: the shared Undo toast while the run can be taken back, else a plain notice.
fn report_one_run(view: &AppView, outcome: &RuleOutcome, window: &mut Window, cx: &mut Context<AppView>) {
    let words = view.state.rules.get(&outcome.rule).map(|rule| crate::domain::rules::title_of(&rule.content)).unwrap_or_default();
    let message = t!("rules.ran", rule = words).to_string();
    let undoable = view.state.rules.log().all().iter().any(|run| run.id == outcome.run && run.can_undo());
    if !undoable {
        return view.toast(ToastKind::RuleRan, Notification::info(message), window, cx);
    }
    let (shell, run) = (cx.entity().downgrade(), outcome.run.clone());
    let on_undo = Rc::new(move |window: &mut Window, cx: &mut App| {
        let _ = shell.update(cx, |view, cx| view.undo_rule_run_now(&run, window, cx));
    });
    undo_toast(ToastKind::RuleRan, UndoToast { message, text_size: view.theme.font_size_sm, on_undo, link: None }, window, cx);
}

/// A toast for several runs at once; a click opens the History tab.
fn many_runs(count: usize, cx: &mut Context<AppView>) -> Notification {
    let shell = cx.entity().downgrade();
    Notification::info(crate::i18n::t_count("rules.ran_many", count)).on_click(move |_, window, cx| {
        let _ = shell.update(cx, |view, cx| {
            view.rules.tab = RulesTab::History;
            view.select_nav(NavigationTab::Rules, window, cx);
        });
    })
}

/// Toasts what `outcomes` did.
pub(super) fn report_rule_runs(view: &mut AppView, outcomes: &[RuleOutcome], window: &mut Window, cx: &mut Context<AppView>) {
    match outcomes {
        [] => {}
        [one] => report_one_run(view, one, window, cx),
        many => {
            let note = many_runs(many.len(), cx);
            view.toast(ToastKind::RuleRan, note, window, cx);
        }
    }
}
