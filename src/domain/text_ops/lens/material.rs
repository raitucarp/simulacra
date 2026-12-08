//! Material: the diction level, the texture of the prose and its tone, read from the words.

use super::super::words::{sentences, syllables, word_spans};
use super::level;

/// Syllables per word that read as fully elevated diction (plain prose sits near 1.3).
const ELEVATED_SYLLABLES: f64 = 1.0;
const PLAIN_SYLLABLES: f64 = 1.2;
/// Words per sentence, and decorations per word, that read as fully ornate.
const ORNATE_SENTENCE: f64 = 30.0;
const ORNATE_DECORATION: f64 = 0.25;
/// Endings that usually mark an adjective or an adverb.
const DECORATIONS: &[&str] = &["ly", "ous", "ful", "ive", "ish", "ent", "ant", "al"];
const WARM: &[&str] = &["love", "warm", "glad", "kind", "gentle", "hope", "joy", "thank", "thanks", "friend", "home", "smile", "together", "care"];
const COOL: &[&str] = &["data", "analysis", "therefore", "however", "system", "process", "objective", "result", "results", "measure", "evidence"];
const URGENT: &[&str] = &["now", "must", "urgent", "immediately", "quickly", "need", "today", "hurry"];

/// The tone the words lean to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    Neutral,
    Warm,
    Cool,
    Urgent,
}

impl Tone {
    pub const fn key(self) -> &'static str {
        match self {
            Self::Neutral => "neutral",
            Self::Warm => "warm",
            Self::Cool => "cool",
            Self::Urgent => "urgent",
        }
    }
}

/// What the text is made of.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MaterialReading {
    /// 0 (plain words) – 100 (elevated, many-syllabled words).
    pub diction: u8,
    /// 0 (terse) – 100 (ornate).
    pub texture: u8,
    pub tone: Tone,
}

/// The material of `text`.
pub fn read_material(text: &str) -> MaterialReading {
    let words: Vec<String> = word_spans(text).into_iter().map(|(_, word)| word.to_lowercase()).collect();
    if words.is_empty() {
        return MaterialReading { diction: 0, texture: 0, tone: Tone::Neutral };
    }
    let total = words.len() as f64;
    let per_word = words.iter().map(|word| syllables(word)).sum::<usize>() as f64 / total;
    let diction = level((per_word - PLAIN_SYLLABLES).max(0.0), ELEVATED_SYLLABLES);
    let per_sentence = total / sentences(text).len().max(1) as f64;
    let decorated = words.iter().filter(|word| word.len() > 4 && DECORATIONS.iter().any(|end| word.ends_with(end))).count() as f64 / total;
    let texture = level(per_sentence / ORNATE_SENTENCE + decorated / ORNATE_DECORATION, 2.0);
    MaterialReading { diction, texture, tone: tone(&words, text.matches('!').count()) }
}

fn tone(words: &[String], bangs: usize) -> Tone {
    let hits = |list: &[&str]| words.iter().filter(|word| list.contains(&word.as_str())).count();
    let scores = [(Tone::Warm, hits(WARM)), (Tone::Cool, hits(COOL)), (Tone::Urgent, hits(URGENT) + bangs)];
    scores.iter().filter(|(_, n)| *n > 0).max_by_key(|(_, n)| *n).map_or(Tone::Neutral, |(tone, _)| *tone)
}
