//! What drawing a block needs besides the block.

use crate::theme::ThemeTokens;
use crate::ui::features::docs::actions::Send;
use gpui_kit::{ElementId, SharedString};
use std::cell::Cell;

/// The shared context of one row.
pub(super) struct BlockCtx<'a> {
    pub theme: &'a ThemeTokens,
    /// The row being drawn, which its element ids carry.
    pub row: usize,
    pub send: &'a Send,
    /// The link the keyboard is on.
    pub link_cursor: Option<usize>,
    /// A narrow screen: one column of cards, tables of many columns cell by cell.
    pub compact: bool,
    next: Cell<usize>,
}

impl<'a> BlockCtx<'a> {
    pub fn new(theme: &'a ThemeTokens, row: usize, send: &'a Send, link_cursor: Option<usize>, compact: bool) -> Self {
        Self { theme, row, send, link_cursor, compact, next: Cell::new(0) }
    }

    /// A number unique within the row.
    pub fn number(&self) -> usize {
        let number = self.next.get();
        self.next.set(number + 1);
        number
    }

    /// A new element id, unique within the page.
    pub fn id(&self, prefix: &str) -> ElementId {
        ElementId::Name(SharedString::from(format!("{prefix}-{}-{}", self.row, self.number())))
    }

    /// Whether captures and illustrations are drawn for a dark theme.
    pub fn is_dark(&self) -> bool {
        self.theme.mode.is_dark()
    }
}
