//! [`Card`]: a link card of a page.

use super::level::Level;
use super::meta::PageMeta;
use super::rich::{Rich, RichLink};

/// A link card.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Card {
    pub title: String,
    /// Its description (the attribute, or the children).
    pub description: Rich,
    /// Where it leads, numbered like the links in text.
    pub link: Option<RichLink>,
    /// Key of its picture.
    pub art: Option<String>,
    pub level: Option<Level>,
}

impl Card {
    /// Takes from the page it leads to whatever it does not say itself.
    pub fn take_from(&mut self, page: &PageMeta) {
        if !self.title.is_empty() {
            return;
        }
        self.title = page.title.clone();
        if self.description.is_empty() {
            self.description = Rich::unstyled(page.description.clone());
        }
        self.art = self.art.take().or_else(|| page.illustration.clone());
        self.level = self.level.or(page.level);
    }
}
