//! A language-model reply → a complete, repaired [`AgentSpec`]. Whatever the reply leaves
//! out is filled from the draft itself (the essence from the biography, the samples from the
//! voice settings, picture ideas from a seeded surprise), so the preview is never empty.

use super::extras::{split_extras, AvatarStyle, SpecExtras};
use super::repair::repair_draft;
use super::AgentSpec;
use crate::domain::image_prompt::{surprise, ImageTarget};
use crate::domain::portrait::{suggested_outfit, AvatarMode, EmblemSpec, PortraitSpec};
use crate::domain::{NetworkId, Profile};
use crate::state::forge::describe::{json_object, parse_object, ParseError};
use crate::state::forge::draft::AgentDraft;
use crate::state::forge::roll::avatar_for_body;
use crate::state::forge::step::ForgeKind;
use crate::state::forge::voice::voice_sample_for;
use serde_json::{Map, Value};

const SENTENCE_ENDS: [char; 3] = ['.', '!', '?'];

/// Where a generated agent goes and what it must not clash with.
#[derive(Debug, Clone)]
pub struct SpecContext<'a> {
    pub kind: ForgeKind,
    pub network_id: NetworkId,
    /// Every stored profile (names and handles must stay unique).
    pub existing: &'a [Profile],
    /// Seeds the fallback name, the portrait and the picture ideas.
    pub seed: u64,
}

/// Parses `raw` into an agent (see [`spec_from_object`]).
pub fn spec_from_reply(raw: &str, ctx: &SpecContext<'_>) -> Result<AgentSpec, ParseError> {
    json_object(raw).map(|map| spec_from_object(map, ctx))
}

/// The agent a reply's JSON object describes: a fresh draft with the sheet applied, then
/// finished (avatar, repairs, preview texts).
pub fn spec_from_object(mut map: Map<String, Value>, ctx: &SpecContext<'_>) -> AgentSpec {
    let extras = split_extras(&mut map);
    let mut draft = AgentDraft::new(ctx.kind, ctx.network_id.clone());
    draft.apply_patch(&parse_object(&map));
    finish(draft, extras, ctx)
}

/// A generated portrait dressed for `occupation` when an outfit fits it.
fn portrait(seed: u64, occupation: &str) -> PortraitSpec {
    let spec = PortraitSpec::random(seed);
    PortraitSpec { outfit: suggested_outfit(occupation).unwrap_or(spec.outfit), ..spec }
}

/// Keeps the avatar in step with the agent: an emblem follows the typology, a body its kind.
pub(super) fn ensure_avatar(draft: &mut AgentDraft, style: AvatarStyle, seed: u64) {
    let cfg = &draft.profile().config;
    let next = match (style, &cfg.avatar) {
        (AvatarStyle::Emblem, _) | (_, Some(AvatarMode::Emblem(_))) => Some(AvatarMode::Emblem(EmblemSpec::for_config(cfg))),
        (_, None) if cfg.embodiment.is_human() => Some(AvatarMode::Pcg(portrait(seed, &cfg.occupation))),
        (_, current) => avatar_for_body(cfg.embodiment, current.as_ref(), seed),
    };
    if let Some(mode) = next {
        draft.transform(|profile| profile.config.avatar = Some(mode));
    }
}

/// The first sentence of `text`.
fn first_sentence(text: &str) -> String {
    match text.find(SENTENCE_ENDS) {
        Some(end) => text[..=end].trim().to_string(),
        None => text.trim().to_string(),
    }
}

fn or_else(text: String, fallback: impl FnOnce() -> String) -> String {
    if text.trim().is_empty() { fallback() } else { text }
}

/// Avatar, repairs and preview texts for an applied draft.
pub(super) fn finish(mut draft: AgentDraft, extras: SpecExtras, ctx: &SpecContext<'_>) -> AgentSpec {
    if draft.profile().config.bio.trim().is_empty() && !extras.essence.is_empty() {
        let essence = extras.essence.clone();
        draft.transform(|profile| profile.config.bio = essence);
    }
    ensure_avatar(&mut draft, extras.avatar, ctx.seed);
    repair_draft(&mut draft, ctx.existing, ctx.seed);
    let cfg = draft.profile().config.clone();
    let sample = voice_sample_for(&cfg);
    AgentSpec {
        essence: or_else(extras.essence, || cfg.bio.clone()),
        voice_sample: or_else(extras.voice_sample, || first_sentence(&sample)),
        sample_post: or_else(extras.sample_post, || sample.clone()),
        beliefs: extras.beliefs,
        image: extras.image.unwrap_or_else(|| surprise(ImageTarget::Avatar, ctx.seed)),
        draft,
    }
}
