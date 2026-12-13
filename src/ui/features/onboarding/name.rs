//! The tour's "What should we call you?" step (U-59): the name and (if one likes) the handle
//! of the user's own profile, which comes with an example name. Going on saves them; a name
//! that is refused says why under the fields and the tour waits. Left blank, the step is
//! skipped and the example name stays.

use crate::theme::ThemeTokens;
use crate::ui::components::DevId;
use crate::ui::dev_ids;
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::*;
use rust_i18n::t;

/// What the step shows.
#[derive(Clone)]
pub struct NameView {
    pub name: Entity<InputState>,
    pub handle: Entity<InputState>,
    /// Why the last name was refused.
    pub problem: Option<String>,
}

fn field(id: &'static str, label: String, input: &Entity<InputState>, theme: &ThemeTokens) -> impl IntoElement {
    let label = div().text_size(theme.font_size_xs).text_color(theme.text_secondary).child(label);
    div().dev_id(id).flex().flex_col().gap(theme.spacing_2xs).child(label).child(Input::new(input))
}

/// The step body, under its title and line.
pub(super) fn name_panel(view: &NameView, theme: &ThemeTokens) -> Div {
    let problem = view.problem.clone().map(|message| div().text_size(theme.font_size_xs).text_color(theme.accent_danger_text).child(message));
    div()
        .w_full()
        .max_w(theme.reader_measure_narrow_width)
        .p(theme.card_padding)
        .flex()
        .flex_col()
        .gap(theme.stack_gap)
        .text_left()
        .rounded(theme.radius_lg)
        .bg(theme.bg_card)
        .border(theme.border_width_hairline)
        .border_color(theme.border_subtle)
        .child(field(dev_ids::ONBOARDING_NAME, t!("identity.name_label").to_string(), &view.name, theme))
        .child(field(dev_ids::ONBOARDING_HANDLE, t!("identity.handle_label").to_string(), &view.handle, theme))
        .children(problem)
}
