//! Dissolve (solve): a text split into fragments: sentences, clauses, words, lines, pieces
//! between punctuation marks, n-grams, or the lines of each speaker.

use super::super::kind::NodeKind;
use super::super::text::{kept, raw_words, sentences, words};
use super::Args;

/// Words after which a clause starts afresh.
const CLAUSE_JOINS: &[&str] = &[" and ", " but ", " because ", " while ", " although ", " so ", " yet ", " or "];
const COMMAS: &[char] = &[',', ';', ':'];
const STOPS: &[char] = &['.', '!', '?', '…'];
const DASHES: &[char] = &['—', '–', '-'];

pub(super) fn run(args: &Args) -> Vec<String> {
    let text = args.text(0);
    match args.node.kind {
        NodeKind::Sentences => sentences(&text),
        NodeKind::Clauses => clauses(&text),
        NodeKind::Words => raw_words(&text).into_iter().map(|word| word.trim_matches(|c: char| !c.is_alphanumeric() && c != '\'').to_string()).filter(|w| !w.is_empty()).collect(),
        NodeKind::Lines => kept(text.lines().map(str::to_string)),
        NodeKind::Punctuation => by_marks(&text, &args.node.text("marks")),
        NodeKind::Ngrams => ngrams(&words(&text), args.node.count("n")),
        NodeKind::Speakers => speakers(args),
        _ => Vec::new(),
    }
}

/// Clauses: pieces between commas, semicolons and colons, and before joining words.
pub fn clauses(text: &str) -> Vec<String> {
    let mut pieces: Vec<String> = text.split(|c| COMMAS.contains(&c) || STOPS.contains(&c)).map(str::to_string).collect();
    for join in CLAUSE_JOINS {
        pieces = pieces.into_iter().flat_map(|piece| split_keeping(&piece, join)).collect();
    }
    kept(pieces)
}

/// `text` split before each `join`, the join word staying with the clause it opens.
fn split_keeping(text: &str, join: &str) -> Vec<String> {
    let lower = text.to_lowercase();
    if lower.len() != text.len() {
        return vec![text.to_string()]; // case folding moved the offsets: leave it whole
    }
    let mut out = Vec::new();
    let mut start = 0;
    for (at, _) in lower.match_indices(join) {
        if text.is_char_boundary(at) && at > start {
            out.push(text[start..at].to_string());
            start = at;
        }
    }
    out.push(text[start..].to_string());
    out
}

fn by_marks(text: &str, marks: &str) -> Vec<String> {
    let set: Vec<char> = match marks {
        "stops" => STOPS.to_vec(),
        "dashes" => DASHES.to_vec(),
        "all" => COMMAS.iter().chain(STOPS).chain(DASHES).copied().collect(),
        _ => COMMAS.to_vec(),
    };
    kept(text.split(|c| set.contains(&c)).map(str::to_string))
}

/// Every run of `n` consecutive words.
pub fn ngrams(words: &[String], n: usize) -> Vec<String> {
    if n == 0 || words.len() < n {
        return Vec::new();
    }
    words.windows(n).map(|window| window.join(" ")).collect()
}

/// Lines by speaker: posts as `Name: text`, and typed `Name: line` lines; filtered to one
/// speaker when the node names one.
fn speakers(args: &Args) -> Vec<String> {
    let from_posts = args.posts(0).into_iter().filter_map(|id| Some(format!("{}: {}", args.library.speaker(&id)?, args.library.post_text(&id)?)));
    let from_text = args.text(1).lines().filter(|line| line.contains(':')).map(str::to_string).collect::<Vec<_>>();
    let wanted = args.node.text("speaker").trim().to_lowercase();
    kept(from_posts.chain(from_text))
        .into_iter()
        .filter(|line| wanted.is_empty() || line.split(':').next().is_some_and(|name| name.trim().to_lowercase() == wanted))
        .collect()
}
