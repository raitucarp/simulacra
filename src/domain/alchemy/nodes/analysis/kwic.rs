//! A concordance: every occurrence of a keyword with the words around it (key word in
//! context), the keyword set off in brackets.

use super::super::super::text::raw_words;

fn bare(word: &str) -> String {
    word.trim_matches(|c: char| !c.is_alphanumeric()).to_lowercase()
}

/// Each line where `keyword` occurs, with `width` words either side.
pub fn concordance(text: &str, keyword: &str, width: usize) -> Vec<String> {
    let keyword = bare(keyword);
    if keyword.is_empty() {
        return Vec::new();
    }
    let all = raw_words(text);
    all.iter()
        .enumerate()
        .filter(|(_, word)| bare(word) == keyword)
        .map(|(index, word)| {
            let left = all[index.saturating_sub(width)..index].join(" ");
            let right = all[(index + 1).min(all.len())..(index + 1 + width).min(all.len())].join(" ");
            format!("{left} [{word}] {right}").trim().to_string()
        })
        .collect()
}
