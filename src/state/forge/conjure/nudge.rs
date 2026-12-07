//! Tweak chips without a model: the measurable ones move their numbers and choices on the
//! draft itself ("different era" and free text need a model, so they return `None`).

use super::build::{finish, SpecContext};
use super::extras::SpecExtras;
use super::tweak::{changed_paths, Tweak};
use super::AgentSpec;
use crate::domain::SentenceLengthPreference;
use crate::domain::agent_config::AgentConfig;
use crate::state::forge::fields::{ScoreField, MAX_AGE, MAX_SCORE};

/// How far a chip moves a score, and how many years "older" adds.
const STEP: u8 = 15;
const YEARS: u16 = 15;

fn raise(cfg: &mut AgentConfig, field: ScoreField, by: u8) {
    let value = field.of_mut(cfg);
    *value = value.saturating_add(by).min(MAX_SCORE);
}

fn lower(cfg: &mut AgentConfig, field: ScoreField, by: u8) {
    let value = field.of_mut(cfg);
    *value = value.saturating_sub(by);
}

/// Moves `cfg` the way `tweak` asks; `false` when only a model can do it.
fn nudge(cfg: &mut AgentConfig, tweak: &Tweak) -> bool {
    match tweak {
        Tweak::Warmer => {
            raise(cfg, ScoreField::Agreeableness, STEP);
            raise(cfg, ScoreField::EmotionalIntelligence, STEP);
            lower(cfg, ScoreField::Neuroticism, STEP);
        }
        Tweak::Older => cfg.age = cfg.age.saturating_add(YEARS).min(MAX_AGE),
        Tweak::MoreContrarian => {
            lower(cfg, ScoreField::Agreeableness, STEP);
            raise(cfg, ScoreField::Openness, STEP);
        }
        Tweak::ShorterSentences => cfg.sentence_length = SentenceLengthPreference::ShortPunchy,
        Tweak::DifferentEra | Tweak::Free(_) => return false,
    }
    true
}

/// `spec` tweaked offline (the voice samples follow), with the changed keys.
pub fn tweak_offline(spec: &AgentSpec, tweak: &Tweak, ctx: &SpecContext<'_>) -> Option<(AgentSpec, Vec<String>)> {
    let mut draft = spec.draft.clone();
    let mut moved = false;
    draft.transform(|profile| moved = nudge(&mut profile.config, tweak));
    if !moved {
        return None;
    }
    let extras = SpecExtras { essence: spec.essence.clone(), beliefs: spec.beliefs.clone(), image: Some(spec.image.clone()), ..SpecExtras::default() };
    let tweaked = finish(draft, extras, ctx);
    let changed = changed_paths(spec, &tweaked);
    Some((tweaked, changed))
}
