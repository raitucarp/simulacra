//! Personas & Agents wiring: the roster and the selected profile's overview.

use super::super::binder::Binder;
use super::super::view::AppView;
use crate::domain::views::memory::ViewOwner;
use crate::domain::views::PostView;
use crate::domain::ProfileId;
use crate::state::semantic::SemanticHit;
use crate::ui::features::roster::{persona_credences, render_roster_view, LabMode, PersonaCredence, ProfilePosts, ProfileTab, RosterCallbacks, RosterParams};
use gpui_kit::*;
use std::rc::Rc;

impl AppView {
    /// Roster plus the selected profile's overview for the active lab mode.
    pub(super) fn agent_workspace(&self, bind: &Binder) -> impl IntoElement {
        let params = RosterParams {
            state: &self.state,
            mode: self.current_lab_mode(),
            selected_profile_id: self.lab.selected_profile_id.as_ref(),
            theme: &self.theme,
            profile_tab: self.arena.profile_tab,
            beliefs: Some(self.arena.beliefs_panel.clone().into()),
            recommended: self.roster_recommendations(),
            posts: ProfilePosts { view: self.profile_view(), ..self.lab.posts }, // W7, W8
            persona_credences: self.shown_persona_credences(), // A2
            run_status: self.shown_lab_profile().and_then(|id| self.lab.runs.status(&id).cloned()), // A5
        };
        let callbacks = RosterCallbacks {
            select: Rc::new(bind.with(Self::lab_select_profile)),
            switch_mode: Rc::new(bind.with(Self::lab_switch_mode)),
            create: Rc::new(bind.act(Self::open_forge_new)),
            describe: Rc::new(bind.act(Self::open_conjure_command)),
            edit: Rc::new(bind.with(Self::open_forge_edit)),
            delete: Rc::new(bind.with(Self::lab_delete_profile)),
            activate_persona: Rc::new(bind.with(Self::lab_activate_persona)),
            trigger_agent: Rc::new(bind.with(Self::lab_trigger_agent)),
            switch_profile_tab: Rc::new(bind.with(Self::switch_profile_tab)),
            open_post: Rc::new(bind.with(Self::open_profile_post)),
            posts: Rc::new(bind.with(Self::profile_posts_event)), // W7
            run: Rc::new(bind.with(Self::run_status_event)), // A5
            set_posting: Rc::new(bind.with(Self::set_agent_posting)), // P13
        };
        render_roster_view(params, callbacks)
    }

    /// The selected profile's recommended posts while its Recommended tab is open (the
    /// roster shows the first contact when none is selected).
    fn roster_recommendations(&self) -> Rc<[SemanticHit]> {
        if self.arena.profile_tab != ProfileTab::Recommended {
            return Rc::from([]);
        }
        self.profile_hits(self.shown_lab_profile().as_ref())
    }

    /// The profile the overview shows: the selected one, else the roster's first.
    pub(in crate::ui::features::shell) fn shown_lab_profile(&self) -> Option<ProfileId> {
        let contacts = match self.current_lab_mode() {
            LabMode::NetworkAgents => self.state.current_network_agents(),
            LabMode::PersonaLab => self.state.current_network_personas(),
        };
        let selected = self.lab.selected_profile_id.as_ref().filter(|id| contacts.iter().any(|p| &p.id == *id));
        selected.cloned().or_else(|| contacts.first().map(|p| p.id.clone()))
    }

    /// A2: the credences on the shown persona's posts while its Beliefs tab is open.
    fn shown_persona_credences(&self) -> Rc<[PersonaCredence]> {
        let shown = self.shown_lab_profile().filter(|_| self.arena.profile_tab == ProfileTab::Beliefs);
        let Some(persona) = shown.filter(|id| self.state.user_profiles.iter().any(|p| &p.id == id && !p.is_agent())) else { return Rc::from([]) };
        Rc::from(persona_credences(&self.state, self.thinking.credences.values(), &persona, crate::time::local_now().date()))
    }

    /// W8: the view chosen for the shown profile's Posts tab (cards until one is chosen).
    pub(in crate::ui::features::shell) fn profile_view(&self) -> PostView {
        let chosen = self.shown_lab_profile().and_then(|id| self.inspector.memory.chosen(&ViewOwner::Profile(id)));
        chosen.unwrap_or_default()
    }
}
