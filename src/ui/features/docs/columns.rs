//! How wide each column of a table is: by what it holds, with every column kept readable. The
//! rows of a table are laid out apart, so the shares must be known before any of them is.

use crate::docs::{Rich, Table};

/// Characters a column counts for at least, and at most.
const MIN_CHARS: f32 = 10.0;
const MAX_CHARS: f32 = 64.0;
/// How much the widest cell counts next to the average one.
const WIDEST: f32 = 0.6;

fn chars(cell: &Rich) -> f32 {
    cell.text.chars().count() as f32
}

/// What a column of `cells` asks for.
fn wanted<'a>(cells: impl Iterator<Item = &'a Rich>) -> f32 {
    let (mut widest, mut total, mut count) = (0.0f32, 0.0f32, 0.0f32);
    for cell in cells {
        widest = widest.max(chars(cell));
        total += chars(cell);
        count += 1.0;
    }
    let average = if count > 0.0 { total / count } else { 0.0 };
    (widest * WIDEST + average * (1.0 - WIDEST)).clamp(MIN_CHARS, MAX_CHARS)
}

/// Each column's share of the table's width (they add up to one).
pub fn column_shares(table: &Table) -> Vec<f32> {
    let column = |at: usize| wanted(table.header.get(at).into_iter().chain(table.rows.iter().filter_map(move |row| row.get(at))));
    let wanted: Vec<f32> = (0..table.header.len()).map(column).collect();
    let total: f32 = wanted.iter().sum();
    wanted.iter().map(|width| width / total).collect()
}
