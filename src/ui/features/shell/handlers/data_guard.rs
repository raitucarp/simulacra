//! Guarded closing of the data sheets that hold the user's input (U-04): a typed passphrase or
//! a picked snapshot file, a voice take or drawing, and the text of a margin note, a what-if
//! branch, a quote, a series or a correction. Esc, Cancel and × ask "Discard your changes?"
//! first; the scrim ignores clicks while a snapshot, restore or voice sheet holds input (the
//! frame reads `has_input` and `holds_take`), and on the others it asks the same way.

use super::super::view::AppView;
use crate::ui::features::data::{BranchEvent, CorrectionEvent, DataEvent, InkEvent, QuoteEvent, RestoreDialog, SeriesEvent, SnapshotDialog, VoiceEvent};
use crate::ui::feedback::{request_dismiss, DiscardPrompt, DismissFn};
use gpui_kit::component::input::InputState;
use gpui_kit::*;
use std::rc::Rc;

/// Whether any of `fields` holds text.
fn typed(fields: &[&Entity<InputState>], cx: &App) -> bool {
    fields.iter().any(|field| !field.read(cx).value().trim().is_empty())
}

impl AppView {
    /// Whether `event` closes a sheet whose input would be lost.
    fn data_close_loses_input(&self, event: &DataEvent, cx: &App) -> bool {
        let (data, ideas) = (&self.data, &self.data.inputs.ideas);
        match event {
            DataEvent::CloseSnapshot => data.snapshot.as_ref().is_some_and(SnapshotDialog::has_input),
            DataEvent::CloseRestore => data.restore.as_ref().is_some_and(RestoreDialog::has_input),
            DataEvent::CloseMargin => data.margin.is_some() && typed(&[&data.inputs.margin_reply], cx),
            DataEvent::Voice(VoiceEvent::Close) => data.ideas.voice.as_ref().is_some_and(|voice| voice.holds_take() || typed(&[&ideas.voice_caption], cx)),
            DataEvent::Ink(InkEvent::Close) => data.ideas.ink.as_ref().is_some_and(|ink| !ink.pad.read(cx).drawing().strokes.is_empty() || typed(&[&ideas.ink_caption], cx)),
            DataEvent::Branch(BranchEvent::Close) => data.ideas.branch.is_some() && typed(&[&ideas.branch_label, &ideas.branch_text], cx),
            DataEvent::Quote(QuoteEvent::Close) => data.ideas.quote.is_some() && typed(&[&ideas.quote_comment], cx),
            DataEvent::Series(SeriesEvent::Close) => data.ideas.series.is_some() && typed(&[&ideas.series_title, &ideas.series_goal], cx),
            DataEvent::Correction(CorrectionEvent::Close) => data.ideas.correction.is_some() && typed(&[&ideas.correction_reason], cx),
            _ => false,
        }
    }

    /// Holds back a close that would lose input and asks first; "Discard" lets it through.
    /// Whether the event was held.
    pub(in crate::ui::features::shell) fn guard_data_close(&mut self, event: &DataEvent, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if !self.data_close_loses_input(event, cx) {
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
