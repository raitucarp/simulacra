//! The token being typed at the caret: `@` and `#` start one at the beginning of a word, `[[`
//! anywhere on the line until it is closed.

use crate::domain::post::{HASHTAG_SIGIL, MENTION_SIGIL, WIKILINK_CLOSE, WIKILINK_OPEN};
use std::ops::Range;

/// The longest link query still read as one; past it `[[` is taken as plain text.
const MAX_LINK_QUERY: usize = 80;
/// What a picked token is followed by, so the next word can be typed straight away.
const AFTER_TOKEN: char = ' ';

/// What the token being typed is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TriggerKind {
    /// `@handle`: an agent.
    Mention,
    /// `#tag`.
    Hashtag,
    /// `[[post_id]]`: another post.
    Link,
}

/// The token being typed: what it is for, the text a pick replaces and what is typed after
/// its sigil.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Trigger {
    pub kind: TriggerKind,
    /// From the sigil (or `[[`) to the end of the word under the caret, and a `]]` right after
    /// it for a link.
    pub range: Range<usize>,
    /// What is typed between the sigil and the caret.
    pub query: String,
}

/// The token being typed at byte `cursor` of `text`, if any.
pub fn trigger_at(text: &str, cursor: usize) -> Option<Trigger> {
    if cursor > text.len() || !text.is_char_boundary(cursor) {
        return None;
    }
    let before = &text[..cursor];
    let line_start = before.rfind('\n').map_or(0, |at| at + 1);
    let line = &before[line_start..];
    let after = &text[cursor..];
    link_trigger(line, line_start, after).or_else(|| word_trigger(line, line_start, after))
}

/// The replacement for `trigger` that puts `insert` in its place: the byte range to replace and
/// the text to put there (followed by a space unless one already follows).
pub fn completion(text: &str, trigger: &Trigger, insert: &str) -> (Range<usize>, String) {
    let end = trigger.range.end.min(text.len());
    let spaced = text[end..].starts_with(char::is_whitespace);
    let replacement = if spaced { insert.to_string() } else { format!("{insert}{AFTER_TOKEN}") };
    (trigger.range.start..end, replacement)
}

/// `[[query` still open on the caret's line.
fn link_trigger(line: &str, line_start: usize, after: &str) -> Option<Trigger> {
    let open = line.rfind(WIKILINK_OPEN)?;
    let query = &line[open + WIKILINK_OPEN.len()..];
    if query.contains(['[', ']']) || query.len() > MAX_LINK_QUERY {
        return None;
    }
    let closing = if after.starts_with(WIKILINK_CLOSE) { WIKILINK_CLOSE.len() } else { 0 };
    let end = line_start + line.len() + closing;
    Some(Trigger { kind: TriggerKind::Link, range: line_start + open..end, query: query.trim_start().to_string() })
}

/// `@query` or `#query` starting a word and running up to the caret.
fn word_trigger(line: &str, line_start: usize, after: &str) -> Option<Trigger> {
    let word_start = line.char_indices().rev().find(|(_, c)| !is_word_char(*c)).map_or(0, |(at, c)| at + c.len_utf8());
    let (sigil_at, sigil) = line[..word_start].char_indices().next_back()?;
    let kind = match sigil {
        MENTION_SIGIL => TriggerKind::Mention,
        HASHTAG_SIGIL => TriggerKind::Hashtag,
        _ => return None,
    };
    if !line[..sigil_at].chars().next_back().is_none_or(opens_word) {
        return None;
    }
    let rest = after.char_indices().find(|(_, c)| !is_word_char(*c)).map_or(after.len(), |(at, _)| at);
    let end = line_start + line.len() + rest;
    Some(Trigger { kind, range: line_start + sigil_at..end, query: line[word_start..].to_string() })
}

/// Characters a handle or a tag is typed with.
pub(super) fn is_word_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_' || c == '-'
}

/// Characters after which a sigil starts a new token (`a@b` is an address, `##` a heading).
pub(super) fn opens_word(c: char) -> bool {
    c.is_whitespace() || matches!(c, '(' | '"' | '\'' | '“' | '‘' | '*' | '_' | '|' | '~' | '«')
}
