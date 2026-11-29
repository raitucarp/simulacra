//! Lists: bullets, numbers and task items, with whatever their items hold.

use super::lines::{dedent_by, indent_of, line_at, Fence};
use super::parts::Node;
use super::Parser;
use crate::docs::model::{Block, ListItem};

/// Most digits of a list number.
const MAX_DIGITS: usize = 9;
/// Least indentation, past the marker's own, of a line that belongs to an item.
const MIN_CONTENT_INDENT: usize = 2;
/// Length of a task box (`[ ]`).
const TASK_LEN: usize = 3;

/// The marker starting a list item.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Marker {
    /// The number of an ordered item.
    pub number: Option<usize>,
    indent: usize,
    /// Columns before the item's content.
    width: usize,
}

impl Marker {
    /// Whether the item may end a paragraph (a number must start at one).
    pub fn interrupts(&self) -> bool {
        self.number.is_none_or(|number| number == 1)
    }

    fn continues(&self, next: &Marker) -> bool {
        self.number.is_some() == next.number.is_some() && next.indent < self.indent + self.width
    }
}

/// The list marker `line` starts with.
pub fn marker(line: &str) -> Option<Marker> {
    let indent = indent_of(line);
    let body = &line[indent..];
    let digits = body.bytes().take_while(u8::is_ascii_digit).count();
    let (number, len) = match digits {
        0 => (None, usize::from(body.starts_with(['-', '*', '+']))),
        1..=MAX_DIGITS if body[digits..].starts_with(['.', ')']) => (body[..digits].parse().ok(), digits + 1),
        _ => (None, 0),
    };
    let rest = body.get(len..).filter(|_| len > 0)?;
    if rest.is_empty() {
        return Some(Marker { number, indent, width: len + 1 });
    }
    let spaces = indent_of(rest);
    (spaces > 0).then_some(Marker { number, indent, width: len + spaces })
}

impl Parser {
    /// Reads the list starting at `pos`.
    pub(super) fn list(&mut self, src: &str, pos: usize, out: &mut Vec<Node>) -> usize {
        let Some(first) = marker(line_at(src, pos).0) else { return line_at(src, pos).1 };
        let mut items = Vec::new();
        let mut end = pos;
        while let Some((at, found)) = next_item(src, end).filter(|(_, found)| first.continues(found)) {
            let (text, after) = item_text(src, at, &found);
            items.push(self.item(&text));
            end = after;
        }
        out.push(Block::List { ordered: first.number, items }.into());
        end
    }

    fn item(&mut self, text: &str) -> ListItem {
        let task = match text.get(..TASK_LEN) {
            Some("[ ]") => Some(false),
            Some("[x]" | "[X]") => Some(true),
            _ => None,
        };
        let body = if task.is_some() { text[TASK_LEN..].trim_start() } else { text };
        ListItem { task, blocks: self.blocks(body) }
    }
}

/// The list item on the next line that is not blank, and where that line starts.
fn next_item(src: &str, pos: usize) -> Option<(usize, Marker)> {
    let mut at = pos;
    while at < src.len() {
        let (line, next) = line_at(src, at);
        if !line.trim().is_empty() {
            return marker(line).map(|found| (at, found));
        }
        at = next;
    }
    None
}

/// The content of the item at `pos`, dedented, and the position after its last line.
fn item_text(src: &str, pos: usize, marker: &Marker) -> (String, usize) {
    let content = marker.indent + marker.width;
    let least = content.min(marker.indent + MIN_CONTENT_INDENT);
    let (line, next) = line_at(src, pos);
    let mut text = line.get(content..).unwrap_or_default().to_string();
    let (mut at, mut end, mut blank) = (next, next, false);
    while at < src.len() {
        let (line, next) = line_at(src, at);
        if line.trim().is_empty() {
            (at, blank) = (next, true);
            continue;
        }
        let inside = indent_of(line) >= least;
        if !inside && (blank || starts_block(line)) {
            break;
        }
        let taken = Fence::open(line).filter(|_| inside).map_or(next, |fence| fence.end(src, at));
        text.push_str(if blank { "\n\n" } else { "\n" });
        text.push_str(&dedent_by(src[at..taken].trim_end_matches('\n'), content));
        (at, end, blank) = (taken, taken, false);
    }
    (text, end)
}

/// Whether `line` cannot be a lazy continuation of a paragraph.
fn starts_block(line: &str) -> bool {
    let body = line.trim_start();
    marker(line).is_some() || Fence::open(line).is_some() || body.starts_with(['#', '>', '<', '|'])
}
