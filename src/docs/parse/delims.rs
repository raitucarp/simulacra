//! Where an emphasis run or a link ends. Code, escapes and tags are skipped over.

use super::jsx::tag_at;
use super::lines::skip_code_span;

/// Position after whatever opaque construct starts at `pos` (an escape, a code span, a tag),
/// or after the character there.
fn step(text: &str, pos: usize) -> usize {
    let rest = &text[pos..];
    match rest.chars().next() {
        Some('\\') => pos + 1 + rest[1..].chars().next().map_or(0, char::len_utf8),
        Some('`') => skip_code_span(text, pos),
        Some('<') => tag_at(text, pos).map_or(pos + 1, |tag| tag.end),
        Some(c) => pos + c.len_utf8(),
        None => text.len(),
    }
}

/// Length of the run of `c` at `pos`.
fn run_len(text: &str, pos: usize, c: char) -> usize {
    text[pos..].chars().take_while(|found| *found == c).count()
}

/// The closing run of `len` `c`s for the one at `open` (content from `start`): the opening run
/// must be followed by text and the closing one preceded by it; `_` never works inside a word.
pub fn find_delim(text: &str, open: usize, start: usize, c: char, len: usize) -> Option<usize> {
    let opens = text[start..].chars().next().is_some_and(|next| !next.is_whitespace());
    let in_word = c == '_' && text[..open].ends_with(char::is_alphanumeric);
    if !opens || in_word {
        return None;
    }
    let mut pos = start;
    while pos < text.len() {
        if !text[pos..].starts_with(c) {
            pos = step(text, pos);
            continue;
        }
        let run = run_len(text, pos, c);
        if closes(text, start, pos, run, c, len) {
            // `***` closing both: the inner mark takes the first of the run.
            return Some(if run > len && len == 2 { pos + run - len } else { pos });
        }
        pos += run;
    }
    None
}

/// Whether the run of `run` `c`s at `pos` can close a mark of `len` opened before `start`.
fn closes(text: &str, start: usize, pos: usize, run: usize, c: char, len: usize) -> bool {
    let after_text = pos > start && !text[..pos].ends_with(char::is_whitespace);
    let word_after = c == '_' && text[pos + run..].starts_with(char::is_alphanumeric);
    let fits = run == len || run == 3;
    after_text && !word_after && fits
}

/// The `]` closing the `[` at `open`.
pub fn find_bracket(text: &str, open: usize) -> Option<usize> {
    let mut depth = 0usize;
    let mut pos = open + 1;
    while pos < text.len() {
        match text.as_bytes()[pos] {
            b'[' => depth += 1,
            b']' if depth == 0 => return Some(pos),
            b']' => depth -= 1,
            _ => {}
        }
        pos = step(text, pos);
    }
    None
}

/// The `(target "title")` at `at`: the target and the position after it.
pub fn link_target(text: &str, at: usize) -> Option<(String, usize)> {
    let rest = text.get(at..)?.strip_prefix('(')?;
    let mut depth = 0usize;
    let close = rest.char_indices().find_map(|(index, c)| match c {
        '(' => {
            depth += 1;
            None
        }
        ')' if depth == 0 => Some(index),
        ')' => {
            depth -= 1;
            None
        }
        _ => None,
    })?;
    let href = rest[..close].split_whitespace().next().unwrap_or_default();
    Some((href.trim_start_matches('<').trim_end_matches('>').to_string(), at + close + 2))
}
