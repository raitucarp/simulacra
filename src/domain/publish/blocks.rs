//! A post's text as blocks: paragraphs, headings, quotes (`> `), lists (`- `, `* `, `1. `) and
//! fenced code. Inline marks stay in the text; each writer renders them ([`super::inline`]).

/// One block of a piece.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Block {
    Paragraph(String),
    Heading(String),
    /// A quotation, with whom it is by.
    Quote { text: String, by: Option<String> },
    List { ordered: bool, items: Vec<String> },
    Code { lang: String, text: String },
    Image { src: String, alt: String },
    /// A link the post embeds.
    Embed { url: String },
}

const FENCE: &str = "```";

fn list_item(line: &str) -> Option<(bool, &str)> {
    if let Some(rest) = line.strip_prefix("- ").or_else(|| line.strip_prefix("* ")) {
        return Some((false, rest));
    }
    let digits = line.chars().take_while(char::is_ascii_digit).count();
    (digits > 0).then(|| line[digits..].strip_prefix(". ")).flatten().map(|rest| (true, rest))
}

type Lines<'a> = std::iter::Peekable<std::str::Lines<'a>>;

/// A fenced code block whose opening fence said `lang`, read up to its closing fence.
fn fenced(lines: &mut Lines<'_>, lang: &str) -> Block {
    let mut code = Vec::new();
    for inner in lines.by_ref() {
        if inner.trim_start().starts_with(FENCE) {
            break;
        }
        code.push(inner);
    }
    Block::Code { lang: lang.trim().to_string(), text: code.join("\n") }
}

/// A quotation starting with `first`, with the `>` lines right after it.
fn quotation(lines: &mut Lines<'_>, first: &str) -> Block {
    let mut quote = vec![first.trim_start().to_string()];
    while let Some(more) = lines.peek().and_then(|l| l.trim_start().strip_prefix('>')) {
        quote.push(more.trim_start().to_string());
        lines.next();
    }
    Block::Quote { text: quote.join("\n"), by: None }
}

/// A list starting with `first`, with the items right after it.
fn list(lines: &mut Lines<'_>, ordered: bool, first: &str) -> Block {
    let mut items = vec![first.to_string()];
    while let Some((_, more)) = lines.peek().and_then(|l| list_item(l.trim())).filter(|(kind, _)| *kind == ordered) {
        items.push(more.to_string());
        lines.next();
    }
    Block::List { ordered, items }
}

fn is_heading(line: &str) -> bool {
    line.starts_with('#') && line.trim_start_matches('#').starts_with(' ')
}

/// The blocks of `text`.
pub fn blocks_of(text: &str) -> Vec<Block> {
    let (mut blocks, mut paragraph, mut lines) = (Vec::new(), Vec::new(), text.lines().peekable());
    while let Some(raw) = lines.next() {
        let line = raw.trim();
        let block = if let Some(lang) = line.strip_prefix(FENCE) {
            Some(fenced(&mut lines, lang))
        } else if is_heading(line) {
            Some(Block::Heading(line.trim_start_matches('#').trim().to_string()))
        } else if let Some(first) = line.strip_prefix('>') {
            Some(quotation(&mut lines, first))
        } else if let Some((ordered, first)) = list_item(line) {
            Some(list(&mut lines, ordered, first))
        } else {
            None
        };
        if block.is_some() || line.is_empty() {
            if !paragraph.is_empty() {
                blocks.push(Block::Paragraph(std::mem::take(&mut paragraph).join("\n")));
            }
            blocks.extend(block);
        } else {
            paragraph.push(line);
        }
    }
    if !paragraph.is_empty() {
        blocks.push(Block::Paragraph(paragraph.join("\n")));
    }
    blocks
}
