//! Heading anchors, as the site makes them (github-slugger): lower case, spaces as hyphens,
//! punctuation dropped, and a number after a repeated one.

use std::collections::HashMap;

/// Hands out the anchors of one page.
#[derive(Debug, Clone, Default)]
pub struct Slugger {
    seen: HashMap<String, usize>,
}

/// The anchor `text` would have on an empty page.
pub fn slug(text: &str) -> String {
    let lower = text.trim().to_lowercase();
    lower.chars().filter(|c| c.is_alphanumeric() || matches!(c, ' ' | '-' | '_')).map(|c| if c == ' ' { '-' } else { c }).collect()
}

impl Slugger {
    /// The anchor of the next heading reading `text`.
    pub fn next(&mut self, text: &str) -> String {
        let base = slug(text);
        let mut anchor = base.clone();
        while self.seen.contains_key(&anchor) {
            let count = self.seen.entry(base.clone()).or_default();
            *count += 1;
            anchor = format!("{base}-{count}");
        }
        self.seen.insert(anchor.clone(), 0);
        anchor
    }
}
