//! The open page: its rows, the list that virtualizes them and the reader's picks on it.

use super::super::history::Place;
use super::super::links::links_of;
use super::super::reveal::reveal;
use super::super::rows::{row_of_anchor, rows_of, Choices, Row, RowKind};
use crate::docs::{library, Page};
use gpui_kit::{px, ListAlignment, ListOffset, ListState, Pixels};
use std::sync::Arc;

/// Pixels laid out above and below what shows.
const OVERDRAW: f32 = 600.0;

/// One opened page.
pub struct OpenPage {
    pub page: Arc<Page>,
    pub rows: Vec<Row>,
    pub list: ListState,
    pub choices: Choices,
}

impl OpenPage {
    /// Page `slug`, if the bundle has it.
    pub fn load(slug: &str) -> Option<Self> {
        let page = library().page(slug)?;
        let choices = Choices::default();
        let rows = rows_of(&page, &choices);
        let list = ListState::new(rows.len(), ListAlignment::Top, px(OVERDRAW)).measure_all();
        Some(Self { page, rows, list, choices })
    }

    /// Changes the reader's picks; only the rows that differ are laid out again.
    pub fn choose(&mut self, change: impl FnOnce(&mut Choices)) {
        change(&mut self.choices);
        let rows = rows_of(&self.page, &self.choices);
        let prefix = self.rows.iter().zip(&rows).take_while(|(old, new)| old == new).count();
        let most = self.rows.len().min(rows.len()) - prefix;
        let suffix = self.rows.iter().rev().zip(rows.iter().rev()).take(most).take_while(|(old, new)| old == new).count();
        self.list.splice(prefix..self.rows.len() - suffix, rows.len() - suffix - prefix);
        self.rows = rows;
    }

    /// Where the page is read to.
    pub fn place(&self) -> Place {
        self.list.logical_scroll_top()
    }

    pub fn scroll_to(&self, place: Place) {
        self.list.scroll_to(place);
    }

    /// Scrolls heading `anchor` to the top (opening the tab or accordion it is in); the top of
    /// the page when it has none.
    pub fn scroll_to_section(&mut self, anchor: &str) {
        if row_of_anchor(&self.rows, anchor).is_none() {
            let page = Arc::clone(&self.page);
            self.choose(|choices| _ = reveal(&page.blocks, anchor, choices));
        }
        let item_ix = row_of_anchor(&self.rows, anchor).unwrap_or_default();
        self.list.scroll_to(ListOffset { item_ix, offset_in_item: Pixels::ZERO });
    }

    /// The anchor of the section being read: the last heading at or above the top row.
    pub fn section(&self) -> Option<&str> {
        let top = self.list.logical_scroll_top().item_ix;
        self.rows.iter().take(top + 1).rev().find_map(|row| match &row.kind {
            RowKind::Heading { anchor, level, .. } if *level > 1 => Some(anchor.as_str()),
            _ => None,
        })
    }

    /// The numbers of the links on the page as it shows, in order.
    pub fn links(&self) -> Vec<usize> {
        self.rows.iter().flat_map(|row| links_of(&row.kind)).collect()
    }

    /// The first link at or below the top of what shows.
    pub fn first_link_in_view(&self) -> Option<usize> {
        let top = self.list.logical_scroll_top().item_ix;
        self.rows.iter().skip(top).find_map(|row| links_of(&row.kind).first().copied())
    }

    /// The row holding link `number`.
    pub fn row_of_link(&self, number: usize) -> Option<usize> {
        self.rows.iter().position(|row| links_of(&row.kind).contains(&number))
    }
}
