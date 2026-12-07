//! The keys of a generated sheet beyond the forge fields: the essence, a voice sample, a
//! sample post, starting beliefs, picture ideas and the kind of avatar.

use crate::domain::beliefs::update::MAX_PROPOSITION_CHARS;
use crate::domain::image_prompt::{ImageAvoid, ImageChoices, ImageFraming, ImageMood, ImagePalette, ImageStyle, ImageTarget};
use crate::domain::TraitOption;
use serde_json::{Map, Value};

pub(super) const ESSENCE: &str = "essence";
pub(super) const VOICE_SAMPLE: &str = "voice_sample";
pub(super) const SAMPLE_POST: &str = "sample_post";
pub(super) const BELIEFS: &str = "beliefs";
pub(super) const IMAGE: &str = "image";
pub(super) const AVATAR: &str = "avatar";
/// Every extra key, in the order the prompt lists them.
pub const EXTRA_KEYS: [&str; 6] = [ESSENCE, VOICE_SAMPLE, SAMPLE_POST, BELIEFS, IMAGE, AVATAR];
/// Most starting beliefs kept.
pub const MAX_SEED_BELIEFS: usize = 5;
/// Credence of a belief given without one, in percent.
const DEFAULT_CREDENCE: u8 = 70;
const MAX_CREDENCE: f64 = 100.0;
const PROPOSITION_KEYS: [&str; 3] = ["proposition", "text", "belief"];
const CREDENCE_KEY: &str = "credence";

/// One belief they start with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SeedBelief {
    pub proposition: String,
    /// Percent, `0..=100`.
    pub credence: u8,
}

/// The avatar a generated agent gets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AvatarStyle {
    /// A generated portrait (a form body for a non-human).
    #[default]
    Portrait,
    /// The flat badge drawn from their typology.
    Emblem,
}

/// The extra keys of one reply (anything missing stays empty).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SpecExtras {
    pub essence: String,
    pub voice_sample: String,
    pub sample_post: String,
    pub beliefs: Vec<SeedBelief>,
    pub image: Option<ImageChoices>,
    pub avatar: AvatarStyle,
}

fn text(map: &Map<String, Value>, key: &str) -> String {
    map.get(key).and_then(Value::as_str).map(str::trim).unwrap_or_default().to_string()
}

/// The option of `T` named by `raw` (its key, or its label in any case and spacing).
pub(super) fn option_of<T: TraitOption>(raw: &str) -> Option<T> {
    let wanted = raw.trim().to_lowercase().replace([' ', '-'], "_");
    T::ALL.iter().copied().find(|option| option.key() == wanted || option.label().to_lowercase().replace(' ', "_") == wanted)
}

fn belief(value: &Value) -> Option<SeedBelief> {
    let (wording, credence) = match value {
        Value::String(text) => (text.as_str(), None),
        Value::Object(map) => (PROPOSITION_KEYS.iter().find_map(|key| map.get(*key).and_then(Value::as_str))?, map.get(CREDENCE_KEY)),
        _ => return None,
    };
    let proposition: String = wording.trim().chars().take(MAX_PROPOSITION_CHARS).collect();
    let credence = credence.and_then(Value::as_f64).filter(|c| c.is_finite()).map_or(DEFAULT_CREDENCE, |c| c.round().clamp(0.0, MAX_CREDENCE) as u8);
    (!proposition.is_empty()).then_some(SeedBelief { proposition, credence })
}

fn image(value: &Value) -> Option<ImageChoices> {
    let map = value.as_object()?;
    let pick = |key: &str| map.get(key).and_then(Value::as_str).unwrap_or_default();
    let base = ImageChoices::for_target(ImageTarget::Avatar);
    let framing = option_of::<ImageFraming>(pick("framing")).filter(|f| ImageTarget::Avatar.allows(*f)).unwrap_or(base.framing);
    let avoid: Vec<ImageAvoid> = match map.get("avoid") {
        Some(Value::Array(items)) => ImageAvoid::ALL.iter().copied().filter(|a| items.iter().filter_map(Value::as_str).any(|s| option_of::<ImageAvoid>(s) == Some(*a))).collect(),
        _ => base.avoid.clone(),
    };
    Some(ImageChoices {
        style: option_of::<ImageStyle>(pick("style")).unwrap_or(base.style),
        mood: option_of::<ImageMood>(pick("mood")).unwrap_or(base.mood),
        palette: option_of::<ImagePalette>(pick("palette")).unwrap_or(base.palette),
        framing,
        avoid,
    })
}

/// Takes the extra keys out of `map` (what stays is the forge sheet).
pub fn split_extras(map: &mut Map<String, Value>) -> SpecExtras {
    let mut extras = SpecExtras { essence: text(map, ESSENCE), voice_sample: text(map, VOICE_SAMPLE), sample_post: text(map, SAMPLE_POST), ..SpecExtras::default() };
    if let Some(Value::Array(items)) = map.get(BELIEFS) {
        extras.beliefs = items.iter().filter_map(belief).take(MAX_SEED_BELIEFS).collect();
    }
    extras.image = map.get(IMAGE).and_then(image);
    if text(map, AVATAR).eq_ignore_ascii_case("emblem") {
        extras.avatar = AvatarStyle::Emblem;
    }
    for key in EXTRA_KEYS {
        map.remove(key);
    }
    extras
}
