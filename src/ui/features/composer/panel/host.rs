//! Updates the host pushes into the panel: a publish error, the active profile and the theme.

use super::ComposerModalPanel;
use crate::domain::Profile;
use crate::theme::ThemeTokens;
use gpui_kit::*;

impl ComposerModalPanel {
    /// Shows why the host could not publish the submitted thread.
    pub fn set_error(&mut self, message: String, cx: &mut Context<Self>) {
        self.error = Some(message);
        cx.notify();
    }

    pub fn set_profile(&mut self, profile: Option<&Profile>, cx: &mut Context<Self>) {
        if self.profile.as_ref() != profile {
            self.profile = profile.cloned();
            cx.notify();
        }
    }

    /// U-60: the personas the identity chip offers.
    pub fn set_personas(&mut self, personas: Vec<Profile>, cx: &mut Context<Self>) {
        if self.personas != personas {
            self.personas = personas;
            cx.notify();
        }
    }

    /// U-60: hands the identity chip's pick to the host.
    pub(super) fn pick_persona(&mut self, pick: crate::ui::features::popovers::persona::PersonaPick, cx: &mut Context<Self>) {
        cx.emit(super::ComposerModalEvent::Persona(pick));
    }

    pub fn set_theme(&mut self, theme: &ThemeTokens, cx: &mut Context<Self>) {
        if &self.theme != theme {
            self.theme = theme.clone();
            for slot in &self.drafts {
                slot.assist.update(cx, |assist, cx| assist.set_theme(theme, cx));
            }
            cx.notify();
        }
    }
}
