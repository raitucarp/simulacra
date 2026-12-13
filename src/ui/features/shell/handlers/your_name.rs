//! "What should we call you?" (U-59): the user's own name and handle, asked by the tour's name
//! step and by Settings › General › Your name. Both save through [`AppView::save_your_name`];
//! a refused name says why under the fields.

use super::super::view::AppView;
use crate::state::forge::ValidationIssue;
use crate::ui::features::forge::text::tr_with;
use crate::ui::features::onboarding::{tour, NameView, NAME_STEP};
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::component::WindowExt;
use gpui_kit::*;
use rust_i18n::t;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

/// Why a name was refused, shown under the fields while they still say the same.
type Problem = Rc<RefCell<Option<((String, String), String)>>>;

/// The translated reason of the first issue (or of a failed save).
pub(in crate::ui::features::shell) fn name_problem(issues: &[ValidationIssue]) -> String {
    issues.first().map_or_else(|| t!("identity.not_saved").to_string(), |issue| tr_with(&issue.message_key(), &issue.args))
}

/// A labelled field of the dialog.
fn field(label: String, input: &Entity<InputState>, theme: &crate::theme::ThemeTokens) -> Div {
    let label = div().text_size(theme.font_size_xs).text_color(theme.text_secondary).child(label);
    div().flex().flex_col().gap(theme.spacing_2xs).child(label).child(Input::new(input))
}

impl AppView {
    /// Gives the primary profile `name` and `handle` (blank keeps it, or makes one from the
    /// name); why not, when refused.
    pub(in crate::ui::features::shell) fn save_your_name(&mut self, name: &str, handle: &str, cx: &mut Context<Self>) -> Result<String, String> {
        let saved = self.state.set_your_name(name, handle).map_err(|issues| name_problem(&issues))?;
        cx.notify();
        Ok(saved.name)
    }

    /// The two fields, filled with the profile's name and handle; each is left empty while it is
    /// still the example one (a blank handle is then made from the name).
    fn your_name_fields(&self, window: &mut Window, cx: &mut Context<Self>) -> (Entity<InputState>, Entity<InputState>) {
        let primary = self.state.primary_profile();
        let handle = primary.filter(|_| !self.state.has_example_handle()).map(|p| p.handle.clone()).unwrap_or_default();
        let name = primary.filter(|_| !self.state.needs_your_name()).map(|p| p.name.clone()).unwrap_or_default();
        let placeholder = t!("identity.handle_placeholder").to_string();
        let name = cx.new(|cx| InputState::new(window, cx).default_value(name));
        let handle = cx.new(|cx| InputState::new(window, cx).placeholder(placeholder).default_value(handle));
        (name, handle)
    }

    /// Settings › General › Your name: the dialog asking for them.
    pub(crate) fn open_your_name(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (name, handle) = self.your_name_fields(window, cx);
        let (view, needs_focus, problem): (_, _, Problem) = (cx.entity().downgrade(), Cell::new(true), Rc::new(RefCell::new(None)));
        let theme = self.theme.clone();
        window.open_alert_dialog(cx, move |alert, window, cx| {
            if needs_focus.replace(false) {
                name.update(cx, |state, cx| state.focus(window, cx));
            }
            let typed = (name.read(cx).value().to_string(), handle.read(cx).value().to_string());
            let message = problem.borrow().as_ref().filter(|(about, _)| *about == typed).map(|(_, message)| message.clone());
            let (name_field, handle_field) = (field(t!("identity.name_label").to_string(), &name, &theme), field(t!("identity.handle_label").to_string(), &handle, &theme));
            let (view, problem, inputs) = (view.clone(), problem.clone(), (name.clone(), handle.clone()));
            alert
                .confirm()
                .title(t!("identity.title").to_string())
                .description(t!("identity.description").to_string())
                .child(div().flex().flex_col().gap(theme.stack_gap).child(name_field).child(handle_field))
                .children(message.map(|message| div().text_size(theme.font_size_xs).text_color(theme.accent_danger_text).child(message)))
                .ok_text(t!("identity.save").to_string())
                .cancel_text(t!("composer.cancel").to_string())
                .on_ok(move |_, window, cx| {
                    let typed = (inputs.0.read(cx).value().to_string(), inputs.1.read(cx).value().to_string());
                    let refused = view.update(cx, |this, cx| this.save_your_name(&typed.0, &typed.1, cx)).ok().and_then(Result::err);
                    let Some(message) = refused else { return true };
                    *problem.borrow_mut() = Some((typed, message));
                    window.refresh();
                    false
                })
        });
        cx.notify();
    }
}

impl AppView {
    /// Gives the tour its name step (and fresh fields) while the user still has the example
    /// name; the step stays for the rest of that tour.
    pub(in crate::ui::features::shell) fn ask_name_in_tour(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.guides.name = self.state.needs_your_name().then(|| {
            let (name, handle) = self.your_name_fields(window, cx);
            NameView { name, handle, problem: None }
        });
    }

    /// Whether the tour may go from step `from` to `to`: going on from the name step saves what
    /// was typed (nothing to save when it was left as it was); a refused name keeps the step.
    pub(in crate::ui::features::shell) fn leave_name_step(&mut self, (from, to): (usize, usize), cx: &mut Context<Self>) -> bool {
        let Some(view) = self.guides.name.clone().filter(|_| to > from && tour(true).get(from).is_some_and(|step| step.key == NAME_STEP)) else { return true };
        let typed = (view.name.read(cx).value().trim().to_string(), view.handle.read(cx).value().trim().to_string());
        let unchanged = self.state.primary_profile().is_some_and(|me| typed.0.is_empty() || (me.name == typed.0 && (typed.1.is_empty() || me.handle == typed.1)));
        let problem = if unchanged { None } else { self.save_your_name(&typed.0, &typed.1, cx).err() };
        let allowed = problem.is_none();
        self.guides.name = Some(NameView { problem, ..view });
        allowed
    }
}
