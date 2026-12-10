//! Guarded closing of the data sheets that hold a typed passphrase or a picked snapshot file
//! (U-04): Esc and Cancel ask "Discard your changes?" first, and the scrim ignores clicks
//! meanwhile (the frame reads [`SnapshotDialog::has_input`] and [`RestoreDialog::has_input`]).

use super::super::view::AppView;
use crate::ui::features::data::{DataEvent, RestoreDialog, SnapshotDialog};
use crate::ui::feedback::{request_dismiss, DiscardPrompt, DismissFn};
use gpui_kit::*;
use std::rc::Rc;

impl AppView {
    /// Whether `event` closes a sheet whose input would be lost.
    fn data_close_loses_input(&self, event: &DataEvent) -> bool {
        match event {
            DataEvent::CloseSnapshot => self.data.snapshot.as_ref().is_some_and(SnapshotDialog::has_input),
            DataEvent::CloseRestore => self.data.restore.as_ref().is_some_and(RestoreDialog::has_input),
            _ => false,
        }
    }

    /// Holds back a close that would lose input and asks first; "Discard" lets it through.
    /// Whether the event was held.
    pub(in crate::ui::features::shell) fn guard_data_close(&mut self, event: &DataEvent, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if !self.data_close_loses_input(event) {
            return false;
        }
        let (view, event) = (cx.entity().downgrade(), event.clone());
        let close: DismissFn = Rc::new(move |window, cx| {
            let _ = view.update(cx, |view, cx| view.route_data_event(event.clone(), window, cx));
        });
        request_dismiss(true, DiscardPrompt::default(), close, window, cx);
        true
    }
}
