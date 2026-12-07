//! Finding world-builders and propositions with word lists and a few patterns (English).

use super::super::words::{is_stopword, sentences, word_spans};
use super::world::{WorldEntry, WorldKind};

const TIMES: &[&str] = &[
    "today", "yesterday", "tomorrow", "tonight", "morning", "afternoon", "evening", "night", "noon", "midnight", "dawn", "dusk", "monday", "tuesday", "wednesday", "thursday", "friday", "saturday", "sunday",
    "january", "february", "march", "april", "june", "july", "august", "september", "october", "november", "december", "spring", "summer", "autumn", "winter", "weekend",
];
const PLACES: &[&str] = &[
    "home", "kitchen", "garden", "city", "town", "house", "room", "office", "park", "street", "school", "river", "sea", "beach", "forest", "station", "church", "market", "library", "cafe", "hospital",
    "mountain", "village", "country", "road", "field", "island", "lake", "bridge", "shop", "bar", "airport", "bed", "desk", "window", "hall", "studio",
];
const PLACE_PREPOSITIONS: &[&str] = &["in", "at", "to", "from", "into", "near", "across", "inside", "outside"];
const DETERMINERS: &[&str] = &["the", "a", "an", "my", "his", "her", "their", "our", "your", "this", "that"];
const ENACTOR_PRONOUNS: &[&str] = &["i", "you", "she", "he", "we", "they"];
/// Common irregular past forms: a sentence holding one (or an `-ed` word) moves the world on.
const ACTIONS: &[&str] = &["went", "came", "took", "gave", "ran", "saw", "made", "said", "left", "found", "told", "met", "began", "wrote", "brought", "bought", "sent", "fell", "rose", "won", "lost", "built", "broke", "chose", "drove", "ate", "spoke", "stood", "sat", "threw"];
/// Most builders of one kind.
const MAX_PER_KIND: usize = 8;

fn push(out: &mut Vec<WorldEntry>, kind: WorldKind, text: &str) {
    let entry = WorldEntry::new(kind, text);
    let full = out.iter().filter(|other| other.kind == entry.kind).count() >= MAX_PER_KIND;
    if !full && !out.iter().any(|other| other.kind == entry.kind && other.text.eq_ignore_ascii_case(text)) {
        out.push(entry);
    }
}

/// Whether `word` is a year (1000–2099).
fn is_year(word: &str) -> bool {
    word.len() == 4 && word.parse::<u32>().is_ok_and(|year| (1000..2100).contains(&year))
}

/// The world-builders of `text`, in reading order within each kind.
pub(super) fn builders(text: &str) -> Vec<WorldEntry> {
    let spans = word_spans(text);
    let starts: Vec<usize> = sentences(text).iter().map(|sentence| sentence.start).collect();
    let mut out = Vec::new();
    for (index, (range, word)) in spans.iter().enumerate() {
        let lower = word.to_lowercase();
        let previous = index.checked_sub(1).map(|at| spans[at].1.to_lowercase());
        let before_det = index.checked_sub(2).map(|at| spans[at].1.to_lowercase()).filter(|_| previous.as_deref().is_some_and(|p| DETERMINERS.contains(&p)));
        let after_preposition = [previous.as_deref(), before_det.as_deref()].iter().flatten().any(|p| PLACE_PREPOSITIONS.contains(p));
        let capital = word.chars().next().is_some_and(char::is_uppercase) && !starts.contains(&range.start);
        if TIMES.contains(&lower.as_str()) || is_year(word) {
            push(&mut out, WorldKind::Time, word);
        } else if PLACES.contains(&lower.as_str()) || (capital && after_preposition) {
            push(&mut out, WorldKind::Place, word);
        } else if ENACTOR_PRONOUNS.contains(&lower.as_str()) || (capital && lower != "i") {
            push(&mut out, WorldKind::Enactor, if lower == "i" { "I" } else { word });
        } else if previous.as_deref().is_some_and(|p| DETERMINERS.contains(&p)) && !is_stopword(&lower) && lower.chars().count() >= 3 && lower.chars().all(char::is_alphabetic) {
            push(&mut out, WorldKind::Object, &lower);
        }
    }
    out
}

/// The sentences that move the world on: each holds a past-tense action.
pub(super) fn propositions(text: &str) -> Vec<String> {
    sentences(text)
        .into_iter()
        .map(|range| text[range].to_string())
        .filter(|sentence| word_spans(sentence).iter().any(|(_, word)| {
            let lower = word.to_lowercase();
            ACTIONS.contains(&lower.as_str()) || (lower.len() > 4 && lower.ends_with("ed"))
        }))
        .collect()
}
