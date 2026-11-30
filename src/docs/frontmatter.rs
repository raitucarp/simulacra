//! The `---` block at the top of a page: its title, description, icon, level and picture.

use super::level::Level;

const OPEN: &str = "---\n";
const CLOSE: &str = "\n---";
const DOUBLE_QUOTE: char = '"';
const SINGLE_QUOTE: char = '\'';

/// What a page says about itself.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Frontmatter {
    pub title: String,
    pub description: String,
    /// A Lucide icon name (`BookOpen`).
    pub icon: Option<String>,
    /// Who the page is written for.
    pub level: Option<Level>,
    /// Key of the picture in its header (`spot/reading`).
    pub illustration: Option<String>,
}

/// The frontmatter of `source` (LF line ends) and the text after it; the whole source when it
/// has none.
pub fn split(source: &str) -> (Frontmatter, &str) {
    let Some(rest) = source.strip_prefix(OPEN) else { return (Frontmatter::default(), source) };
    let Some(end) = rest.find(CLOSE) else { return (Frontmatter::default(), source) };
    let body = rest[end + CLOSE.len()..].split_once('\n').map_or("", |(_, body)| body);
    (parse(&rest[..end]), body)
}

fn parse(head: &str) -> Frontmatter {
    let mut matter = Frontmatter::default();
    for (key, value) in head.lines().filter_map(|line| line.split_once(':')) {
        let value = unquote(value.trim());
        match key.trim() {
            "title" => matter.title = value,
            "description" => matter.description = value,
            "icon" => matter.icon = Some(value).filter(|icon| !icon.is_empty()),
            "level" => matter.level = Level::of(&value),
            "illustration" => matter.illustration = Some(value).filter(|key| !key.is_empty()),
            _ => {}
        }
    }
    matter
}

/// A YAML scalar without its quotes.
fn unquote(value: &str) -> String {
    let within = |quote: char| value.strip_prefix(quote).and_then(|rest| rest.strip_suffix(quote));
    match (within(DOUBLE_QUOTE), within(SINGLE_QUOTE)) {
        (Some(inner), _) => inner.replace("\\\"", "\"").replace("\\\\", "\\"),
        (None, Some(inner)) => inner.replace("''", "'"),
        (None, None) => value.to_string(),
    }
}
