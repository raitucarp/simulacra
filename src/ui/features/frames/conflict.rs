//! The conflict resolution diagram on the Steps renderer: the goal both sides share on the
//! left, the two needs that serve it in the middle, the two opposing wants on the right (marked
//! "in conflict"), arrows reading from each want to its need to the goal, and the way out
//! across the bottom. Each place keeps the number of the order it is filled in.

use super::board::BoardView;
use super::steps::{here_of, step, Connector};
use crate::domain::frames::{regions, Place, ToolKey};
use crate::theme::ThemeTokens;
use crate::ui::features::data::tr;
use crate::ui::icons::LucideIcon;
use gpui_kit::component::Icon;
use gpui_kit::*;

/// The columns of the diagram, left to right, by region key: the goal, the needs, the wants.
pub const COLUMNS: [&[&str]; 3] = [&["goal"], &["need_a", "need_b"], &["want_a", "want_b"]];
/// The place across the bottom.
pub const WAY_OUT: &str = "way_out";

/// The place with region `key` as its numbered step.
fn place(key: &str, here: Option<&Place>, board: &BoardView<'_>, theme: &ThemeTokens) -> Option<Div> {
    let all = regions(ToolKey::ConflictResolution);
    let index = all.iter().position(|region| region.key == key)?;
    let region = &all[index];
    Some(step(region, index + 1, here == Some(&region.place), Connector::None, board, theme))
}

/// The mark between the two wants.
fn conflict_mark(theme: &ThemeTokens) -> Div {
    let icon = Icon::new(LucideIcon::Zap).size(theme.icon_size_sm).text_color(theme.accent_danger_text);
    let words = div().text_size(theme.font_size_2xs).font_weight(FontWeight::SEMIBOLD).text_color(theme.accent_danger_text).child(tr("frames.steps.conflict"));
    div().w_full().flex().items_center().justify_center().gap(theme.inline_gap).child(icon).child(words)
}

/// The arrow between two columns, pointing to the one on the left.
fn arrow(theme: &ThemeTokens) -> Div {
    div().flex_none().self_center().child(Icon::new(LucideIcon::ArrowLeft).size(theme.icon_size_md).text_color(theme.text_muted))
}

fn column(keys: &[&str], here: Option<&Place>, board: &BoardView<'_>, theme: &ThemeTokens) -> Div {
    let mut places: Vec<Div> = keys.iter().filter_map(|key| place(key, here, board, theme)).collect();
    if keys.first() == Some(&"want_a") && places.len() == 2 {
        places.insert(1, conflict_mark(theme));
    }
    div().flex_1().min_w_0().flex().flex_col().justify_center().gap(theme.spacing_sm).children(places)
}

/// The whole diagram of `board`.
pub fn render(board: &BoardView<'_>, theme: &ThemeTokens) -> AnyElement {
    let here = here_of(board.tool, &board.pieces);
    let mut row = div().w_full().flex().items_stretch().gap(theme.spacing_sm);
    for (index, keys) in COLUMNS.iter().enumerate() {
        if index > 0 {
            row = row.child(arrow(theme));
        }
        row = row.child(column(keys, here.as_ref(), board, theme));
    }
    let way_out = place(WAY_OUT, here.as_ref(), board, theme);
    div().w_full().flex().flex_col().gap(theme.section_gap).child(row).children(way_out).into_any_element()
}
