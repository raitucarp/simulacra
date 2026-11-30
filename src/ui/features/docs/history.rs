//! The pages visited, with back and forward, and where each was read to.

use gpui_kit::ListOffset;
use std::collections::HashMap;

/// Most visits kept.
const MAX_VISITS: usize = 100;

/// Where a page is read to.
pub type Place = ListOffset;

/// The visits of this session and where the reader is among them.
#[derive(Debug, Clone, Default)]
pub struct History {
    visits: Vec<String>,
    at: usize,
    places: HashMap<String, Place>,
}

impl History {
    /// The open page.
    pub fn current(&self) -> Option<&str> {
        self.visits.get(self.at).map(String::as_str)
    }

    /// Opens `slug` as a new visit (forgetting what was ahead); staying on a page adds none.
    pub fn visit(&mut self, slug: &str) {
        if self.current() == Some(slug) {
            return;
        }
        self.visits.truncate(self.at + 1);
        self.visits.push(slug.to_string());
        if self.visits.len() > MAX_VISITS {
            self.visits.remove(0);
        }
        self.at = self.visits.len() - 1;
    }

    pub fn can_go_back(&self) -> bool {
        self.at > 0
    }

    pub fn can_go_forward(&self) -> bool {
        self.at + 1 < self.visits.len()
    }

    /// Steps back; the page it leads to.
    pub fn back(&mut self) -> Option<String> {
        self.at = self.at.checked_sub(1)?;
        self.current().map(str::to_string)
    }

    /// Steps forward; the page it leads to.
    pub fn forward(&mut self) -> Option<String> {
        if !self.can_go_forward() {
            return None;
        }
        self.at += 1;
        self.current().map(str::to_string)
    }

    /// Remembers where `slug` was read to.
    pub fn remember(&mut self, slug: &str, place: Place) {
        self.places.insert(slug.to_string(), place);
    }

    /// Where `slug` was read to.
    pub fn place(&self, slug: &str) -> Option<Place> {
        self.places.get(slug).copied()
    }
}
