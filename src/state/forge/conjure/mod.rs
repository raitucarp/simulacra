//! Agent from a description: a prompt (plus example chips, "how surprising", "how detailed"
//! and posts to react to) becomes a complete, valid agent in one step.
//!
//! It extends "Describe in words" ([`super::describe`]) rather than replacing it: the same
//! sheet prompt and parser fill every forge field, and a few more keys carry what the
//! preview shows (an essence, a voice sample, a sample post, starting beliefs and picture
//! ideas). Out-of-range or invalid values are repaired ([`repair_draft`]), never shown.
//!
//! - [`request`]: what the user asked for, and the language-model prompt it makes.
//! - [`build`]: a reply → an [`AgentSpec`]; [`tweak`]: a chip regenerates only its fields.
//! - [`panel`]: several complementary agents and the diversity check that keeps them apart.
//! - [`fallback`]: "random but coherent" from the forge's own dice when no model can answer.
//! - [`gate`]: whether a request may go out now (key, quiet hours).
//!
//! No network here; the shell sends the prompts through the post actions runner.

mod build;
mod examples;
mod extras;
pub mod fallback;
mod gate;
mod nudge;
pub mod panel;
mod repair;
mod request;
mod sheet_json;
pub mod tweak;

pub use build::{spec_from_object, spec_from_reply, SpecContext};
pub use examples::ExampleChip;
pub use extras::{SeedBelief, SpecExtras, AvatarStyle};
pub use fallback::{fallback_panel, fallback_spec, text_seed};
pub use nudge::tweak_offline;
pub use gate::{gate, Gate};
pub use panel::{diversity, ensure_diverse, panel_from_reply, panel_prompt, PanelRequest, MAX_PANEL, MIN_PANEL};
pub use repair::{repair_draft, Repair};
pub use request::{spec_prompt, SpecRequest, MAX_INSPIRATION, SYSTEM_PROMPT};
pub use tweak::{changed_paths, tweak_from_reply, tweak_prompt, Tweak};

use super::draft::AgentDraft;
use super::fields::ScoreField;
use crate::domain::image_prompt::ImageChoices;
use crate::domain::Profile;

/// The five bars of the preview card.
pub const TRAIT_BARS: [ScoreField; 5] =
    [ScoreField::Openness, ScoreField::Conscientiousness, ScoreField::Extraversion, ScoreField::Agreeableness, ScoreField::Neuroticism];

/// A generated agent: a valid forge draft plus what the preview card shows.
#[derive(Debug, Clone)]
pub struct AgentSpec {
    /// The repaired draft ("Open in Forge" continues it; "Create" stores its profile).
    pub draft: AgentDraft,
    pub essence: String,
    pub voice_sample: String,
    pub sample_post: String,
    /// What they hold true at the start, seeded into their belief book on creation.
    pub beliefs: Vec<SeedBelief>,
    /// Picture ideas for their portrait.
    pub image: ImageChoices,
}

impl AgentSpec {
    pub fn profile(&self) -> &Profile {
        self.draft.profile()
    }

    /// The five trait bars, in [`TRAIT_BARS`] order.
    pub fn trait_bars(&self) -> [(ScoreField, u8); 5] {
        TRAIT_BARS.map(|field| (field, *field.of(&self.profile().config)))
    }
}
