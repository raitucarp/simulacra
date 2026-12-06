//! "Design a panel of N agents for…": complementary agents in one request, kept apart by a
//! diversity check (two members too alike get the later one's personality mirrored).

use super::build::{spec_from_object, SpecContext};
use super::repair::repair_draft;
use super::request::{extra_rules, inspiration_rules};
use super::AgentSpec;
use crate::domain::Profile;
use crate::state::forge::attributes::{score, BUDGET_FIELDS};
use crate::state::forge::describe::{describe_prompt_with, json_object, ParseError};
use serde_json::Value;

/// Fewest and most members of a panel.
pub const MIN_PANEL: u8 = 2;
pub const MAX_PANEL: u8 = 6;
/// Two members closer than this (see [`distance`]) are too alike.
pub const MIN_DISTANCE: u32 = 60;
/// Distance added when two members' typology or way of knowing differ.
const TYPE_WEIGHT: u32 = 20;
/// Scores closer than this are mirrored when a member is pushed away.
const NEAR_SCORE: u8 = 12;
const MIRROR: u8 = 100;
/// The keys a panel reply may hold its members under.
const LIST_KEYS: [&str; 3] = ["panel", "agents", "members"];

/// "Design a panel of `size` agents for `topic`".
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PanelRequest {
    pub topic: String,
    pub size: u8,
    pub inspiration: Vec<String>,
}

impl PanelRequest {
    /// The size kept inside [`MIN_PANEL`]`..=`[`MAX_PANEL`].
    pub fn size(&self) -> usize {
        usize::from(self.size.clamp(MIN_PANEL, MAX_PANEL))
    }
}

/// The user turn for a panel.
pub fn panel_prompt(request: &PanelRequest) -> String {
    let n = request.size();
    let mut rules = vec![
        format!("Design a panel of {n} different members for the topic below. Reply with one JSON object {{\"panel\": [...]}} holding {n} sheets, each with EVERY key listed above."),
        "Make them complementary: different viewpoints, temperaments, backgrounds, ages and epistemic stances, so they would disagree productively. Give each a distinct name.".to_string(),
    ];
    rules.extend(extra_rules());
    rules.extend(inspiration_rules(&request.inspiration));
    describe_prompt_with(&request.topic, &rules)
}

/// How far apart two members are: personality score gaps plus typology differences.
pub fn distance(a: &AgentSpec, b: &AgentSpec) -> u32 {
    let (x, y) = (&a.profile().config, &b.profile().config);
    let gaps: u32 = BUDGET_FIELDS.iter().map(|f| u32::from(score(x, *f).abs_diff(score(y, *f)))).sum();
    let types = [x.mbti != y.mbti, x.epistemic_stance != y.epistemic_stance].iter().filter(|d| **d).count() as u32;
    gaps + types * TYPE_WEIGHT
}

/// Every pair `(i, j)` (`i < j`) of members closer than [`MIN_DISTANCE`].
pub fn diversity(panel: &[AgentSpec]) -> Vec<(usize, usize)> {
    let mut close = Vec::new();
    for j in 1..panel.len() {
        close.extend((0..j).filter(|i| distance(&panel[*i], &panel[j]) < MIN_DISTANCE).map(|i| (i, j)));
    }
    close
}

/// Pushes the later member of every too-close pair away (near scores mirrored), then repairs.
pub fn ensure_diverse(panel: &mut [AgentSpec], existing: &[Profile], seed: u64) {
    for (i, j) in diversity(panel) {
        let anchor = panel[i].profile().config.clone();
        let member = &mut panel[j];
        member.draft.transform(|profile| {
            for field in BUDGET_FIELDS {
                let (own, theirs) = (score(&profile.config, field), score(&anchor, field));
                if own.abs_diff(theirs) < NEAR_SCORE {
                    *field.of_mut(&mut profile.config) = MIRROR.saturating_sub(theirs);
                }
            }
        });
        repair_draft(&mut member.draft, existing, seed);
    }
}

/// The members of a panel reply, each a repaired agent with a unique name and handle.
pub fn panel_from_reply(raw: &str, request: &PanelRequest, ctx: &SpecContext<'_>) -> Result<Vec<AgentSpec>, ParseError> {
    let map = json_object(raw)?;
    let list = LIST_KEYS.iter().find_map(|key| map.get(*key).and_then(Value::as_array)).cloned().unwrap_or_default();
    let mut taken: Vec<Profile> = ctx.existing.to_vec();
    let mut panel = Vec::new();
    for (index, item) in list.into_iter().take(request.size()).enumerate() {
        let Value::Object(sheet) = item else { continue };
        let member_ctx = SpecContext { existing: &taken, seed: ctx.seed.wrapping_add(index as u64), ..ctx.clone() };
        let spec = spec_from_object(sheet, &member_ctx);
        taken.push(spec.draft.normalized());
        panel.push(spec);
    }
    ensure_diverse(&mut panel, &taken, ctx.seed);
    Ok(panel)
}
