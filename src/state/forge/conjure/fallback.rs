//! "Random but coherent": when no model can answer (no key, quiet hours, a failed request),
//! the forge's own dice roll a thinker, seeded by the prompt so the same words give the same
//! agent, and leaning towards the class an example chip (or a word in the prompt) suggests.

use super::build::{finish, SpecContext};
use super::examples::ExampleChip;
use super::extras::SpecExtras;
use super::panel::{ensure_diverse, PanelRequest};
use super::request::SpecRequest;
use super::AgentSpec;
use crate::domain::archetype::ArchetypeClass;
use crate::domain::Profile;
use crate::state::forge::draft::AgentDraft;
use crate::state::forge::roll::roll_into;
use crate::state::forge::fields::TextField;
use crate::state::forge::edit::DraftEdit;

/// Seeds tried to land on the wanted class.
const CLASS_TRIES: u64 = 256;
/// Longest description kept from the prompt, in characters.
const DESCRIPTION_CHARS: usize = 160;
const FNV_OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
const FNV_PRIME: u64 = 0x0100_0000_01b3;

/// A stable 64-bit hash of `text` (FNV-1a), so a prompt always rolls the same agent.
pub fn text_seed(text: &str) -> u64 {
    text.trim().to_lowercase().bytes().fold(FNV_OFFSET, |hash, byte| (hash ^ u64::from(byte)).wrapping_mul(FNV_PRIME))
}

/// A rolled draft of `class` (or of any class when `None`).
fn rolled(ctx: &SpecContext<'_>, existing: &[Profile], seed: u64, class: Option<ArchetypeClass>) -> AgentDraft {
    let mut draft = AgentDraft::new(ctx.kind, ctx.network_id.clone());
    for attempt in 0..CLASS_TRIES {
        let landed = roll_into(&mut draft, seed.wrapping_add(attempt), existing);
        if class.is_none_or(|wanted| wanted == landed) {
            break;
        }
    }
    draft
}

/// One agent for `request`, offline.
pub fn fallback_spec(request: &SpecRequest, example: Option<ExampleChip>, ctx: &SpecContext<'_>) -> AgentSpec {
    let seed = text_seed(&request.prompt) ^ ctx.seed.wrapping_mul(u64::from(request.surprise));
    let class = example.or_else(|| ExampleChip::mentioned_in(&request.prompt)).map(ExampleChip::class);
    let mut draft = rolled(ctx, ctx.existing, seed, class);
    let description: String = request.prompt.trim().chars().take(DESCRIPTION_CHARS).collect();
    if !description.is_empty() {
        draft.edit(DraftEdit::Text(TextField::Description, description));
    }
    finish(draft, SpecExtras::default(), &SpecContext { seed, ..ctx.clone() })
}

/// A panel of `request.size()` agents of different classes, offline.
pub fn fallback_panel(request: &PanelRequest, ctx: &SpecContext<'_>) -> Vec<AgentSpec> {
    let seed = text_seed(&request.topic) ^ ctx.seed;
    let mut taken: Vec<Profile> = ctx.existing.to_vec();
    let mut panel = Vec::new();
    for index in 0..request.size() {
        let class = ArchetypeClass::ALL[(seed as usize).wrapping_add(index) % ArchetypeClass::ALL.len()];
        let member_seed = seed.wrapping_add(index as u64);
        let draft = rolled(ctx, &taken, member_seed, Some(class));
        let spec = finish(draft, SpecExtras::default(), &SpecContext { existing: &taken, seed: member_seed, ..ctx.clone() });
        taken.push(spec.draft.normalized());
        panel.push(spec);
    }
    ensure_diverse(&mut panel, &taken, seed);
    panel
}
