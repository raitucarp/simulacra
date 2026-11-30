//! The inlines read so far, and the constructs that only add to them: escapes, line ends,
//! expressions and bare addresses.

use super::delims::{find_bracket, link_target};
use crate::docs::rich::Inline;

const HARD_BREAK_SPACES: &str = "  ";
const SCHEMES: [&str; 2] = ["https://", "http://"];
const QUOTES: [char; 3] = ['"', '\'', '`'];
/// Characters a bare address never ends with.
const ADDRESS_TAIL: [char; 8] = ['.', ',', ';', ':', '!', '?', ')', '"'];
/// Characters that end a bare address.
const ADDRESS_END: [char; 4] = ['<', '>', '|', '…'];

/// Inlines and the text not yet turned into one.
#[derive(Default)]
pub(super) struct Run {
    out: Vec<Inline>,
    text: String,
}

impl Run {
    pub fn push(&mut self, inline: Inline) {
        self.settle();
        self.out.push(inline);
    }

    pub fn push_text(&mut self, text: &str) {
        self.text.push_str(text);
    }

    /// Adds `inlines`, joining text to the text before it.
    pub fn extend(&mut self, inlines: Vec<Inline>) {
        for inline in inlines {
            match inline {
                Inline::Text(text) => self.text.push_str(&text),
                other => self.push(other),
            }
        }
    }

    pub fn finish(mut self) -> Vec<Inline> {
        self.settle();
        self.out
    }

    fn settle(&mut self) {
        if !self.text.is_empty() {
            self.out.push(Inline::Text(std::mem::take(&mut self.text)));
        }
    }

    /// A backslash before punctuation writes it literally; before a line end it breaks the line.
    pub fn escape(&mut self, text: &str, pos: usize) -> Option<usize> {
        let next = text[pos + 1..].chars().next()?;
        match next {
            '\n' => self.push(Inline::Break),
            c if c.is_ascii_punctuation() => self.text.push(c),
            _ => return None,
        }
        Some(pos + 1 + next.len_utf8())
    }

    /// A line end inside a paragraph: a break after two spaces, a space otherwise.
    pub fn line_end(&mut self, text: &str, pos: usize) -> usize {
        let hard = self.text.ends_with(HARD_BREAK_SPACES);
        self.text.truncate(self.text.trim_end_matches(' ').len());
        match hard {
            true => self.push(Inline::Break),
            false => self.text.push(' '),
        }
        let rest = &text[pos + 1..];
        pos + 1 + (rest.len() - rest.trim_start_matches(' ').len())
    }

    /// `{…}`: a string gives its text, a comment or anything else nothing.
    pub fn expression(&mut self, text: &str, pos: usize) -> Option<usize> {
        let end = pos + text[pos..].find('}')?;
        let inner = text[pos + 1..end].trim();
        if let Some(value) = QUOTES.iter().find_map(|quote| inner.strip_prefix(*quote)?.strip_suffix(*quote)) {
            self.text.push_str(value);
        }
        Some(end + 1)
    }

    /// A web address written bare.
    pub fn address(&mut self, text: &str, pos: usize) -> Option<usize> {
        let rest = &text[pos..];
        let starts_word = !text[..pos].ends_with(char::is_alphanumeric);
        if !starts_word || !SCHEMES.iter().any(|scheme| rest.starts_with(scheme)) {
            return None;
        }
        let len = rest.find(|c: char| c.is_whitespace() || ADDRESS_END.contains(&c)).unwrap_or(rest.len());
        let url = rest[..len].trim_end_matches(ADDRESS_TAIL);
        self.push(Inline::Link { href: url.to_string(), children: vec![Inline::Text(url.to_string())] });
        Some(pos + url.len())
    }
}

/// The label, target and end of the link whose `[` is at `pos`.
pub(super) fn link_parts(text: &str, pos: usize) -> Option<(&str, String, usize)> {
    let close = find_bracket(text, pos)?;
    let (href, end) = link_target(text, close + 1)?;
    Some((&text[pos + 1..close], href, end))
}
