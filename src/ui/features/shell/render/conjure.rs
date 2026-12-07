//! The "Agent from a description" sheet overlay, while open.

use super::super::binder::Binder;
use super::super::view::AppView;
use crate::ui::features::conjure::{render_conjure_sheet, ConjureInputs};
use gpui_kit::*;
use std::rc::Rc;

impl AppView {
    pub(super) fn conjure_sheet(&self, bind: &Binder) -> Option<Stateful<Div>> {
        let sheet = self.conjure.sheet.as_ref()?;
        let inputs = ConjureInputs {
            sheet,
            prompt: &self.conjure.prompt,
            tweak: &self.conjure.tweak,
            focus: &self.conjure.focus,
            theme: &self.theme,
            on_event: Rc::new(bind.with(Self::on_conjure_event)),
        };
        Some(render_conjure_sheet(inputs))
    }
}
