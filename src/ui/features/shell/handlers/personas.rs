//! Who the user writes as (U-60): the persona menu's picks, the "Switch persona" command
//! (which still cycles) and the toast that says who is writing now.

use super::super::view::AppView;
use crate::domain::preferences::ToastKind;
use crate::domain::ProfileId;
use crate::state::NavigationTab;
use crate::ui::features::popovers::persona::PersonaPick;
use gpui_kit::component::notification::Notification;
use gpui_kit::*;
use rust_i18n::t;

/// Notification id of the "Writing as …" toast: a new switch replaces the last one.
struct PersonaNotice;

impl AppView {
    /// Writes as the picked persona, or opens the Persona Lab.
    pub(crate) fn pick_persona(&mut self, pick: PersonaPick, window: &mut Window, cx: &mut Context<Self>) {
        match pick {
            PersonaPick::WriteAs(id) if self.state.switch_profile(&id).is_ok() => self.wrote_as(id, window, cx),
            PersonaPick::WriteAs(_) => {}
            PersonaPick::Manage => self.select_nav(NavigationTab::PersonaLab, window, cx),
        }
    }

    /// Cycles to the next persona (the "Switch persona" command).
    pub(crate) fn switch_persona(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(id) = self.state.cycle_active_persona() {
            self.wrote_as(id, window, cx);
        }
    }

    /// After a switch: the Persona Lab follows it, and a toast says who is writing now.
    fn wrote_as(&mut self, id: ProfileId, window: &mut Window, cx: &mut Context<Self>) {
        if self.state.active_tab == NavigationTab::PersonaLab {
            self.select_lab_profile(id, window, cx);
        }
        if let Some(name) = self.state.current_profile().map(|profile| profile.name.clone()) {
            let note = t!("persona.switched", name = name.as_str()).to_string();
            crate::ui::feedback::show(ToastKind::Confirmation, Notification::info(note).id::<PersonaNotice>(), window, cx);
        }
        cx.notify();
    }
}
