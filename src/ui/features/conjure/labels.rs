//! Words and small shared pieces of the sheet: localized text under `conjure.*`, section
//! labels, muted lines and the art of each part.

use crate::state::forge::conjure::ExampleChip;
use crate::theme::ThemeTokens;
use crate::ui::illustration::{ConjureArt, Illustration};
use gpui_kit::*;
use rust_i18n::t;

const ROOT: &str = "conjure";

/// The text of `conjure.<key>`.
pub fn tr(key: &str) -> String {
    let full = format!("{ROOT}.{key}");
    t!(full.as_str()).to_string()
}

/// The text of `conjure.<key>` with `%{name}`-style arguments.
pub fn tr_with(key: &str, args: &[(&str, String)]) -> String {
    args.iter().fold(tr(key), |text, (name, value)| text.replace(&format!("%{{{name}}}"), value))
}

/// The label of an example chip.
pub fn example_label(chip: ExampleChip) -> String {
    let key = chip.label_key();
    t!(key.as_str()).to_string()
}

/// The starter an example chip writes into the prompt box.
pub fn example_prompt(chip: ExampleChip) -> String {
    let key = chip.prompt_key();
    t!(key.as_str()).to_string()
}

/// A picture of the sheet at `width`.
pub fn art(key: ConjureArt, width: Pixels) -> Illustration {
    Illustration::asset(key.path(), ConjureArt::KIND).width(width)
}

/// A small upper-case section label.
pub fn section(text: String, theme: &ThemeTokens) -> Div {
    div().text_size(theme.font_size_2xs).font_weight(FontWeight::SEMIBOLD).text_color(theme.text_muted).child(text)
}

/// A muted line of help.
pub fn muted(text: String, theme: &ThemeTokens) -> Div {
    div().text_size(theme.font_size_xs).text_color(theme.text_muted).child(text)
}
