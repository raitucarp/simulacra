//! Coagulate (coagula): fragments joined into something new: concatenated, interleaved,
//! braided by a ratio, woven by theme, sorted, or freed of repeats.

use super::super::kind::NodeKind;
use super::super::text::{content_words, tally};
use super::super::value::Value;
use super::sentiment::score;
use super::Args;

pub(super) fn run(args: &Args) -> Value {
    let (a, b) = (args.fragments(0), args.fragments(1));
    let node = args.node;
    match node.kind {
        NodeKind::Concat => Value::Text(concat(&a, &b, &node.text("joiner"))),
        NodeKind::Interleave => Value::Fragments(braid(a, b, (1, 1))),
        NodeKind::Braid => Value::Fragments(braid(a, b, (node.count("ratio_a"), node.count("ratio_b")))),
        NodeKind::Weave => Value::Fragments(weave(a.into_iter().chain(b).collect())),
        NodeKind::Sort => Value::Fragments(sort(a, &node.text("by"), node.text("order") == "descending")),
        _ => Value::Fragments(dedupe(a)),
    }
}

fn concat(a: &[String], b: &[String], joiner: &str) -> String {
    let joiner = match joiner {
        "newline" => "\n",
        "none" => "",
        _ => " ",
    };
    a.iter().chain(b).map(String::as_str).collect::<Vec<_>>().join(joiner)
}

/// `ratio.0` fragments of `a`, then `ratio.1` of `b`, and so on; the longer list's rest last.
pub fn braid(a: Vec<String>, b: Vec<String>, ratio: (usize, usize)) -> Vec<String> {
    let (mut a, mut b) = (a.into_iter().peekable(), b.into_iter().peekable());
    let mut out = Vec::new();
    while a.peek().is_some() || b.peek().is_some() {
        out.extend(a.by_ref().take(ratio.0.max(1)));
        out.extend(b.by_ref().take(ratio.1.max(1)));
    }
    out
}

/// Fragments grouped by theme: each joins the group of its most frequent content word
/// shared with the others; groups in order of size, fragments in their first order.
pub fn weave(parts: Vec<String>) -> Vec<String> {
    let common = tally(parts.iter().flat_map(|part| dedupe(content_words(part))));
    let theme = |part: &str| {
        let words = content_words(part);
        common.iter().find(|(word, count)| *count > 1 && words.contains(word)).map(|(word, _)| word.clone())
    };
    let mut groups: Vec<(Option<String>, Vec<String>)> = Vec::new();
    for part in parts {
        let key = theme(&part);
        match groups.iter_mut().find(|(group, _)| *group == key) {
            Some((_, members)) => members.push(part),
            None => groups.push((key, vec![part])),
        }
    }
    groups.sort_by_key(|(key, members)| (key.is_none(), std::cmp::Reverse(members.len())));
    groups.into_iter().flat_map(|(_, members)| members).collect()
}

/// `parts` sorted by length, sentiment or alphabet (stable, so ties keep their order).
pub fn sort(mut parts: Vec<String>, by: &str, descending: bool) -> Vec<String> {
    match by {
        "sentiment" => parts.sort_by(|a, b| score(a).total_cmp(&score(b))),
        "alphabet" => parts.sort_by_key(|part| part.to_lowercase()),
        _ => parts.sort_by_key(|part| part.chars().count()),
    }
    if descending {
        parts.reverse();
    }
    parts
}

/// `parts` with later repeats (ignoring case and outer spaces) left out.
pub fn dedupe(parts: Vec<String>) -> Vec<String> {
    let mut seen = std::collections::HashSet::new();
    parts.into_iter().filter(|part| seen.insert(part.trim().to_lowercase())).collect()
}
