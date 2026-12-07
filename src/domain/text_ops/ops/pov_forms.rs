//! The pronoun forms of each grammatical person and the verb agreement after a subject.

use super::super::words::is_stopword;

/// A grammatical person (singular; the third is "she").
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Person {
    First,
    Second,
    Third,
}

impl Person {
    pub(super) fn from_key(key: &str) -> Self {
        match key {
            "second" => Self::Second,
            "third" => Self::Third,
            _ => Self::First,
        }
    }

    const fn index(self) -> usize {
        self as usize
    }
}

/// Subject, object, determiner, pronoun, reflexive, then the contractions 'm/'re, 've, 'll, 'd.
const FORMS: [[&str; 9]; 3] = [
    ["i", "me", "my", "mine", "myself", "i'm", "i've", "i'll", "i'd"],
    ["you", "you", "your", "yours", "yourself", "you're", "you've", "you'll", "you'd"],
    ["she", "her", "her", "hers", "herself", "she's", "she's", "she'll", "she'd"],
];
pub(super) const SUBJECT: usize = 0;
const OBJECT: usize = 1;
const DETERMINER: usize = 2;
/// Words after which "you" starts a clause (so is its subject).
const CLAUSE_OPENERS: &[&str] = &["and", "as", "because", "but", "if", "or", "so", "that", "then", "when", "where", "while"];
/// be (present, past), have and do, by person.
const VERBS: [[&str; 3]; 4] = [["am", "are", "is"], ["was", "were", "was"], ["have", "have", "has"], ["do", "do", "does"]];
/// Words after a subject that never take or lose a third-person `-s`.
const NOT_VERBS: &[&str] = &["already", "always", "also", "can", "could", "did", "had", "just", "may", "might", "must", "never", "now", "often", "really", "shall", "should", "still", "then", "too", "will", "would"];

/// The form of `person` in slot `slot`.
pub(super) fn form(person: Person, slot: usize) -> &'static str {
    FORMS[person.index()][slot]
}

/// The slot `lower` fills as a form of `person`, reading ambiguous forms from their neighbours.
pub(super) fn slot_of(person: Person, lower: &str, prev: Option<&str>, next: Option<&str>) -> Option<usize> {
    let row = FORMS[person.index()];
    let first = row.iter().position(|form| *form == lower)?;
    let ambiguous = row.iter().rposition(|form| *form == lower) != Some(first);
    Some(match (person, first) {
        (Person::Second, SUBJECT) if ambiguous => {
            let opens = prev.is_none_or(|word| CLAUSE_OPENERS.contains(&word));
            if opens { SUBJECT } else { OBJECT }
        }
        (Person::Third, OBJECT) if ambiguous => {
            let noun_follows = next.is_some_and(|word| !is_stopword(word));
            if noun_follows { DETERMINER } else { OBJECT }
        }
        _ => first,
    })
}

/// The word after a subject, agreeing with `to` instead of `from` (`None`: unchanged).
pub(super) fn agree(verb: &str, from: Person, to: Person) -> Option<String> {
    if let Some(row) = VERBS.iter().find(|row| row[from.index()] == verb) {
        return Some(row[to.index()].to_string());
    }
    if !verb.chars().all(|c| c.is_ascii_lowercase()) || NOT_VERBS.contains(&verb) || is_stopword(verb) || verb.ends_with("ed") || verb.ends_with("ly") {
        return None;
    }
    match (from == Person::Third, to == Person::Third) {
        (false, true) => Some(add_s(verb)),
        (true, false) => strip_s(verb),
        _ => None,
    }
}

fn add_s(verb: &str) -> String {
    let vowel_y = ["ay", "ey", "oy", "uy"].iter().any(|end| verb.ends_with(end));
    if verb.ends_with('y') && !vowel_y {
        format!("{}ies", &verb[..verb.len() - 1])
    } else if ["s", "sh", "ch", "x", "z", "o"].iter().any(|end| verb.ends_with(end)) {
        format!("{verb}es")
    } else {
        format!("{verb}s")
    }
}

fn strip_s(verb: &str) -> Option<String> {
    if let Some(stem) = verb.strip_suffix("ies") {
        return Some(format!("{stem}y"));
    }
    if ["sses", "shes", "ches", "xes", "zes", "oes"].iter().any(|end| verb.ends_with(end)) {
        return Some(verb[..verb.len() - 2].to_string());
    }
    verb.strip_suffix('s').filter(|stem| !stem.ends_with('s') && !stem.ends_with('u') && stem.len() > 1).map(str::to_string)
}
