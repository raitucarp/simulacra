//! The post marks inside a block (`**bold**`, `*italic*`, `__underline__`, `` `code` ``,
//! `||spoiler||`, `[[wikilinks]]`) rendered as HTML or taken off for plain text.

/// Each mark: its delimiter, HTML tag and class.
const MARKS: [(&str, &str); 5] = [("**", "strong"), ("__", "u"), ("||", "span class=\"spoiler\""), ("*", "em"), ("`", "code")];

/// `text` with `&`, `<`, `>` and `"` escaped for HTML.
pub fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            _ => out.push(c),
        }
    }
    out
}

/// The mark opening at the start of `rest` and where its closing delimiter is.
fn opening(rest: &str) -> Option<(&'static str, &'static str, usize)> {
    MARKS.iter().find_map(|(delimiter, tag)| {
        let inner = rest.strip_prefix(delimiter)?;
        let mut close = inner.find(delimiter).filter(|at| *at > 0)?;
        // A run of delimiters closes at its end, so `***both***` nests italic in bold.
        while inner[close + 1..].starts_with(delimiter) {
            close += 1;
        }
        Some((*delimiter, *tag, close))
    })
}

fn render(text: &str, wrap: &dyn Fn(&str, &str) -> String, leaf: &dyn Fn(&str) -> String) -> String {
    let mut out = String::new();
    let mut rest = text;
    while !rest.is_empty() {
        if let Some(inner) = rest.strip_prefix("[[").and_then(|r| r.find("]]").map(|end| &r[..end])) {
            out.push_str(&leaf(inner.split('|').next_back().unwrap_or(inner)));
            rest = &rest[inner.len() + 4..];
        } else if let Some((delimiter, tag, close)) = opening(rest) {
            let inner = &rest[delimiter.len()..delimiter.len() + close];
            out.push_str(&wrap(tag, &if tag == "code" { leaf(inner) } else { render(inner, wrap, leaf) }));
            rest = &rest[delimiter.len() * 2 + close..];
        } else {
            let next = rest.char_indices().skip(1).find(|(at, _)| rest[*at..].starts_with(['*', '_', '|', '`', '['])).map_or(rest.len(), |(at, _)| at);
            out.push_str(&leaf(&rest[..next]));
            rest = &rest[next..];
        }
    }
    out
}

/// `text` as HTML: escaped, marks as tags, line breaks as `<br />`.
pub fn to_html(text: &str) -> String {
    let wrap = |tag: &str, inner: &str| format!("<{tag}>{inner}</{}>", tag.split(' ').next().unwrap_or(tag));
    render(text, &wrap, &escape).replace('\n', "<br />\n")
}

/// `text` without its marks.
pub fn plain(text: &str) -> String {
    render(text, &|_, inner| inner.to_string(), &str::to_string)
}
