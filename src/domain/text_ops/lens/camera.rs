//! Camera: who sees (the narrating person), how close the telling sits to a mind, and how far
//! it zooms between summary and scene.

use super::super::words::{sentences, word_spans};
use super::level;

const FIRST: &[&str] = &["i", "me", "my", "mine", "myself", "we", "us", "our", "ours"];
const SECOND: &[&str] = &["you", "your", "yours", "yourself"];
const THIRD: &[&str] = &["he", "she", "they", "him", "her", "them", "his", "hers", "their", "theirs"];
/// Words of thought and feeling: the telling sits in a mind.
const INTERIOR: &[&str] = &["felt", "feel", "feels", "thought", "think", "thinks", "knew", "know", "wondered", "wonder", "remembered", "remember", "hoped", "hope", "feared", "fear", "wished", "wish", "seemed"];
/// Moment-to-moment and sensory words (scene).
const SCENE: &[&str] = &["now", "suddenly", "here", "saw", "see", "heard", "hear", "smelled", "touched", "tasted", "cold", "warm", "bright", "dark", "loud", "quiet", "this", "moment"];
/// Words that span time (summary).
const SUMMARY: &[&str] = &["years", "months", "weeks", "days", "often", "always", "usually", "every", "sometimes", "never", "decades", "since", "gradually", "eventually"];
const QUOTES: [char; 3] = ['"', '\u{201C}', '\u{201D}'];

/// The narrating person.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Person {
    None,
    First,
    Second,
    Third,
}

impl Person {
    pub const fn key(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::First => "first",
            Self::Second => "second",
            Self::Third => "third",
        }
    }
}

/// What the camera shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CameraReading {
    pub person: Person,
    /// 0 (far, reported) – 100 (close, inside a mind or in dialogue).
    pub closeness: u8,
    /// 0 (summary) – 100 (scene).
    pub zoom: u8,
}

fn count(words: &[String], list: &[&str]) -> usize {
    words.iter().filter(|word| list.contains(&word.as_str())).count()
}

/// The camera of `text`.
pub fn read_camera(text: &str) -> CameraReading {
    let words: Vec<String> = word_spans(text).into_iter().map(|(_, word)| word.to_lowercase()).collect();
    let persons = [(Person::First, count(&words, FIRST)), (Person::Second, count(&words, SECOND)), (Person::Third, count(&words, THIRD))];
    let person = persons.iter().filter(|(_, n)| *n > 0).max_by_key(|(_, n)| *n).map_or(Person::None, |(person, _)| *person);
    let sentences = sentences(text).len().max(1) as f64;
    let quotes = text.chars().filter(|c| QUOTES.contains(c)).count() / 2;
    let close = (count(&words, INTERIOR) + quotes) as f64 / sentences;
    let (scene, summary) = ((count(&words, SCENE) + quotes) as f64, count(&words, SUMMARY) as f64);
    let zoom = if scene + summary == 0.0 { 50 } else { level(scene, scene + summary) };
    CameraReading { person, closeness: level(close.min(1.0), 1.0), zoom }
}
