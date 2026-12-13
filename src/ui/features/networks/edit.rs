//! The rename pane: the network's name (checked as when one is created) and its description.

use super::parts::section;
use super::sheet::NetworkInputs;
use super::tr;
use crate::theme::ThemeTokens;
use crate::ui::features::data::sheet_hint;
use gpui_kit::component::input::Input;
use gpui_kit::*;

/// The fields, with why the last name was refused under the name.
pub(super) fn edit_body(inputs: &NetworkInputs, problem: Option<String>, theme: &ThemeTokens) -> Div {
    let name = section(tr("networks.name"), theme)
        .child(Input::new(&inputs.name))
        .children(problem.map(|message| div().text_size(theme.font_size_xs).text_color(theme.accent_danger).child(message)));
    let description = section(tr("networks.description"), theme).child(Input::new(&inputs.description)).child(sheet_hint(tr("networks.description_hint"), theme));
    div().child(name).child(description)
}
