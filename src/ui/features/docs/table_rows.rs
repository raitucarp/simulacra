//! A table as rows laid out apart.

use super::columns::column_shares;
use crate::docs::{Rich, Table};
use std::rc::Rc;

/// One row of a table (`cells` is the header's when `head`).
#[derive(Debug, Clone, PartialEq)]
pub struct TableRow {
    pub header: Rc<Vec<Rich>>,
    pub cells: Vec<Rich>,
    /// Each column's share of the width.
    pub shares: Rc<Vec<f32>>,
    pub head: bool,
    /// The row the table starts with.
    pub first: bool,
    pub last: bool,
}

/// The rows of `table` (a header without words is left out).
pub fn table_rows(table: &Table) -> Vec<TableRow> {
    let (header, shares) = (Rc::new(table.header.clone()), Rc::new(column_shares(table)));
    let head = table.header.iter().any(|cell| !cell.is_empty()).then_some((&table.header, true));
    let rows: Vec<_> = head.into_iter().chain(table.rows.iter().map(|cells| (cells, false))).collect();
    let last = rows.len().saturating_sub(1);
    let row = |(at, (cells, head)): (usize, (&Vec<Rich>, bool))| TableRow { header: header.clone(), cells: cells.clone(), shares: shares.clone(), head, first: at == 0, last: at == last };
    rows.into_iter().enumerate().map(row).collect()
}
