//! The words of a request: what the stand-in's answers and vectors are made of.

/// Words too common to say anything.
const STOP: &str = "the and but for with are was were been this that these those from about into your you not can could would should will just than then what which who how why when where does did have has had our their its there here more most very also any some such only own same other";

/// The lower-case words of `text` of four letters or more, without the common ones.
pub fn words(text: &str) -> Vec<String> {
    let lower = text.to_lowercase();
    let parts = lower.split(|c: char| !(c.is_alphabetic() || c == '\'' || c == '-'));
    let words = parts.map(|part| part.trim_start_matches(['\'', '-'])).filter(|word| word.chars().count() >= 4);
    words.filter(|word| !STOP.split(' ').any(|stop| stop == *word)).map(str::to_string).collect()
}

/// A 32-bit FNV-1a hash.
pub fn hash(text: &str) -> u32 {
    text.chars().fold(2_166_136_261_u32, |h, c| (h ^ c as u32).wrapping_mul(16_777_619))
}

/// The two words of the last user message that weigh most (long and frequent ones).
pub fn keywords(text: &str) -> (String, String) {
    let all = words(text);
    let mut counts: Vec<(String, usize)> = Vec::new();
    for word in &all[all.len().saturating_sub(400)..] {
        match counts.iter_mut().find(|(known, _)| known == word) {
            Some((_, count)) => *count += 1,
            None => counts.push((word.clone(), 1)),
        }
    }
    counts.sort_by_key(|(word, count)| std::cmp::Reverse(count * word.chars().count()));
    let mut ranked = counts.into_iter().map(|(word, _)| word);
    (ranked.next().unwrap_or_else(|| "attention".into()), ranked.next().unwrap_or_else(|| "memory".into()))
}
