//! The finished tokens of a draft, by byte range: mentions, hashtags and closed wikilinks, as
//! the feed will show them. Code (`` `…` `` and fenced blocks) holds none.

use super::trigger::{opens_word, TriggerKind};
use crate::domain::post::{HASHTAG_SIGIL, MENTION_SIGIL, WIKILINK_CLOSE, WIKILINK_OPEN};
use crate::domain::post::is_trailing_punctuation;
use std::ops::Range;

/// Delimits inline code and, three of them, code fences.
const CODE_TICK: char = '`';
const FENCE: &str = "```";
/// Characters that end a hashtag, as the post tokenizer has it: marks, escapes and brackets.
const TAG_STOPS: [char; 6] = ['*', '|', '`', '\\', '[', ']'];

/// One finished token: where it is, what it is and what it names (the handle, the tag or the
/// link target, without sigils or brackets).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LiveSpan {
    pub range: Range<usize>,
    pub kind: TriggerKind,
    pub target: String,
}

/// Every finished token of `text`, in order.
pub fn live_spans(text: &str) -> Vec<LiveSpan> {
    let mut spans = Vec::new();
    let mut at = 0;
    while at < text.len() {
        let rest = &text[at..];
        let Some(c) = rest.chars().next() else { break };
        let prev = text[..at].chars().next_back();
        let found = match c {
            CODE_TICK => {
                at = skip_code(text, at);
                continue;
            }
            '[' => link_span(text, at),
            MENTION_SIGIL | HASHTAG_SIGIL if prev.is_none_or(opens_word) => word_span(text, at, c),
            _ => None,
        };
        match found {
            Some(span) => {
                at = span.range.end;
                spans.push(span);
            }
            None => at += c.len_utf8(),
        }
    }
    spans
}

/// The finished tokens none of the `carets` sits inside or right after: the word being typed
/// stays plain text until it is left.
pub fn settled_spans(text: &str, carets: &[usize]) -> Vec<LiveSpan> {
    live_spans(text).into_iter().filter(|span| !carets.iter().any(|&caret| span.range.start < caret && caret <= span.range.end)).collect()
}

/// Where the code starting with the backtick at `at` ends (the text end when unclosed).
fn skip_code(text: &str, at: usize) -> usize {
    let delimiter = if text[at..].starts_with(FENCE) { FENCE } else { "`" };
    let body = at + delimiter.len();
    text[body..].find(delimiter).map_or(text.len(), |end| body + end + delimiter.len())
}

/// A `[[target]]` closed on its line.
fn link_span(text: &str, at: usize) -> Option<LiveSpan> {
    let inner_start = at + WIKILINK_OPEN.len();
    if !text[at..].starts_with(WIKILINK_OPEN) {
        return None;
    }
    let line_end = text[inner_start..].find('\n').map_or(text.len(), |end| inner_start + end);
    let close = text[inner_start..line_end].find(WIKILINK_CLOSE)? + inner_start;
    let target = text[inner_start..close].trim();
    if target.is_empty() || target.contains('[') {
        return None;
    }
    Some(LiveSpan { range: at..close + WIKILINK_CLOSE.len(), kind: TriggerKind::Link, target: target.to_string() })
}

/// `@handle` (letters, digits, `_`) or `#tag` (up to whitespace, marks or punctuation).
fn word_span(text: &str, at: usize, sigil: char) -> Option<LiveSpan> {
    let body = at + sigil.len_utf8();
    let continues: fn(char) -> bool = match sigil {
        MENTION_SIGIL => |c| c.is_alphanumeric() || c == '_',
        _ => |c| !c.is_whitespace() && !TAG_STOPS.contains(&c) && !is_trailing_punctuation(c) && c != HASHTAG_SIGIL,
    };
    let mut end = text[body..].char_indices().find(|(_, c)| !continues(*c)).map_or(text.len(), |(len, _)| body + len);
    if sigil == HASHTAG_SIGIL {
        end = body + tag_without_doubled_underscore(&text[body..end]);
    }
    let target = text[body..end].trim_end_matches(['_', '-']);
    if target.is_empty() {
        return None;
    }
    let kind = if sigil == MENTION_SIGIL { TriggerKind::Mention } else { TriggerKind::Hashtag };
    Some(LiveSpan { range: at..body + target.len(), kind, target: target.to_string() })
}

/// A doubled underscore is an underline delimiter, so it ends a tag.
fn tag_without_doubled_underscore(tag: &str) -> usize {
    tag.find("__").unwrap_or(tag.len())
}
