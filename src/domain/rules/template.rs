//! The words a rule writes: `{title}`, `{author}`, `{date}` and `{tag}` are filled in from
//! the post the rule ran for (left empty without one).

/// How many characters of a post's first line make its title.
const TITLE_CHARS: usize = 60;

/// What a template can name.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TemplateWords {
    pub title: String,
    pub author: String,
    pub date: String,
    pub tag: String,
}

/// The first line of `text`, cut to [`TITLE_CHARS`] characters with "…".
pub fn title_of(text: &str) -> String {
    let line = text.lines().map(str::trim).find(|line| !line.is_empty()).unwrap_or_default();
    match line.char_indices().nth(TITLE_CHARS) {
        Some((cut, _)) => format!("{}…", line[..cut].trim_end()),
        None => line.to_string(),
    }
}

/// `template` with its names filled in from `words`.
pub fn fill(template: &str, words: &TemplateWords) -> String {
    template
        .replace("{title}", &words.title)
        .replace("{author}", &words.author)
        .replace("{date}", &words.date)
        .replace("{tag}", &words.tag)
        .trim()
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_filled_in_and_long_first_lines_are_cut() {
        let words = TemplateWords { title: title_of("\n  A very short note\nsecond"), author: "Ada".into(), date: "5 Dec".into(), tag: "draft".into() };
        assert_eq!(fill("Still thinking about \"{title}\"? ({author}, {date}, #{tag})", &words), "Still thinking about \"A very short note\"? (Ada, 5 Dec, #draft)");
        let long = "x".repeat(80);
        assert_eq!(title_of(&long).chars().count(), TITLE_CHARS + 1);
        assert_eq!(fill("{title}", &TemplateWords::default()), "");
    }
}
