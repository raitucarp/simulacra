//! What a publication's versions follow: its title, then its contents in order, one line
//! each, nested as the outline nests them. Arranging it changes this text, so each change
//! keeps a version the Versions place lists beside the posts.

use super::super::version_stream::opening_words;
use super::super::AppState;
use crate::domain::publish::{EntryItem, PublicationSpec};
use crate::domain::Post;

/// A line standing for a break between entries.
const SEPARATOR: &str = "* * *";
/// A sealed post's words never show; this stands for them.
const SEALED: &str = "\u{2026}";

impl AppState {
    /// The publication `post` (saying `spec`) as text: its title, a blank line, then a line
    /// per entry (a post's opening words, a break, a note), indented by depth.
    pub fn publication_text(&self, post: &Post, spec: &PublicationSpec) -> String {
        let lines = spec.entries.iter().filter_map(|entry| {
            let words = match &entry.item {
                EntryItem::Post { id, .. } => {
                    let found = self.post_or_rule(id)?;
                    if found.is_locked() { SEALED.to_string() } else { opening_words(&found.content) }
                }
                EntryItem::Separator => SEPARATOR.to_string(),
                EntryItem::Note { text } => opening_words(text),
            };
            Some(format!("{}- {words}", "  ".repeat(usize::from(entry.depth))))
        });
        let contents: Vec<String> = lines.collect();
        match contents.is_empty() {
            true => post.content.clone(),
            false => format!("{}\n\n{}", post.content, contents.join("\n")),
        }
    }
}
