//! Block structure: what starts on a line, and how far it goes.

use super::jsx::tag_at;
use super::lines::{indent_of, line_at, Fence};
use super::list::marker;
use super::parts::{settle, Node};
use super::{table, Parser};
use crate::docs::model::Block;
use crate::docs::rich::{Inline, Rich};

const MAX_LEVEL: usize = 6;
/// Shortest thematic break.
const RULE_LEN: usize = 3;
const COMMENT: [&str; 2] = ["{/*", "*/}"];
/// Components that are always part of a line of text.
const INLINE_COMPONENTS: [&str; 5] = ["UiLabel", "Kbd", "Shortcut", "kbd", "br"];

impl Parser {
    /// The blocks of `src`.
    pub(super) fn blocks(&mut self, src: &str) -> Vec<Block> {
        settle(self.nodes(src))
    }

    /// The blocks of `src`, with the parts (steps, cards, tabs…) its components are made of.
    pub(super) fn nodes(&mut self, src: &str) -> Vec<Node> {
        let mut out = Vec::new();
        let mut pos = 0;
        while pos < src.len() {
            let (line, next) = line_at(src, pos);
            pos = if line.trim().is_empty() { next } else { self.node(src, pos, &mut out) };
        }
        out
    }

    /// Reads the block starting on the line at `pos`; returns where the next one starts.
    fn node(&mut self, src: &str, pos: usize, out: &mut Vec<Node>) -> usize {
        let (line, next) = line_at(src, pos);
        let body = line.trim_start();
        if let Some(fence) = Fence::open(line) {
            let (code, end) = fence.read(src, pos);
            out.push(Block::Code { lang: fence.lang, code }.into());
            return end;
        }
        if let Some((level, text)) = heading(body) {
            let text = self.rich(text);
            let anchor = self.anchor(&text.plain());
            out.push(Block::Heading { level, anchor, text }.into());
            return next;
        }
        if body.starts_with(COMMENT[0]) {
            return src[pos..].find(COMMENT[1]).map_or(src.len(), |at| pos + at + COMMENT[1].len());
        }
        if is_rule(body) {
            out.push(Block::Rule.into());
            return next;
        }
        if body.starts_with('>') {
            let (inner, end) = quoted(src, pos);
            out.push(Block::Quote(self.blocks(&inner)).into());
            return end;
        }
        if marker(line).is_some() {
            return self.list(src, pos, out);
        }
        if let Some(end) = self.table(src, pos, out) {
            return end;
        }
        if let Some(at) = flow_tag(line, pos) {
            return self.component(src, at, out);
        }
        self.paragraph(src, pos, out)
    }

    /// A paragraph: every line up to a blank one or the start of another block.
    fn paragraph(&mut self, src: &str, pos: usize, out: &mut Vec<Node>) -> usize {
        let mut end = line_at(src, pos).1;
        while end < src.len() {
            let (line, next) = line_at(src, end);
            if line.trim().is_empty() || interrupts(line) {
                break;
            }
            end = next;
        }
        let text = src[pos..end].lines().map(str::trim_start).collect::<Vec<_>>().join("\n");
        let inlines = self.inline(text.trim());
        out.push(match inlines.as_slice() {
            [] => return end,
            [Inline::Image { src, alt }] => Block::Image { src: src.clone(), alt: alt.clone() }.into(),
            inlines => Block::Paragraph(Rich::of(inlines)).into(),
        });
        end
    }

    /// The table starting at `pos`, if its second line is a delimiter row.
    fn table(&mut self, src: &str, pos: usize, out: &mut Vec<Node>) -> Option<usize> {
        let (raw, end) = table::read(src, pos)?;
        let table = table::build(raw, |cell| self.rich(cell));
        out.push(Block::Table(table).into());
        Some(end)
    }
}

/// `## Title` as its level and text (a closing run of `#` dropped).
fn heading(body: &str) -> Option<(u8, &str)> {
    let level = body.bytes().take_while(|b| *b == b'#').count();
    let text = body.get(level..)?;
    if level == 0 || level > MAX_LEVEL || !(text.is_empty() || text.starts_with(' ')) {
        return None;
    }
    Some((level as u8, text.trim().trim_end_matches('#').trim_end()))
}

fn is_rule(body: &str) -> bool {
    let marks: String = body.chars().filter(|c| !c.is_whitespace()).collect();
    marks.len() >= RULE_LEN && ['-', '*', '_'].iter().any(|mark| marks.chars().all(|c| c == *mark))
}

/// The text inside the quote starting at `pos`, and where it ends.
fn quoted(src: &str, pos: usize) -> (String, usize) {
    let mut lines = Vec::new();
    let mut at = pos;
    while at < src.len() {
        let (line, next) = line_at(src, at);
        let Some(rest) = line.trim_start().strip_prefix('>') else { break };
        lines.push(rest.strip_prefix(' ').unwrap_or(rest));
        at = next;
    }
    (lines.join("\n"), at)
}

/// Where the component starting the line is, unless the line is text that begins with one.
fn flow_tag(line: &str, pos: usize) -> Option<usize> {
    let at = indent_of(line);
    let tag = tag_at_line(line, at)?;
    (!INLINE_COMPONENTS.contains(&tag)).then_some(pos + at)
}

/// The name of the tag starting at `at` of `line` (a tag may go on over the next lines).
fn tag_at_line(line: &str, at: usize) -> Option<&str> {
    let rest = line[at..].strip_prefix('<')?;
    let rest = rest.strip_prefix('/').unwrap_or(rest);
    let name = &rest[..rest.find(|c: char| !c.is_alphanumeric()).unwrap_or(rest.len())];
    (name.starts_with(char::is_uppercase) || tag_at(line, at).is_some()).then_some(name).filter(|name| !name.is_empty())
}

/// Whether `line` starts a block that ends the paragraph before it.
fn interrupts(line: &str) -> bool {
    let body = line.trim_start();
    Fence::open(line).is_some() || heading(body).is_some() || body.starts_with('>') || marker(line).is_some_and(|m| m.interrupts()) || flow_tag(line, 0).is_some()
}
