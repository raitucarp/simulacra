//! Pieces and blocks as HTML (well formed, so the EPUB's XHTML can share it). Where a picture
//! points is up to the writer: `src` maps a picture's path to its link, or `None` to show only
//! its words.

use super::super::blocks::Block;
use super::super::book::{Book, Footnote, Piece, PieceKind};
use super::super::inline::{escape, to_html};
use super::super::template::Style;
use super::common::{body, day, heading, shows_title};

/// Maps a picture's path to where the page finds it.
pub(super) type Src<'a> = &'a dyn Fn(&str) -> Option<String>;

fn figure(src: Option<String>, alt: &str) -> String {
    let caption = if alt.is_empty() { String::new() } else { format!("<figcaption>{}</figcaption>", escape(alt)) };
    match src {
        Some(src) => format!("<figure><img src=\"{}\" alt=\"{}\" />{caption}</figure>", escape(&src), escape(alt)),
        None => format!("<figure class=\"missing\">{caption}</figure>"),
    }
}

/// One block.
pub(super) fn block(block: &Block, src: Src<'_>) -> String {
    match block {
        Block::Paragraph(text) => format!("<p>{}</p>", to_html(text)),
        Block::Heading(text) => format!("<h5>{}</h5>", to_html(text)),
        Block::Quote { text, by } => {
            let cite = by.as_ref().map(|by| format!("<cite>— {}</cite>", escape(by))).unwrap_or_default();
            format!("<blockquote><p>{}</p>{cite}</blockquote>", to_html(text))
        }
        Block::List { ordered, items } => {
            let tag = if *ordered { "ol" } else { "ul" };
            let items: String = items.iter().map(|item| format!("<li>{}</li>", to_html(item))).collect();
            format!("<{tag}>{items}</{tag}>")
        }
        Block::Code { lang, text } => {
            let class = if lang.is_empty() { String::new() } else { format!(" class=\"language-{}\"", escape(lang)) };
            format!("<pre><code{class}>{}</code></pre>", escape(text))
        }
        Block::Image { src: path, alt } => figure(src(path), alt),
        Block::Embed { url } => format!("<a class=\"embed\" href=\"{0}\">{0}</a>", escape(url)),
    }
}

fn blocks(list: &[Block], src: Src<'_>) -> String {
    list.iter().map(|b| block(b, src) + "\n").collect()
}

fn notes(notes: &[Footnote]) -> String {
    if notes.is_empty() {
        return String::new();
    }
    let item = |note: &Footnote| {
        let by = if note.author.is_empty() { String::new() } else { format!(" <span class=\"by\">({})</span>", escape(&note.author)) };
        format!("<li value=\"{0}\" id=\"note-{0}\"><q>{1}</q> — {2}{by}</li>\n", note.number, escape(&note.quote), to_html(&note.text))
    };
    format!("<ol class=\"notes\">\n{}</ol>\n", notes.iter().map(item).collect::<String>())
}

/// The heading level of a piece: `h2` at the top, one deeper per level.
fn level(piece: &Piece) -> usize {
    (usize::from(piece.depth) + 2).min(4)
}

fn byline(piece: &Piece, style: Style) -> String {
    let author = (style.bylines && !piece.author.is_empty()).then(|| format!("<p class=\"byline\">{}</p>\n", escape(&piece.author)));
    let date = piece.at.filter(|_| style.dates).map(|at| format!("<p class=\"date\"><time datetime=\"{0}\">{0}</time></p>\n", day(at)));
    format!("{}{}", author.unwrap_or_default(), date.unwrap_or_default())
}

/// One piece; `at` is its place in the book (its anchor, `piece-<at>`).
pub(super) fn piece(piece: &Piece, at: usize, style: Style, src: Src<'_>) -> String {
    let role = piece.role.key();
    match piece.kind {
        PieceKind::Separator => "<hr class=\"separator\" />\n".to_string(),
        PieceKind::Note if !shows_title(piece) => format!("<aside class=\"interlude role-{role}\" id=\"piece-{at}\">\n{}</aside>\n", blocks(&piece.blocks, src)),
        PieceKind::Note | PieceKind::Post => {
            let title = if shows_title(piece) { format!("<h{0}>{1}</h{0}>\n{2}", level(piece), escape(&heading(piece)), byline(piece, style)) } else { String::new() };
            format!("<section class=\"piece role-{role} depth-{}\" id=\"piece-{at}\">\n{title}{}{}</section>\n", piece.depth, blocks(body(piece), src), notes(&piece.notes))
        }
    }
}

/// The title page: title, subtitle and author.
pub(super) fn title_page(book: &Book) -> String {
    let meta = &book.meta;
    let line = |class: &str, text: &str| if text.is_empty() { String::new() } else { format!("<p class=\"{class}\">{}</p>\n", escape(text)) };
    format!("<header class=\"title-page\">\n<h1>{}</h1>\n{}{}</header>\n", escape(&meta.title), line("subtitle", &meta.subtitle), line("author", &meta.author))
}

/// The contents: each heading piece linked by `href(at)`.
pub(super) fn contents(book: &Book, href: &dyn Fn(usize) -> String) -> String {
    let items: String = book.contents().map(|(at, piece)| format!("<li class=\"depth-{}\"><a href=\"{}\">{}</a></li>\n", piece.depth, escape(&href(at)), escape(&heading(piece)))).collect();
    format!("<nav class=\"contents\">\n<ol>\n{items}</ol>\n</nav>\n")
}

/// The footer: the licence and the version.
pub(super) fn footer(book: &Book) -> String {
    let licence = if book.meta.licence.is_empty() { String::new() } else { format!("{} · ", escape(&book.meta.licence)) };
    format!("<footer>{licence}v{} · {}</footer>\n", book.version, day(book.at))
}
