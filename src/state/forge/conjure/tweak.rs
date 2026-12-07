//! Tweak chips: "warmer", "older", "more contrarian", "shorter sentences", "different era"
//! or free text. Each asks the model for new values of only the fields it affects; anything
//! else in the reply is dropped, and the keys that really changed come back for the
//! preview's diff highlight.

use super::build::{finish, SpecContext};
use super::extras::{split_extras, SpecExtras, AVATAR, BELIEFS, ESSENCE, IMAGE, SAMPLE_POST, VOICE_SAMPLE};
use super::request::extra_rules;
use super::sheet_json::{fields_json, sheet_json};
use super::AgentSpec;
use crate::state::forge::describe::{describe_prompt_with, json_object, parse_object, ParseError};
use serde_json::{Map, Value};

const PREVIEW: [&str; 3] = [ESSENCE, VOICE_SAMPLE, SAMPLE_POST];
const WARMER: &[&str] = &["agreeableness", "emotional_intelligence", "neuroticism", "humor_style", "attachment_style", "conflict_handling", "mention_attitude", "current_mood", "emoji_usage", "signature_phrases"];
const OLDER: &[&str] = &["age", "bio", "daily_routine", "hobbies", "current_mood", "chronotype", "crystallized_intelligence", "vocabulary_complexity", "diction_register"];
const CONTRARIAN: &[&str] = &["agreeableness", "openness", "epistemic_stance", "conflict_handling", "mention_attitude", "rhetorical_mode", "core_values", "signature_phrases", BELIEFS];
const SHORTER: &[&str] = &["sentence_length", "sentence_structure", "punctuation_habit", "grammar_style", "typing_quirks"];
const ERA: &[&str] = &["location_culture", "occupation", "bio", "hobbies", "daily_routine", "diction_register", "lexical_fields", "stylistic_school", "preferred_topics", "signature_phrases", "avoided_words", IMAGE];
const REVISE: &str = "The description below is their current sheet as JSON. Revise it as asked and reply with only the keys you change, keeping the same value types and options.";
const ALLOWED: &str = "You may change only these keys:";
const ASK: &str = "Change:";

/// One tweak chip.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Tweak {
    Warmer,
    Older,
    MoreContrarian,
    ShorterSentences,
    DifferentEra,
    /// The user's own words (any field may change).
    Free(String),
}

impl Tweak {
    /// The preset chips, in display order.
    pub const PRESETS: [Self; 5] = [Self::Warmer, Self::Older, Self::MoreContrarian, Self::ShorterSentences, Self::DifferentEra];

    /// Stable key (locale keys `conjure.tweak.<key>`, element ids).
    pub fn key(&self) -> &'static str {
        match self {
            Self::Warmer => "warmer",
            Self::Older => "older",
            Self::MoreContrarian => "contrarian",
            Self::ShorterSentences => "shorter",
            Self::DifferentEra => "era",
            Self::Free(_) => "free",
        }
    }

    /// The keys this tweak may change (`None`: every key); the preview texts always follow.
    pub fn paths(&self) -> Option<Vec<&'static str>> {
        let own = match self {
            Self::Warmer => WARMER,
            Self::Older => OLDER,
            Self::MoreContrarian => CONTRARIAN,
            Self::ShorterSentences => SHORTER,
            Self::DifferentEra => ERA,
            Self::Free(_) => return None,
        };
        Some(own.iter().chain(PREVIEW.iter()).copied().collect())
    }

    /// What the model is asked to do (English, like every prompt).
    fn instruction(&self) -> &str {
        match self {
            Self::Warmer => "Make them warmer: kinder, more generous and more affectionate, without losing who they are.",
            Self::Older => "Make them older: add years, and the experience, habits and voice that come with them.",
            Self::MoreContrarian => "Make them more contrarian: quicker to disagree, to question consensus and to argue the other side.",
            Self::ShorterSentences => "Make them write in shorter sentences.",
            Self::DifferentEra => "Move them to a different era of history that suits them, and let their life, words and references follow.",
            Self::Free(text) => text,
        }
    }

    fn allows(&self, key: &str) -> bool {
        self.paths().is_none_or(|paths| paths.contains(&key)) && key != AVATAR
    }
}

/// The user turn asking for `tweak` of `spec`.
pub fn tweak_prompt(spec: &AgentSpec, tweak: &Tweak) -> String {
    let sheet = Value::Object(sheet_json(spec)).to_string();
    let allowed = tweak.paths().map_or_else(|| fields_json(spec).keys().cloned().chain(PREVIEW.map(String::from)).collect::<Vec<_>>(), |p| p.iter().map(|k| k.to_string()).collect());
    let mut rules = vec![REVISE.to_string(), format!("{ALLOWED} {}", allowed.join(", ")), format!("{ASK} {}", tweak.instruction().trim())];
    rules.extend(extra_rules().into_iter().skip(1));
    describe_prompt_with(&sheet, &rules)
}

/// The keys whose values differ between `before` and `after`.
pub fn changed_paths(before: &AgentSpec, after: &AgentSpec) -> Vec<String> {
    let (old, new) = (sheet_json(before), sheet_json(after));
    new.iter().filter(|(key, value)| old.get(*key) != Some(*value)).map(|(key, _)| key.clone()).collect()
}

/// New extras where the reply gave them, the old ones elsewhere.
fn merge(old: &AgentSpec, new: SpecExtras, present: &[String]) -> SpecExtras {
    let has = |key: &str| present.iter().any(|p| p == key);
    let pick = |fresh: String, kept: &String, key: &str| if has(key) && !fresh.is_empty() { fresh } else { kept.clone() };
    SpecExtras {
        essence: pick(new.essence, &old.essence, ESSENCE),
        voice_sample: pick(new.voice_sample, &old.voice_sample, VOICE_SAMPLE),
        sample_post: pick(new.sample_post, &old.sample_post, SAMPLE_POST),
        beliefs: if has(BELIEFS) && !new.beliefs.is_empty() { new.beliefs } else { old.beliefs.clone() },
        image: Some(new.image.filter(|_| has(IMAGE)).unwrap_or_else(|| old.image.clone())),
        avatar: Default::default(),
    }
}

/// `spec` with the reply to `tweak` applied to the fields it affects, and the changed keys.
pub fn tweak_from_reply(spec: &AgentSpec, tweak: &Tweak, raw: &str, ctx: &SpecContext<'_>) -> Result<(AgentSpec, Vec<String>), ParseError> {
    let mut map: Map<String, Value> = json_object(raw)?;
    map.retain(|key, _| tweak.allows(key));
    let present: Vec<String> = map.keys().cloned().collect();
    let extras = merge(spec, split_extras(&mut map), &present);
    let mut draft = spec.draft.clone();
    draft.apply_patch(&parse_object(&map));
    let tweaked = finish(draft, extras, ctx);
    let changed = changed_paths(spec, &tweaked);
    Ok((tweaked, changed))
}
