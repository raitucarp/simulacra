//! "Split this line" (T3): a free compose line longer than the per-post limit becomes several
//! lines, cut by [`split_into_thread`] on sentence and word boundaries, each keeping the
//! line's indentation and bullet so the pieces stay where the line was in the tree. The same
//! cut serves the atomic-note split (U-06): one line per claim, inside the one editor.

use super::lines::strip_bullet;
use crate::domain::split_into_thread;

/// The indentation and bullet (`  - `) that start `line`, and its text.
fn prefix_and_text(line: &str) -> (String, &str) {
    let trimmed = line.trim_start_matches([' ', '\t']);
    let indent = &line[..line.len() - trimmed.len()];
    match (strip_bullet(trimmed.trim_end()), trimmed.chars().next()) {
        (Some(text), Some(marker)) => (format!("{indent}{marker} "), text),
        _ => (indent.to_string(), trimmed.trim_end()),
    }
}

/// `text` with raw line `line` cut into pieces of at most `limit` characters, one line each;
/// unchanged when there is no such line or it already fits.
pub fn split_line(text: &str, line: usize, limit: usize) -> String {
    split_line_with(text, line, |words| split_into_thread(words, limit))
}

/// `text` with raw line `line` replaced by the pieces `cut` makes of its words, one line each
/// under the line's indentation and bullet; unchanged when there is no such line or `cut`
/// leaves it whole.
pub fn split_line_with(text: &str, line: usize, cut: impl FnOnce(&str) -> Vec<String>) -> String {
    let mut lines: Vec<String> = text.split('\n').map(str::to_string).collect();
    let Some(raw) = lines.get(line).cloned() else { return text.to_string() };
    let (body, ending) = raw.strip_suffix('\r').map_or((raw.as_str(), ""), |body| (body, "\r"));
    let (prefix, words) = prefix_and_text(body);
    let pieces = cut(words);
    if pieces.len() < 2 {
        return text.to_string();
    }
    let replaced: Vec<String> = pieces.into_iter().map(|piece| format!("{prefix}{piece}{ending}")).collect();
    lines.splice(line..=line, replaced);
    lines.join("\n")
}

/// The words of raw line `line` (no indentation or bullet), and the line's index, for the line
/// holding byte offset `at` of `text`.
pub fn line_at(text: &str, at: usize) -> (usize, String) {
    let at = (0..=at.min(text.len())).rev().find(|at| text.is_char_boundary(*at)).unwrap_or(0);
    let line = text[..at].matches('\n').count();
    let raw = text.split('\n').nth(line).unwrap_or_default();
    (line, prefix_and_text(raw.strip_suffix('\r').unwrap_or(raw)).1.to_string())
}
