//! "Create" stores the previewed agent (or the whole panel), seeds their first beliefs and
//! shows the "new agent born" celebration; "Open in Forge" hands the draft to the Forge.

use super::super::view::AppView;
use crate::domain::beliefs::{apply_proposals, BeliefId, BeliefSource, Credence, Proposal};
use crate::domain::ProfileId;
use crate::state::forge::conjure::{AgentSpec, SeedBelief};
use crate::state::NavigationTab;
use crate::ui::features::conjure::{tr, ConjureMode};
use gpui_kit::*;

/// The proposals that give a new agent their first beliefs.
fn proposals(seeds: &[SeedBelief]) -> Vec<Proposal> {
    let reason = tr("belief_reason");
    seeds.iter().map(|seed| Proposal { proposition: seed.proposition.clone(), credence: Credence::from_percent(i32::from(seed.credence)), reason: reason.clone() }).collect()
}

impl AppView {
    /// The previews Create stores: the one agent, or every member of the panel.
    fn conjured_specs(&self) -> Vec<AgentSpec> {
        let Some(sheet) = self.conjure.sheet.as_ref().filter(|sheet| sheet.has_preview() && !sheet.is_running()) else { return Vec::new() };
        match sheet.mode {
            ConjureMode::One => sheet.spec.iter().cloned().collect(),
            ConjureMode::Panel => sheet.panel.clone(),
        }
    }

    pub(super) fn create_conjured(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let specs = self.conjured_specs();
        let mut born: Vec<(ProfileId, String)> = Vec::new();
        for spec in specs {
            let profile = spec.draft.normalized();
            let (id, name) = (profile.id.clone(), profile.name.clone());
            if let Err(err) = self.state.update_profile(profile) {
                self.report_storage_failure(&err, window, cx);
                break;
            }
            self.seed_beliefs(&id, &spec.beliefs);
            born.push((id, name));
        }
        let Some((first, _)) = born.first().cloned() else { return };
        self.state.active_tab = NavigationTab::AgentLab;
        self.lab.selected_profile_id = Some(first);
        if let Some(sheet) = self.conjure.sheet.as_mut() {
            sheet.clear_preview();
            sheet.born = born.into_iter().map(|(_, name)| name).collect();
        }
        cx.notify();
    }

    /// Seeds `agent`'s first beliefs as if the user had set them.
    fn seed_beliefs(&mut self, agent: &ProfileId, seeds: &[SeedBelief]) {
        if seeds.is_empty() {
            return;
        }
        let change = apply_proposals(&self.arena.book, agent, &proposals(seeds), &BeliefSource::user(), jiff::Timestamp::now(), BeliefId::random);
        self.apply_belief_change(change);
    }

    /// "Open in Forge": the current preview's draft at the Forge's steps (its seed beliefs stay
    /// behind: the Forge has no step for them).
    pub(super) fn open_conjured_in_forge(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(draft) = self.conjure.sheet.as_ref().and_then(|sheet| sheet.current()).map(|spec| spec.draft.clone()) else { return };
        self.close_conjure(window, cx);
        self.open_forge_draft(draft, window, cx);
    }
}
