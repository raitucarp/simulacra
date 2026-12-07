//! Repairs a generated draft so it saves cleanly: every issue the review step would raise is
//! fixed in place (a missing name, a taken handle, an empty language, a broken template, a
//! clock with no window, a body that does not fit its kind) and the personality build is
//! brought back inside its point budget. Nothing is shown to the user.

use crate::domain::agent_config::AgentConfig;
use crate::domain::archetype::ArchetypeClass;
use crate::domain::{Profile, PromptAssemblyStrategy};
use crate::state::forge::attributes::{budget_remaining, score, BUDGET_FIELDS};
use crate::state::forge::draft::AgentDraft;
use crate::state::forge::fields::{ScoreField, TraitSet, MAX_HOUR};
use crate::state::forge::validate::{suggest_handle, validate, IssueKind, NAME_MAX_CHARS};
use std::ops::RangeInclusive;

/// The language a sheet without one is written in.
const DEFAULT_LANGUAGE: &str = "English";
/// Ages kept by a repair (the review step flags any other).
const USUAL_AGES: RangeInclusive<u16> = 13..=110;
/// Hours an agent with no window stays awake for.
const DEFAULT_WINDOW: u8 = 10;

/// What a repair changed, by serde path (empty when the draft was already clean).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Repair {
    pub fields: Vec<&'static str>,
}

/// A name of the class picked by `seed` that no existing profile carries.
fn fallback_name(seed: u64, existing: &[Profile]) -> String {
    let class = ArchetypeClass::ALL[(seed % ArchetypeClass::ALL.len() as u64) as usize];
    let names = class.name_suggestions();
    let free = names.iter().find(|n| !existing.iter().any(|p| p.name.eq_ignore_ascii_case(&n.name)));
    free.or(names.first()).map(|n| n.name.clone()).unwrap_or_default()
}

fn fix_config(kind: IssueKind, cfg: &mut AgentConfig) {
    match kind {
        IssueKind::LanguageRequired => cfg.primary_language = DEFAULT_LANGUAGE.to_string(),
        IssueKind::HoursOutOfRange => {
            cfg.active_hours_start = cfg.active_hours_start.min(MAX_HOUR);
            cfg.active_hours_end = cfg.active_hours_end.min(MAX_HOUR);
        }
        IssueKind::HoursAroundTheClock => cfg.active_hours_end = (cfg.active_hours_start + DEFAULT_WINDOW) % (MAX_HOUR + 1),
        IssueKind::TemplateEmpty | IssueKind::TemplateUnknownPlaceholder | IssueKind::TemplateUnclosed => {
            cfg.assembly_strategy = PromptAssemblyStrategy::default();
            cfg.prompt_template.clear();
        }
        IssueKind::BioEmpty => cfg.bio = [&cfg.description, &cfg.occupation].into_iter().find(|t| !t.trim().is_empty()).cloned().unwrap_or_default(),
        IssueKind::AgeUnusual => cfg.age = cfg.age.clamp(*USUAL_AGES.start(), *USUAL_AGES.end()),
        IssueKind::FormKindMismatch => cfg.embodiment.set_kind(cfg.embodiment.body_kind),
        IssueKind::NoActiveDays => TraitSet::ActiveDays.parse(&TraitSet::ActiveDays.option_keys()).0.write(cfg),
        _ => {}
    }
}

fn fix(kind: IssueKind, profile: &mut Profile, existing: &[Profile], seed: u64) {
    match kind {
        IssueKind::NameRequired | IssueKind::NameTooShort | IssueKind::NameJunk => profile.name = fallback_name(seed, existing),
        IssueKind::NameTooLong => profile.name = profile.name.trim().chars().take(NAME_MAX_CHARS).collect::<String>().trim().to_string(),
        IssueKind::HandleRequired | IssueKind::HandleFormat | IssueKind::HandleLength | IssueKind::HandleTaken => {
            profile.handle = suggest_handle(&profile.name, &profile.id, existing);
        }
        other => fix_config(other, &mut profile.config),
    }
}

/// Lowers the highest personality score until the build fits the point budget.
fn fit_budget(cfg: &mut AgentConfig) -> bool {
    let over = budget_remaining(cfg) < 0;
    while budget_remaining(cfg) < 0 {
        let highest = BUDGET_FIELDS.into_iter().max_by_key(|f| score(cfg, *f)).unwrap_or(ScoreField::Openness);
        let field = highest.of_mut(cfg);
        *field = field.saturating_sub(1);
    }
    over
}

/// Repairs `draft` against `existing` profiles; `seed` picks a fallback name. Names repair
/// first, since the handle is suggested from the name (so a second pass settles both).
pub fn repair_draft(draft: &mut AgentDraft, existing: &[Profile], seed: u64) -> Repair {
    let mut repair = Repair::default();
    for _ in 0..2 {
        let issues = validate(draft, existing);
        if issues.is_empty() {
            break;
        }
        repair.fields.extend(issues.iter().map(|issue| issue.field));
        draft.transform(|profile| issues.iter().for_each(|issue| fix(issue.kind, profile, existing, seed)));
    }
    let mut over = false;
    draft.transform(|profile| over = fit_budget(&mut profile.config));
    if over {
        repair.fields.extend(BUDGET_FIELDS.iter().map(|f| f.path()));
    }
    repair.fields.sort_unstable();
    repair.fields.dedup();
    repair
}
