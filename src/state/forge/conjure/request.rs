//! What the user asked for and the language-model prompt it makes: the forge's character
//! sheet ([`describe_prompt_with`]) asked in full, plus the preview's extra keys.

use super::extras::{BELIEFS, ESSENCE, IMAGE, MAX_SEED_BELIEFS, SAMPLE_POST, VOICE_SAMPLE, AVATAR};
use crate::domain::image_prompt::{ImageAvoid, ImageMood, ImagePalette, ImageStyle, ImageTarget};
use crate::domain::TraitOption;
use crate::state::forge::describe::describe_prompt_with;

/// System prompt of every request (the user turn carries the instructions).
pub const SYSTEM_PROMPT: &str = "You design characters for a small discussion network and reply with one JSON object only.";
/// Below this a slider reads as "low", above [`HIGH`] as "high".
const LOW: u8 = 34;
const HIGH: u8 = 66;
/// Most inspiration posts quoted, and how much of each.
pub const MAX_INSPIRATION: usize = 5;
const INSPIRATION_CHARS: usize = 400;
const COMPLETE: &str = "Fill in EVERY key listed above, with values that fit together as one believable character. Keep numbers inside their ranges and use only the listed choice values.";
const LANGUAGE: &str = "Write the texts in the language the description is written in, and set primary_language to match unless the description says otherwise.";
const SURPRISE: [&str; 3] = [
    "Keep them close to the description: the expected, typical version of this character.",
    "Add one or two unexpected but fitting touches.",
    "Be surprising: make bold, unusual choices that still hang together.",
];
const DETAIL: [&str; 3] = [
    "Keep every text short: a few words or one sentence.",
    "Write each text in one or two sentences.",
    "Write rich, specific texts with concrete, vivid details.",
];
const INSPIRATION_HEADING: &str = "They would disagree with these posts, each in their own way (let it shape their beliefs and sample post):";
const QUOTE: &str = "> ";

/// One "Agent from a description" request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpecRequest {
    pub prompt: String,
    /// "How surprising", `0..=100`.
    pub surprise: u8,
    /// "How detailed", `0..=100`.
    pub detail: u8,
    /// Texts of posts the agent reacts to.
    pub inspiration: Vec<String>,
}

impl SpecRequest {
    pub fn new(prompt: impl Into<String>) -> Self {
        Self { prompt: prompt.into(), surprise: 50, detail: 50, inspiration: Vec::new() }
    }
}

fn level(value: u8) -> usize {
    match value {
        v if v < LOW => 0,
        v if v > HIGH => 2,
        _ => 1,
    }
}

fn options<T: TraitOption>() -> String {
    T::ALL.iter().map(|o| o.key()).collect::<Vec<_>>().join(" | ")
}

/// How to fill the keys the preview needs beyond the forge fields.
pub(super) fn extra_rules() -> Vec<String> {
    let framings: Vec<&str> = ImageTarget::Avatar.framings().iter().map(|f| f.key()).collect();
    vec![
        "Also include these keys:".to_string(),
        format!("- {ESSENCE}: one paragraph (three or four sentences) on who they are and what drives them"),
        format!("- {VOICE_SAMPLE}: one or two sentences they would say, in their own voice"),
        format!("- {SAMPLE_POST}: a short post (under 80 words) they would write, following their voice settings"),
        format!("- {BELIEFS}: a JSON array of 3 to {MAX_SEED_BELIEFS} objects {{\"proposition\": text, \"credence\": 0-100}}"),
        format!("- {IMAGE}: {{\"style\": {}, \"mood\": {}, \"palette\": {}, \"framing\": {}, \"avoid\": [{}]}}", options::<ImageStyle>(), options::<ImageMood>(), options::<ImagePalette>(), framings.join(" | "), options::<ImageAvoid>()),
        format!("- {AVATAR}: portrait | emblem"),
    ]
}

/// The quoted inspiration posts, if any.
pub(super) fn inspiration_rules(posts: &[String]) -> Vec<String> {
    if posts.is_empty() {
        return Vec::new();
    }
    let quoted = posts.iter().take(MAX_INSPIRATION).map(|post| format!("{QUOTE}{}", post.chars().take(INSPIRATION_CHARS).collect::<String>().replace('\n', " ")));
    std::iter::once(INSPIRATION_HEADING.to_string()).chain(quoted).collect()
}

/// The user turn for `request`.
pub fn spec_prompt(request: &SpecRequest) -> String {
    let mut rules = vec![COMPLETE.to_string(), LANGUAGE.to_string(), SURPRISE[level(request.surprise)].to_string(), DETAIL[level(request.detail)].to_string()];
    rules.extend(extra_rules());
    rules.extend(inspiration_rules(&request.inspiration));
    describe_prompt_with(&request.prompt, &rules)
}
