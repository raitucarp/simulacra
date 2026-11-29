//! Pipe tables.

use super::lines::line_at;
use crate::docs::model::Table;
use crate::docs::rich::Rich;

/// A table's cells as written: the header, then the rows.
pub struct RawTable {
    header: Vec<String>,
    rows: Vec<Vec<String>>,
}

/// The cells of `line`, split at its unescaped pipes (`\|` writes a pipe, also in code).
fn cells(line: &str) -> Vec<String> {
    let line = line.trim();
    let line = line.strip_prefix('|').unwrap_or(line);
    let mut cells = vec![String::new()];
    let mut escaped = false;
    for c in line.chars() {
        match c {
            '|' if escaped => {
                if let Some(cell) = cells.last_mut() {
                    cell.pop();
                    cell.push('|');
                }
            }
            '|' => cells.push(String::new()),
            c => cells.last_mut().into_iter().for_each(|cell| cell.push(c)),
        }
        escaped = c == '\\' && !escaped;
    }
    if cells.last().is_some_and(|cell| cell.trim().is_empty()) && cells.len() > 1 {
        cells.pop();
    }
    cells.into_iter().map(|cell| cell.trim().to_string()).collect()
}

/// Whether `line` is the `|---|:--:|` row under a header.
fn is_delimiter(line: &str) -> bool {
    let line = line.trim();
    line.contains('-') && line.contains('|') && line.chars().all(|c| matches!(c, '-' | ':' | '|' | ' '))
}

/// The table starting on the line at `pos`, and where it ends.
pub fn read(src: &str, pos: usize) -> Option<(RawTable, usize)> {
    let (head, next) = line_at(src, pos);
    if !head.contains('|') || next >= src.len() || !is_delimiter(line_at(src, next).0) {
        return None;
    }
    let mut table = RawTable { header: cells(head), rows: Vec::new() };
    let mut at = line_at(src, next).1;
    while at < src.len() {
        let (line, next) = line_at(src, at);
        if line.trim().is_empty() || !line.contains('|') {
            break;
        }
        table.rows.push(cells(line));
        at = next;
    }
    Some((table, at))
}

/// The table with its cells parsed; short rows are filled up and long ones cut.
pub fn build(raw: RawTable, mut cell: impl FnMut(&str) -> Rich) -> Table {
    let columns = raw.header.len();
    let header = raw.header.iter().map(|text| cell(text)).collect();
    let rows = raw.rows.iter().map(|row| (0..columns).map(|at| row.get(at).map(|text| cell(text)).unwrap_or_default()).collect()).collect();
    Table { header, rows }
}
