//! JSX tags inside MDX: one tag with its attributes, and where its closing tag is.

use super::entities::decode;
use super::lines::{line_at, skip_code_span, Fence};

/// Value of an attribute written without one (`defaultOpen`).
const BARE_VALUE: &str = "true";

/// One opening, closing or self-closing tag.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tag<'a> {
    pub name: &'a str,
    /// Attribute names and their text: a string's content, or the source of a `{…}` expression.
    pub attrs: Vec<(&'a str, &'a str)>,
    pub self_closing: bool,
    pub closing: bool,
    /// Position just after the tag's `>`.
    pub end: usize,
}

fn is_name_char(c: char) -> bool {
    c.is_alphanumeric() || matches!(c, '_' | '-' | '.' | ':')
}

/// Length of the name at the start of `text`.
fn name_len(text: &str) -> usize {
    text.find(|c| !is_name_char(c)).unwrap_or(text.len())
}

/// The tag whose `<` is at `at`, if there is one.
pub fn tag_at(src: &str, at: usize) -> Option<Tag<'_>> {
    let rest = src.get(at..)?.strip_prefix('<')?;
    let closing = rest.starts_with('/');
    let start = at + 1 + usize::from(closing);
    let name = &src[start..start + name_len(&src[start..])];
    if !name.starts_with(char::is_alphabetic) {
        return None;
    }
    let mut pos = start + name.len();
    let mut attrs = Vec::new();
    loop {
        pos += src[pos..].len() - src[pos..].trim_start().len();
        let rest = &src[pos..];
        if rest.starts_with("/>") {
            return Some(Tag { name, attrs, self_closing: true, closing, end: pos + 2 });
        }
        if rest.starts_with('>') {
            return Some(Tag { name, attrs, self_closing: false, closing, end: pos + 1 });
        }
        let (key, value, next) = attribute(src, pos)?;
        attrs.push((key, value));
        pos = next;
    }
}

/// The attribute at `pos`: its name, its value and where it ends.
fn attribute(src: &str, pos: usize) -> Option<(&str, &str, usize)> {
    let key = &src[pos..pos + name_len(&src[pos..])];
    if key.is_empty() {
        return None;
    }
    let after = pos + key.len();
    let Some(rest) = src[after..].strip_prefix('=') else { return Some((key, BARE_VALUE, after)) };
    let start = after + 2;
    let close = match rest.chars().next()? {
        quote @ ('"' | '\'') => start + src.get(start..)?.find(quote)?,
        '{' => start + matching_brace(src.get(start..)?)?,
        _ => return None,
    };
    Some((key, &src[start..close], close + 1))
}

/// Position of the `}` closing an expression whose `{` was just read.
fn matching_brace(text: &str) -> Option<usize> {
    let mut depth = 0usize;
    for (at, c) in text.char_indices() {
        match c {
            '{' => depth += 1,
            '}' if depth == 0 => return Some(at),
            '}' => depth -= 1,
            _ => {}
        }
    }
    None
}

impl Tag<'_> {
    /// The text of attribute `key`.
    pub fn text(&self, key: &str) -> Option<String> {
        self.attrs.iter().find(|(name, _)| *name == key).map(|(_, value)| decode(value))
    }

    /// Attribute `key` as a number (`cols={2}`).
    pub fn number(&self, key: &str) -> Option<usize> {
        self.text(key)?.trim().parse().ok()
    }

    /// Whether attribute `key` is written and not `false`.
    pub fn flag(&self, key: &str) -> Option<bool> {
        self.text(key).map(|value| value.trim() != "false")
    }

    /// Attribute `key` as a list of strings (`items={['Windows', 'macOS']}`).
    pub fn list(&self, key: &str) -> Vec<String> {
        let text = self.text(key).unwrap_or_default();
        let inner = text.trim().trim_start_matches('[').trim_end_matches(']');
        inner.split(',').map(|item| item.trim().trim_matches(['"', '\'']).to_string()).filter(|item| !item.is_empty()).collect()
    }
}

/// The end of the content and the position after the closing tag of the element `name` opened
/// before `from`; code is skipped over, so tags shown in code do not count.
pub fn find_close(src: &str, from: usize, name: &str) -> Option<(usize, usize)> {
    let mut pos = from;
    let mut depth = 0usize;
    while pos < src.len() {
        if pos == from || src[..pos].ends_with('\n') {
            if let Some(fence) = Fence::open(line_at(src, pos).0) {
                pos = fence.end(src, pos);
                continue;
            }
        }
        match src.as_bytes()[pos] {
            b'`' => pos = skip_code_span(src, pos),
            b'<' => match tag_at(src, pos) {
                Some(tag) if tag.name == name && tag.closing && depth == 0 => return Some((pos, tag.end)),
                Some(tag) => {
                    if tag.name == name && !tag.self_closing {
                        depth = if tag.closing { depth - 1 } else { depth + 1 };
                    }
                    pos = tag.end;
                }
                None => pos += 1,
            },
            _ => pos += src[pos..].chars().next().map_or(1, char::len_utf8),
        }
    }
    None
}
