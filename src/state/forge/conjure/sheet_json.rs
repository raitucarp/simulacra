//! An agent back as the sheet JSON the prompt asks for, so a tweak can show the model what
//! it is changing, and so the diff after a tweak compares like with like.

use super::extras::{BELIEFS, ESSENCE, IMAGE, SAMPLE_POST, VOICE_SAMPLE};
use super::AgentSpec;
use crate::domain::TraitOption;
use crate::state::forge::describe::{describable_hours, describable_scores, describable_sets, describable_toggles, describable_traits, DESCRIBABLE_COUNTS, DESCRIBABLE_TEXT};
use serde_json::{json, Map, Value};

/// Every forge key of `spec` with its current value.
pub fn fields_json(spec: &AgentSpec) -> Map<String, Value> {
    let (profile, cfg) = (spec.profile(), &spec.profile().config);
    let mut map = Map::new();
    for field in DESCRIBABLE_TEXT {
        map.insert(field.path().into(), Value::String(field.get(profile).clone()));
    }
    for field in DESCRIBABLE_COUNTS {
        map.insert(field.path().into(), json!(field.get(profile)));
    }
    for field in describable_scores() {
        map.insert(field.path().into(), json!(field.of(cfg)));
    }
    for field in describable_hours() {
        map.insert(field.path().into(), json!(field.get(profile)));
    }
    for field in describable_toggles() {
        map.insert(field.path().into(), json!(field.get(profile)));
    }
    for field in describable_traits() {
        map.insert(field.path().into(), Value::String(field.read(cfg).key().to_string()));
    }
    for field in describable_sets() {
        map.insert(field.path().into(), json!(field.read(cfg).keys()));
    }
    map
}

/// The preview keys of `spec`.
pub fn extras_json(spec: &AgentSpec) -> Map<String, Value> {
    let beliefs: Vec<Value> = spec.beliefs.iter().map(|b| json!({"proposition": b.proposition, "credence": b.credence})).collect();
    let image = &spec.image;
    let avoid: Vec<&str> = image.avoid.iter().map(|a| a.key()).collect();
    let mut map = Map::new();
    map.insert(ESSENCE.into(), Value::String(spec.essence.clone()));
    map.insert(VOICE_SAMPLE.into(), Value::String(spec.voice_sample.clone()));
    map.insert(SAMPLE_POST.into(), Value::String(spec.sample_post.clone()));
    map.insert(BELIEFS.into(), Value::Array(beliefs));
    map.insert(IMAGE.into(), json!({"style": image.style.key(), "mood": image.mood.key(), "palette": image.palette.key(), "framing": image.framing.key(), "avoid": avoid}));
    map
}

/// The whole sheet of `spec` (forge keys and preview keys).
pub fn sheet_json(spec: &AgentSpec) -> Map<String, Value> {
    let mut map = fields_json(spec);
    map.extend(extras_json(spec));
    map
}
