//! The Zwicky box's combinations: one value picked under each part of the problem (the
//! picks live in the frame's data), and the post a combination is saved as.

use super::place::Place;
use super::spec::FrameSpec;
use super::table::PICKS;
use crate::domain::PostId;
use std::collections::BTreeMap;

/// The value piece picked under each part (column), as the frame keeps them.
pub fn picks(spec: &FrameSpec) -> BTreeMap<u8, PostId> {
    spec.setting(PICKS).unwrap_or_default()
}

/// One part of a combination: the part's name and the value picked for it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Choice {
    pub part: String,
    pub value: String,
}

/// The combination picked on a board: for each part, left to right, its head (the first piece
/// in row 0 of its column) and the picked value, when that value is still in its column.
/// `pieces` are (id, place, text) in board order.
pub fn combination(spec: &FrameSpec, pieces: &[(&PostId, &Place, &str)]) -> Vec<Choice> {
    picks(spec).into_iter().filter_map(|(col, picked)| {
        let value = pieces.iter().find(|(id, place, _)| **id == picked && matches!(place, Place::Cell { row, col: at } if *at == col && *row > 0))?.2;
        let part = pieces.iter().find(|(_, place, _)| **place == Place::Cell { row: 0, col }).map_or("", |(_, _, text)| text);
        Some(Choice { part: one_line(part), value: one_line(value) })
    }).collect()
}

/// `text` on one line, its runs of white space made one space.
fn one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The text of the post a combination is saved as: the values joined with "+", then one line
/// per part ("Part: value"); `None` when nothing is picked.
pub fn combination_text(choices: &[Choice]) -> Option<String> {
    if choices.is_empty() {
        return None;
    }
    let title = choices.iter().map(|choice| choice.value.as_str()).collect::<Vec<_>>().join(" + ");
    let lines = choices.iter().map(|choice| if choice.part.is_empty() { format!("- {}", choice.value) } else { format!("- {}: {}", choice.part, choice.value) });
    Some(std::iter::once(title).chain(std::iter::once(String::new())).chain(lines).collect::<Vec<_>>().join("\n"))
}
