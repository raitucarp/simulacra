//! A small sentiment lexicon: words that lean warm or cold, with a negation flipping the
//! next word. The score runs from -1 (all cold) to 1 (all warm); 0 is level.

use super::super::text::words;

const WARM: &[&str] = &[
    "good", "great", "love", "loved", "lovely", "joy", "happy", "glad", "hope", "kind", "bright", "beautiful", "calm", "warm", "gentle",
    "delight", "wonderful", "brave", "free", "peace", "light", "laugh", "smile", "tender", "thank", "grateful", "best", "fine", "sweet",
    "trust", "safe", "win", "won", "alive", "clear", "bless", "hopeful", "proud", "easy", "rich",
];
const COLD: &[&str] = &[
    "bad", "sad", "hate", "fear", "afraid", "angry", "dark", "cold", "cruel", "pain", "lost", "lose", "grief", "alone", "lonely", "worse",
    "worst", "ugly", "hurt", "broken", "die", "dead", "death", "tired", "fail", "failed", "wrong", "weak", "bitter", "cry", "tears",
    "shame", "guilt", "doubt", "anxious", "empty", "war", "ruin", "harsh", "grim",
];
const NEGATIONS: &[&str] = &["not", "no", "never", "nothing", "nobody", "hardly", "without"];

/// The sentiment of `text`, from -1 to 1.
pub fn score(text: &str) -> f64 {
    let (mut sum, mut counted, mut flip) = (0.0, 0usize, false);
    for word in words(text) {
        if NEGATIONS.contains(&word.as_str()) || word.ends_with("n't") {
            flip = true;
            continue;
        }
        let lean = if WARM.contains(&word.as_str()) { 1.0 } else if COLD.contains(&word.as_str()) { -1.0 } else { 0.0 };
        if lean != 0.0 {
            sum += if flip { -lean } else { lean };
            counted += 1;
        }
        flip = false;
    }
    if counted == 0 {
        0.0
    } else {
        sum / counted as f64
    }
}

/// Below this (in either direction) a text reads as level.
const LEVEL: f64 = 0.2;

/// The mood a score names: `warm`, `cold` or `level` (locale keys `alchemy.option.<mood>`).
pub fn mood(score: f64) -> &'static str {
    if score >= LEVEL {
        "warm"
    } else if score <= -LEVEL {
        "cold"
    } else {
        "level"
    }
}
