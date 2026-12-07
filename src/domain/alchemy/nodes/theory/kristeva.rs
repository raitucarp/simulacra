//! Kristeva's intertext: phrases of a text that echo the user's other posts (runs of a few
//! words in common), and which posts they echo.

use super::super::super::library::Library;
use super::super::super::text::words;
use crate::domain::PostId;
use std::collections::HashSet;

/// Most echoes listed.
const MAX_ECHOES: usize = 50;

/// What the intertext lens found.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Intertext {
    /// `"phrase" ← post` per echo.
    pub lines: Vec<String>,
    /// The posts echoed, in the order first found.
    pub posts: Vec<PostId>,
}

fn phrases(text: &str, length: usize) -> Vec<String> {
    let all = words(text);
    if all.len() < length {
        return Vec::new();
    }
    all.windows(length).map(|window| window.join(" ")).collect()
}

/// The runs of `length` words of `text` also found in another post of `library` (a post
/// whose whole text is `text` is the text itself, and is skipped).
pub fn intertext(text: &str, library: &dyn Library, length: usize) -> Intertext {
    let mine: HashSet<String> = phrases(text, length.max(2)).into_iter().collect();
    let mut found = Intertext::default();
    if mine.is_empty() {
        return found;
    }
    let own = text.trim();
    for id in library.corpus() {
        let Some(other) = library.post_text(&id).filter(|other| other.trim() != own && !own.contains(other.trim())) else { continue };
        let mut seen = HashSet::new();
        for phrase in phrases(&other, length.max(2)).into_iter().filter(|phrase| mine.contains(phrase)) {
            if seen.insert(phrase.clone()) && found.lines.len() < MAX_ECHOES {
                found.lines.push(format!("\"{phrase}\" ← {id}"));
            }
        }
        if !seen.is_empty() && !found.posts.contains(&id) {
            found.posts.push(id);
        }
    }
    found
}
