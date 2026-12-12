//! Taking a chain removal back (U-09): removing a row from a publication's chain says so with
//! the shared Undo toast, and Undo puts the chain back as it was.

use super::super::view::AppView;
use crate::domain::preferences::ToastKind;
use crate::domain::publish::PublicationSpec;
use crate::domain::PostId;
use crate::ui::features::publish::ChainEvent;
use crate::ui::feedback::{undo_toast, UndoToast};
use gpui_kit::*;
use rust_i18n::t;
use std::rc::Rc;

impl AppView {
    /// The open publication and its chain before `change`, when it removes a row.
    pub(in crate::ui::features::shell) fn chain_before(&self, change: &ChainEvent) -> Option<(PostId, PublicationSpec)> {
        let id = self.publish.open.clone().filter(|_| matches!(change, ChainEvent::Remove(_)))?;
        let spec = self.state.publications.spec(&id)?.clone();
        Some((id, spec))
    }

    /// "Removed from the chain · Undo", once `before` was changed.
    pub(in crate::ui::features::shell) fn offer_chain_undo(&mut self, before: Option<(PostId, PublicationSpec)>, window: &mut Window, cx: &mut Context<Self>) {
        let Some((id, spec)) = before else { return };
        let shell = cx.entity().downgrade();
        let on_undo = Rc::new(move |window: &mut Window, cx: &mut App| {
            let (id, spec) = (id.clone(), spec.clone());
            let _ = shell.update(cx, |view, cx| {
                if let Err(error) = view.state.edit_publication(&id, |chain| *chain = spec) {
                    crate::ui::feedback::failure(error.to_string(), window, cx);
                }
                cx.notify();
            });
        });
        undo_toast(ToastKind::Confirmation, UndoToast { message: t!("publish.undo.removed").to_string(), text_size: self.theme.font_size_sm, on_undo, link: None }, window, cx);
    }
}
