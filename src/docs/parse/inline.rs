//! Inline content: text, emphasis, code spans, links, images, inline components, entities,
//! escapes and comments.

use super::delims::find_delim;
use super::entities::entity;
use super::jsx::{find_close, tag_at};
use super::lines::code_span;
use super::run::{link_parts, Run};
use super::Parser;
use crate::docs::level::Level;
use crate::docs::rich::Inline;

/// The key of a chord that reads `⌘` on macOS.
const CTRL: &str = "Ctrl";
const COMMAND: &str = "⌘";
const CHORD_SEPARATOR: char = '+';

impl Parser {
    /// The inline content of `text`.
    pub(super) fn inline(&mut self, text: &str) -> Vec<Inline> {
        let mut run = Run::default();
        let mut pos = 0;
        while let Some(c) = text[pos..].chars().next() {
            pos = self.special(text, pos, c, &mut run).unwrap_or_else(|| {
                let next = pos + c.len_utf8();
                run.push_text(&text[pos..next]);
                next
            });
        }
        run.finish()
    }

    /// Reads whatever special construct starts at `pos`; `None` when `c` is plain text.
    fn special(&mut self, text: &str, pos: usize, c: char, run: &mut Run) -> Option<usize> {
        match c {
            '\\' => run.escape(text, pos),
            '`' => {
                let (code, end) = code_span(text, pos)?;
                run.push(Inline::Code(code));
                Some(end)
            }
            '\n' => Some(run.line_end(text, pos)),
            '*' | '_' | '~' => self.emphasis(text, pos, c, run),
            '!' if text[pos + 1..].starts_with('[') => {
                let (label, src, end) = link_parts(text, pos + 1)?;
                run.push(Inline::Image { src, alt: label.to_string() });
                Some(end)
            }
            '[' => {
                let (label, href, end) = link_parts(text, pos)?;
                let children = self.inline(label);
                run.push(Inline::Link { href, children });
                Some(end)
            }
            '<' => self.element(text, pos, run),
            '{' => run.expression(text, pos),
            '&' => {
                let (value, length) = entity(&text[pos..])?;
                run.push_text(&value);
                Some(pos + length)
            }
            'h' => run.address(text, pos),
            _ => None,
        }
    }

    /// `**strong**`, `*emphasis*`, `_emphasis_`, `__strong__` and `~~strike~~`.
    fn emphasis(&mut self, text: &str, pos: usize, c: char, run: &mut Run) -> Option<usize> {
        let double = text[pos + 1..].starts_with(c);
        if c == '~' && !double {
            return None;
        }
        let len = 1 + usize::from(double);
        let start = pos + len;
        let end = find_delim(text, pos, start, c, len)?;
        let children = self.inline(&text[start..end]);
        run.push(match (c, double) {
            ('~', _) => Inline::Strike(children),
            (_, true) => Inline::Strong(children),
            (_, false) => Inline::Emphasis(children),
        });
        Some(end + len)
    }

    /// An inline component; an unknown one gives its children (and is noted).
    fn element(&mut self, text: &str, pos: usize, run: &mut Run) -> Option<usize> {
        let tag = tag_at(text, pos)?;
        if tag.closing {
            return Some(tag.end);
        }
        let (content, end) = match tag.self_closing {
            true => (tag.end, tag.end),
            false => find_close(text, tag.end, tag.name).unwrap_or((text.len(), text.len())),
        };
        let inner = &text[tag.end..content];
        match tag.name {
            "br" => run.push(Inline::Break),
            "UiLabel" => run.push(Inline::Label(self.inline(inner))),
            "Kbd" | "kbd" => run.push(Inline::Keys(vec![super::plain(&self.inline(inner))])),
            "Shortcut" => run.push(Inline::Keys(self.chord(&tag.text("keys").unwrap_or_default(), tag.flag("mac").unwrap_or(true)))),
            "LevelBadge" => run.push(Level::badge(tag.text("level"))),
            name => {
                self.note_unknown(name);
                run.extend(self.inline(inner));
            }
        }
        Some(end)
    }

    /// The keys of `chord` on this system (`Ctrl` reads `⌘` on macOS unless `mac` is off).
    fn chord(&self, chord: &str, mac: bool) -> Vec<String> {
        let swap = self.mac && mac;
        chord.split(CHORD_SEPARATOR).map(|key| if swap && key == CTRL { COMMAND.to_string() } else { key.to_string() }).collect()
    }
}
